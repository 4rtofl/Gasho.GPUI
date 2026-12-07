// How release.ts decides the next version from the series of 4rtofl/Gasho.Epic's versions.json, in a git repository of
// its own with versions.json in a file: URL, and what the release says: node --test scripts/*.test.ts
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { pathToFileURL } from "node:url";
import { after, test } from "node:test";
import { makePlan, nextVersion, parseSeries, planOutputs, readSeries, releaseNotes, reuseTag, seriesFromMessage } from "./release.ts";

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gpui-release-"));
after(() => fs.rmSync(dir, { recursive: true, force: true }));

let repos = 0;

/** A repository with one commit of a gasho-gpui at 0.1.0, and the tags `tags` on it. */
function repo(tags: string[] = []): { root: string; git: (...args: string[]) => string; change: (file: string) => void } {
  const root = path.join(dir, `repo-${repos++}`);
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  fs.writeFileSync(path.join(root, "Cargo.toml"), '[package]\nname = "gasho-gpui"\nversion = "0.1.0"\n');
  fs.writeFileSync(path.join(root, "src/main.rs"), "fn main() {}\n");
  fs.writeFileSync(path.join(root, "README.md"), "# Gasho.GPUI\n");
  const git = (...args: string[]) =>
    execFileSync("git", ["-c", "user.name=test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false", ...args], {
      cwd: root,
      encoding: "utf8",
      env: { ...process.env, GIT_CONFIG_GLOBAL: os.devNull, GIT_CONFIG_NOSYSTEM: "1" },
    }).trim();
  git("init", "-q", "-b", "main");
  git("add", ".");
  git("commit", "-q", "-m", "first");
  for (const t of tags) git("tag", t);
  const change = (file: string) => {
    fs.appendFileSync(path.join(root, file), "// changed\n");
    git("commit", "-q", "-am", `change ${file}`);
  };
  return { root, git, change };
}

function versionsUrl(text: string): string {
  const file = path.join(dir, `versions-${repos++}.json`);
  fs.writeFileSync(file, text);
  return pathToFileURL(file).href;
}

const series = (s: string, issue = 110) => versionsUrl(JSON.stringify({ series: s, issue }));
const noPulls = () => [];

test("the first release, with no gpui-v tag yet, is <series>.0", async () => {
  const { root } = repo(["daemon-v1.8.0"]);
  const plan = await makePlan({ root, published: [], versionsUrl: series("1.8"), pulls: noPulls });
  assert.equal(plan.release?.version, "1.8.0");
  assert.equal(plan.release?.tag, "gpui-v1.8.0");
  assert.equal(plan.release?.bump, "first");
  assert.equal(planOutputs(plan).todo, "true");
});

test("the first release stops without a series", async () => {
  const { root } = repo();
  await assert.rejects(makePlan({ root, published: [], versionsUrl: versionsUrl("not json"), pulls: noPulls }), /cannot read the series/);
  await assert.rejects(makePlan({ root, published: [], versionsUrl: pathToFileURL(path.join(dir, "missing.json")).href, pulls: noPulls }), /cannot read the series/);
});

test("a newer series makes <series>.0, even with no change", async () => {
  const { root } = repo(["gpui-v1.7.3"]);
  const plan = await makePlan({ root, published: ["1.7.3"], versionsUrl: series("1.8", 107), pulls: noPulls });
  assert.equal(plan.release?.version, "1.8.0");
  assert.equal(plan.release?.bump, "series");
  assert.deepEqual(plan.release?.series, { series: "1.8", issue: 107 });
  assert.equal(planOutputs(plan).todo, "true");
});

test("the same series raises z when the sources changed", async () => {
  const { root, change } = repo(["gpui-v1.8.0"]);
  change("src/main.rs");
  const plan = await makePlan({ root, published: ["1.8.0"], versionsUrl: series("1.8"), pulls: () => [{ number: 30, title: "直す" }] });
  assert.equal(plan.release?.version, "1.8.1");
  assert.equal(plan.release?.bump, "patch");
  assert.deepEqual(plan.release?.pulls, [30]);
});

test("the same series with no change in the sources releases nothing", async () => {
  const { root, change } = repo(["gpui-v1.8.0"]);
  change("README.md");
  const plan = await makePlan({ root, published: ["1.8.0"], versionsUrl: series("1.8"), pulls: noPulls });
  assert.equal(plan.release, undefined);
  assert.equal(planOutputs(plan).todo, "false");
  assert.equal(planOutputs(plan).release, "false");
});

test("a series older than the last tag stops the plan", async () => {
  const { root, change } = repo(["gpui-v1.8.2"]);
  change("src/main.rs");
  await assert.rejects(makePlan({ root, published: ["1.8.2"], versionsUrl: series("1.7"), pulls: noPulls }), /older/);
});

test("versions.json that cannot be read, or is not {series, issue}, stops the plan", async () => {
  const { root } = repo(["gpui-v1.8.0"]);
  for (const url of [pathToFileURL(path.join(dir, "missing.json")).href, versionsUrl("<html>"), versionsUrl('{"series": "1.8"}'), versionsUrl('{"series": "1.8.0", "issue": 1}')]) {
    await assert.rejects(makePlan({ root, published: ["1.8.0"], versionsUrl: url, pulls: noPulls }), /cannot read the series/, url);
  }
});

