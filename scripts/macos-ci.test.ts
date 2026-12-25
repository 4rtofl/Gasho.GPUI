// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What macos-ci.ts reads out of the macOS checks of a commit, and when a release may go on, with a stand-in GitHub API:
// node --test scripts/*.test.ts
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { type CheckRun, type CommitStatus, MAIN_CHECK, OLD_CHECK, RELEASE_STATUS, verdict } from "./macos-ci.ts";

const SHA = "e0973894c2847945bf8a70ba526875c7faac5577";
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gpui-macos-ci-"));
after(() => fs.rmSync(dir, { recursive: true, force: true }));

let next = 1;
function check(conclusion: string | null, over: Partial<CheckRun> = {}): CheckRun {
  return {
    id: next++,
    name: MAIN_CHECK,
    status: conclusion === null ? "queued" : "completed",
    conclusion,
    completed_at: conclusion === null ? null : "2026-12-23T06:00:00Z",
    app: { slug: "github-actions" },
    ...over,
  };
}

function status(state: string, updated_at: string, context = RELEASE_STATUS): CommitStatus {
  return { context, state, updated_at };
}

test("a commit without a macOS check, or with one that was cancelled, has no result", () => {
  assert.equal(verdict([]), "none");
  assert.equal(verdict([check("cancelled")]), "none");
  assert.equal(verdict([check("skipped")]), "none");
});

test("a check that passed or failed is the commit's result", () => {
  assert.equal(verdict([check("success")]), "success");
  assert.equal(verdict([check("failure")]), "failure");
  assert.equal(verdict([check("timed_out")]), "failure");
});

test("a check still waiting or running is waited for", () => {
  assert.equal(verdict([check(null)]), "waiting");
  assert.equal(verdict([check(null, { status: "in_progress" })]), "waiting");
  assert.equal(verdict([check("failure"), check(null)]), "waiting", "the failed check runs again");
  assert.equal(verdict([check("success"), check(null)]), "success", "one that passed is enough");
});

test("of several results, the last one counts, main's or a release's", () => {
  const [early, late] = ["2026-12-23T05:00:00Z", "2026-12-23T07:00:00Z"];
  assert.equal(verdict([], [status("success", early)]), "success");
  assert.equal(verdict([], [status("failure", early)]), "failure");
  assert.equal(verdict([check("failure", { completed_at: early })], [status("success", late)]), "success");
  assert.equal(verdict([check("success", { completed_at: early })], [status("failure", late)]), "failure");
  assert.equal(verdict([check("success", { completed_at: late })], [status("failure", early)]), "success");
  assert.equal(verdict([check("cancelled", { completed_at: late })], [status("success", early)]), "success");
  assert.equal(verdict([check("success", { name: OLD_CHECK })]), "success", "ci.yml's, from before macos.yml");
});

test("checks of another name or another app are not the commit's macOS result", () => {
  // The check a release makes of an older commit is on main's newest one, under the name of its own jobs.
  assert.equal(verdict([check("success", { name: "macos / check / darwin-arm64" })]), "none");
  assert.equal(verdict([check("success", { name: "native (darwin-arm64, macos-15)" })]), "none");
  assert.equal(verdict([check("success", { app: { slug: "another-app" } })]), "none");
  assert.equal(verdict([], [status("success", "2026-12-23T07:00:00Z", "epic-approved")]), "none");
});

interface Asked {
  method: string;
  url: URL;
  body: string;
}

/** Runs macos-ci.ts against an API that answers `answer`; returns its exit code, output, outputs and what it asked. */
async function run(args: string[], env: Record<string, string>, answer: (asked: Asked) => [number, unknown]) {
  const asked: Asked[] = [];
  const server = http.createServer((req, res) => {
    let body = "";
    req.on("data", (d) => (body += d));
    req.on("end", () => {
      const a = { method: req.method ?? "", url: new URL(req.url ?? "/", "http://api"), body };
      asked.push(a);
      const [status, json] = answer(a);
      res.writeHead(status, { "content-type": "application/json" }).end(JSON.stringify(json));
    });
  });
  await new Promise<void>((r) => server.listen(0, "127.0.0.1", r));
  const output = path.join(dir, `output-${next++}`);
  fs.writeFileSync(output, "");
  const { port } = server.address() as { port: number };
  const { code, log } = await new Promise<{ code: number; log: string }>((resolve) => {
    execFile(
      process.execPath,
      [fileURLToPath(new URL("./macos-ci.ts", import.meta.url)), ...args],
      {
        env: {
          PATH: process.env.PATH,
          GITHUB_API_URL: `http://127.0.0.1:${port}`,
          GITHUB_REPOSITORY: "4rtofl/Gasho.GPUI",
          GITHUB_TOKEN: "token",
          GITHUB_OUTPUT: output,
          ...env,
        },
      },
      (e, stdout, stderr) => resolve({ code: e ? Number(e.code) : 0, log: stdout + stderr }),
    );
  });
  server.close();
  const outputs = Object.fromEntries(fs.readFileSync(output, "utf8").split("\n").filter(Boolean).map((l) => l.split(/=(.*)/s).slice(0, 2)));
  return { code, log, outputs, asked, posts: asked.filter((a) => a.method === "POST") };
}

/** The result of a commit, or of a tag of it, whose checks on main are these. */
const result = (ref: string, ...checks: CheckRun[]) =>
  run(["result", ref], {}, ({ url }) => {
    if (url.pathname === `/repos/4rtofl/Gasho.GPUI/commits/${ref}`) return [200, { sha: SHA }];
    if (url.pathname === `/repos/4rtofl/Gasho.GPUI/commits/${SHA}/status`) return [200, { statuses: [] }];
    assert.equal(url.pathname, `/repos/4rtofl/Gasho.GPUI/commits/${SHA}/check-runs`);
    return [200, { check_runs: url.searchParams.get("check_name") === MAIN_CHECK ? checks : [] }];
  });

test("the result of a tag is that of its commit", async () => {
  const r = await result("gpui-v1.124.0", check("success"));
  assert.equal(r.code, 0, r.log);
  assert.deepEqual(r.outputs, { sha: SHA, result: "success" });
});

test("a commit whose macOS check failed stops the release where its result is read", async () => {
  const r = await result(SHA, check("failure"));
  assert.notEqual(r.code, 0);
  assert.match(r.log, /::error::e097389 の macOS の確かめが落ちているので、公開しません/);
  assert.notEqual(r.outputs.result, "success");
  assert.deepEqual(r.posts, []);
});

test("while main still checks the commit, reading its result succeeds, and says that nothing is released", async () => {
  for (const status of ["queued", "in_progress"]) {
    const r = await result(SHA, check(null, { status }));
    assert.equal(r.code, 0, r.log);
    assert.match(r.log, /::notice::e097389 の macOS の確かめがまだ終わっていないので、公開しません/);
    assert.deepEqual(r.outputs, { sha: SHA, result: "waiting" });
  }
});

test("a commit without a result is left to the release's own check", async () => {
  const r = await result(SHA, check("cancelled"));
  assert.equal(r.code, 0, r.log);
  assert.deepEqual(r.outputs, { sha: SHA, result: "none" });
});

test("a result that cannot be read stops the release", async () => {
  const r = await run(["result", SHA], {}, () => [500, { message: "Server Error" }]);
  assert.notEqual(r.code, 0);
  assert.deepEqual(r.outputs, {});
});

/** The gate of a release whose own check ended so (null: it has not ended); undefined when it made none. */
const gate = (checked?: string | null) =>
  run(["gate"], { SHA, GITHUB_RUN_ID: "77", GITHUB_SERVER_URL: "https://github.com" }, ({ method, url }) => {
    if (method === "POST") return [201, {}];
    assert.equal(url.pathname, "/repos/4rtofl/Gasho.GPUI/actions/runs/77/jobs");
    const others = [
      { name: "plan", status: "completed", conclusion: "success" },
      { name: "build / native (darwin-arm64, macos-15)", status: "completed", conclusion: "success" },
    ];
    const own = { name: "macos / check / darwin-arm64", status: checked === null ? "queued" : "completed", conclusion: checked };
    return [200, { jobs: checked === undefined ? others : [...others, own] }];
  });

test("without a result, the release's own check decides, and is kept on the commit", async () => {
  for (const conclusion of ["success", "failure", "timed_out"]) {
    const r = await gate(conclusion);
    assert.equal(r.code === 0, conclusion === "success", r.log);
    assert.equal(r.outputs.ready === "true", conclusion === "success");
    assert.deepEqual(r.posts.map((p) => p.url.pathname), [`/repos/4rtofl/Gasho.GPUI/statuses/${SHA}`]);
    const body = JSON.parse(r.posts[0].body);
    assert.deepEqual([body.context, body.state], [RELEASE_STATUS, conclusion === "success" ? "success" : "failure"]);
  }
});

test("a check of the release that no runner took, or that did not run to its end, stops it and is not kept", async () => {
  // GitHub ends the job as cancelled when no runner takes it, but the run as a failure: only the job says which.
  for (const checked of ["cancelled", "skipped", null, undefined]) {
    const r = await gate(checked);
    assert.notEqual(r.code, 0, String(checked));
    assert.notEqual(r.outputs.ready, "true");
    assert.deepEqual(r.posts, []);
  }
});