test("a tag without a published release is published alone", async () => {
  const { root, change } = repo(["gpui-v1.8.0"]);
  change("src/main.rs");
  const plan = await makePlan({ root, published: [], versionsUrl: series("1.8"), pulls: noPulls });
  assert.equal(plan.pending, "gpui-v1.8.0");
  assert.equal(plan.ref, "gpui-v1.8.0");
  assert.equal(plan.release, undefined);
  assert.equal(planOutputs(plan).todo, "true");
});

test("nextVersion follows the series", () => {
  assert.deepEqual(nextVersion("1.0.14", "1.3", false), { version: "1.3.0", bump: "series" });
  assert.deepEqual(nextVersion("1.3.2", "2.0", false), { version: "2.0.0", bump: "series" });
  assert.deepEqual(nextVersion("1.3.9", "1.3", true), { version: "1.3.10", bump: "patch" });
  assert.equal(nextVersion("1.3.0", "1.3", false), undefined);
  assert.throws(() => nextVersion("2.0.0", "1.9", true), /older/);
});

test("versions.json is {series, issue}; anything else is refused", () => {
  assert.deepEqual(parseSeries('{"series": "1.8", "issue": 107}\n'), { series: "1.8", issue: 107 });
  for (const bad of ["", "not json", "{}", '{"series": "1.3"}', '{"series": 1.3, "issue": 6}', '{"series": "1.3.0", "issue": 6}', '{"series": "1.3", "issue": "6"}', '{"series": "1.3", "issue": 0}', "null"]) {
    assert.throws(() => parseSeries(bad), Error, bad);
  }
});

test("the series is read over http too", async () => {
  const server = http.createServer((req, res) => {
    if (req.url === "/versions.json") res.end('{"series": "2.0", "issue": 12}');
    else res.writeHead(404).end("Not Found");
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  try {
    const { port } = server.address() as { port: number };
    assert.deepEqual(await readSeries(`http://127.0.0.1:${port}/versions.json`), { series: "2.0", issue: 12 });
    await assert.rejects(readSeries(`http://127.0.0.1:${port}/missing.json`), /404/);
  } finally {
    server.close();
  }
});

test("the release says the Gasho.Epic issue that moved the series", () => {
  const s = { series: "1.8", issue: 107 };
  const pulls = [{ number: 30, title: "直す" }];
  assert.equal(releaseNotes("1.8.0", "1.7.3", [], s), "gasho-gpui 1.7.3 → 1.8.0（系列 1.8 に上げる。4rtofl/Gasho.Epic#107）\n\n## マージした PR\n\nなし\n");
  assert.equal(releaseNotes("1.8.1", "1.8.0", pulls, s), "gasho-gpui 1.8.0 → 1.8.1（修正）\n\n## マージした PR\n\n- #30 直す\n");
  assert.equal(releaseNotes("1.8.0", undefined, []), "gasho-gpui 1.8.0（最初の公開）\n");
});

test("a re-run whose tag was pushed already goes to the tag, and a tag with other files stops it", () => {
  const { root, git } = repo();
  const base = git("rev-parse", "HEAD");
  assert.equal(reuseTag(root, "gpui-v1.8.0"), false);

  // The first try: the version committed and tagged. The re-run starts again from base, with the version written.
  const write = (version: string) => fs.writeFileSync(path.join(root, "Cargo.toml"), `[package]\nname = "gasho-gpui"\nversion = "${version}"\n`);
  write("1.8.0");
  git("commit", "-q", "-am", "gasho-gpui 1.8.0 を公開する");
  git("tag", "gpui-v1.8.0");
  const tagged = git("rev-parse", "HEAD");
  git("reset", "-q", "--hard", base);
  write("1.8.0");
  assert.equal(reuseTag(root, "gpui-v1.8.0"), true);
  assert.equal(git("rev-parse", "HEAD"), tagged);
  assert.equal(git("status", "--porcelain"), "");

  git("reset", "-q", "--hard", base);
  write("1.8.1");
  assert.throws(() => reuseTag(root, "gpui-v1.8.0"), /other files/);
  assert.equal(git("rev-parse", "HEAD"), base);
});

test("the series and its Gasho.Epic issue are read back from the commit of the version", () => {
  const message = "gasho-gpui 1.8.0 を公開する\n\ngasho-gpui 1.7.3 → 1.8.0（系列 1.8 に上げる。4rtofl/Gasho.Epic#107）：#30\n";
  assert.deepEqual(seriesFromMessage(message, "1.8.0"), { series: "1.8", issue: 107 });
  assert.equal(seriesFromMessage(message, "1.9.0"), undefined);
  assert.equal(seriesFromMessage("gasho-gpui 1.8.1 を公開する\n\ngasho-gpui 1.8.0 → 1.8.1（修正）\n", "1.8.1"), undefined);
  assert.equal(seriesFromMessage("系列 1.8 に上げる。4rtofl/GashoXEpic#107", "1.8.0"), undefined);
});
