// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The workflows of the two releases (4rtofl/Gasho.GPUI#776): release.yml (Gasho Canary, every 15 minutes) and stable.yml
// (Gasho, by hand) build in the same jobs, of release-build.yml. node --test scripts/*.test.ts
import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "node:test";

const read = (name: string) => fs.readFileSync(new URL(`../${name}`, import.meta.url), "utf8");
const workflow = (name: string) => read(`.github/workflows/${name}`);
/** A workflow without its comments. */
const code = (name: string) => workflow(name).replace(/^\s*#.*\n/gm, "").replace(/ # .*$/gm, "");
const canary = code("release.yml");
const stable = code("stable.yml");
const build = code("release-build.yml");

/** The macOS check, which a release goes through (macos-gate.yml): not a pull request's. */
const darwin = code("darwin-check.yml");

/** The text of the job `name`: from its key to the next job's, its last line whole. */
function job(text: string, name: string): string {
  const start = text.indexOf(`\n  ${name}:\n`, text.indexOf("\njobs:\n"));
  assert.notEqual(start, -1, `the job ${name}`);
  const next = text.slice(start + 1).search(/\n  [a-z-]+:\n/);
  return next === -1 ? text.slice(start) : text.slice(start, start + 2 + next);
}

/** The scripts of the `run:` steps, those of several lines too. */
function runs(text: string): string[] {
  const lines = text.split("\n");
  return lines.flatMap((line, i) => {
    const m = /^(\s*)(?:- )?run: (.*)$/.exec(line);
    if (!m) return [];
    const rest: string[] = [];
    for (const l of lines.slice(i + 1)) {
      if (l.trim() !== "" && l.search(/\S/) <= m[1].length) break;
      rest.push(l);
    }
    return [[m[2], ...(/^[|>]/.test(m[2]) ? rest : [])].join("\n")];
  });
}

test("Gasho Canary and Gasho are built by the same jobs, each as its own app", () => {
  for (const [name, text, features] of [["release.yml", canary, "canary"], ["stable.yml", stable, '""']] as const) {
    const call = job(text, "build");
    assert.match(call, /\n {4}uses: \.\/\.github\/workflows\/release-build\.yml\n/, name);
    assert.ok(call.includes(`\n      features: ${features}\n`), `${name} builds with features: ${features}`);
    assert.doesNotMatch(text, /cargo |scripts\/native\.ts|scripts\/pack\.ts|matrix:/, `${name} builds nothing itself`);
  }
  // The build, Linux's packages, Windows's MSI and the check of the archives, on the Mac and in the release job, say which app it is.
  assert.equal(build.match(/GASHO_NATIVE_FEATURES: \$\{\{ inputs\.features \}\}/g)?.length, 5);
  assert.doesNotMatch(build, /GASHO_NATIVE_FEATURES: canary/);
});

test("Gasho Canary's release is started as before, with no input, and a Stable does not wait for it or take its place", () => {
  assert.match(canary, /\non:\n {2}workflow_dispatch:\n\n/);
  assert.match(canary, /\nconcurrency:\n {2}group: release\n {2}cancel-in-progress: false\n/);
  assert.match(canary, /run: node scripts\/release\.ts plan\n/);
  assert.doesNotMatch(canary, /stable/i);
  assert.match(stable, /\nconcurrency:\n {2}group: stable\n {2}cancel-in-progress: false\n/);
  assert.doesNotMatch(build, /\nconcurrency:/, "the caller's group holds the whole run");
});

test("what a person types reaches the scripts in the environment alone, never in the text of a command", () => {
  for (const [name, text] of [["release.yml", canary], ["stable.yml", stable], ["release-build.yml", build]] as const) {
    assert.ok(name !== "stable.yml" || runs(text).length > 0);
    for (const run of runs(text)) assert.doesNotMatch(run, /\$\{\{(?!\s*matrix\.platform\s*\}\})/, `${name}: ${run}`);
  }
  assert.match(job(stable, "plan"), /\n {10}WHAT: \$\{\{ inputs\.what \}\}\n {10}CANARY: \$\{\{ inputs\.canary \}\}\n/);
});

test("stable is moved only once the plan took the version, by the deploy key, which reaches no other job", () => {
  const move = job(stable, "move");
  assert.match(move, /\n {4}if: .*needs\.plan\.outputs\.move == 'true'/);
  assert.match(move, /ssh-key: \$\{\{ secrets\.STABLE_DEPLOY_KEY \}\}/);
  assert.match(move, /run: node scripts\/stable\.ts move\n/);
  assert.match(job(stable, "build"), /needs: \[plan, macos, move\]/);
  for (const f of fs.readdirSync(new URL("../.github/workflows/", import.meta.url))) {
    const uses = code(f).match(/secrets\.STABLE_DEPLOY_KEY/g)?.length ?? 0;
    assert.equal(uses, f === "stable.yml" ? move.match(/secrets\.STABLE_DEPLOY_KEY/g)!.length : 0, f);
  }
});

/**
 * The jobs that run after plan, in a release whose plan wrote `outputs`: their `needs` and `if` are read as GitHub reads
 * them. The jobs that run succeed, but for macos, which ends as the check it made did.
 */
function after(text: string, outputs: Record<string, string>, check: "success" | "failure" = "success"): string[] {
  type Ended = { result: string; outputs: Record<string, string> };
  // A plan that finds a failed check fails; so does Stable's when the check is still to end.
  const stops = outputs.macos === "failure" || (outputs.macos === "waiting" && text === stable);
  const needs: Record<string, Ended> = { plan: { result: stops ? "failure" : "success", outputs } };
  const names = [...text.slice(text.indexOf("\njobs:\n")).matchAll(/\n {2}([a-z-]+):(?=\n)/g)].map((m) => m[1]);
  assert.equal(names[0], "plan");
  const ran: string[] = [];
  for (const name of names.slice(1)) {
    const of = job(text, name);
    const before = (/\n {4}needs: \[?([^\]\n]+)\]?\n/.exec(of)?.[1] ?? "").split(", ");
    for (const n of before) assert.ok(needs[n], `${name} needs ${n}, a job above it`);
    const condition = (/\n {4}if: (.*)\n/.exec(of)?.[1] ?? "").replace(/^\$\{\{ (.*) \}\}$/, "$1");
    // Every name in it is a job it needs: GitHub reads another as empty.
    const js = condition
      .replaceAll("!cancelled()", "true")
      .replace(/needs\.([a-z-]+)\.(result|outputs\.([a-z]+))/g, (_, n: string, what: string, output?: string) => {
        assert.ok(before.includes(n), `${name} asks of ${n}, which it needs`);
        return JSON.stringify(what === "result" ? needs[n].result : (needs[n].outputs[output ?? ""] ?? ""));
      });
    assert.match(js, /^(?:true|"[^"]*"|'[^']*'|==|!=|&&|\|\||[() ])+$/, `${name}: ${condition}`);
    // Without a function of the kind, GitHub adds success(): every job before it succeeded, none was skipped.
    const goes = (condition.includes("cancelled()") || before.every((n) => needs[n].result === "success")) && new Function(`return ${js}`)() === true;
    if (goes) ran.push(name);
    const passed = name !== "macos" || check === "success";
    needs[name] = { result: !goes ? "skipped" : passed ? "success" : "failure", outputs: goes && name === "macos" && passed ? { ready: "true" } : {} };
  }
  return ran;
}

/** The steps of a job, each with the comments left out. */
const steps = (text: string) => text.split(/\n(?= {6}- )/).slice(1);

// 4rtofl/Gasho.GPUI#918: a job of its own to read the result, and one to decide, each waited for a runner.
test("a commit whose macOS check passed is built right after plan, with no job for the check's result", () => {
  assert.deepEqual(after(canary, { macos: "success" }), ["build"]);
  assert.deepEqual(after(stable, { macos: "success", move: "true" }), ["move", "build"]);
  assert.deepEqual(after(stable, { macos: "success", move: "false" }), ["build"], "a fix, or a tag still to publish");
});

test("no job runs after plan while the check is still to end, when it failed, or when there is nothing to release", () => {
  for (const [name, text] of [["release.yml", canary], ["stable.yml", stable]] as const) {
    for (const macos of ["waiting", "failure", "", "odd"]) assert.deepEqual(after(text, { macos, move: "true" }), [], `${name}: ${macos}`);
  }
});

test("a commit without a result is checked in the release, which builds it only when that check passed", () => {
  assert.deepEqual(after(canary, { macos: "none" }), ["macos", "build"]);
  assert.deepEqual(after(canary, { macos: "none" }, "failure"), ["macos"]);
  assert.deepEqual(after(stable, { macos: "none", move: "true" }), ["macos", "move", "build"]);
  assert.deepEqual(after(stable, { macos: "none", move: "false" }), ["macos", "build"]);
  assert.deepEqual(after(stable, { macos: "none", move: "true" }, "failure"), ["macos"], "stable is not moved either");
});

// 4rtofl/Gasho.Epic#1549: pull requests are not checked on macOS, those to stable neither.
test("plan reads the macOS result of the commit to release, of both apps, once there is one", () => {
  const callers = fs.readdirSync(new URL("../.github/workflows/", import.meta.url)).filter((f) => code(f).includes("uses: ./.github/workflows/release-build.yml"));
  assert.deepEqual(callers.sort(), ["release.yml", "stable.yml"]);
  for (const f of callers) {
    const text = code(f);
    const plan = job(text, "plan");
    assert.match(plan, /\n {6}macos: \$\{\{ steps\.macos\.outputs\.result \}\}\n/, f);
    assert.match(plan, /\n {6}sha: \$\{\{ steps\.macos\.outputs\.sha \}\}\n/, f);
    const read = steps(plan).find((s) => s.includes("scripts/macos-ci.ts")) ?? "";
    assert.match(read, /^ {6}- id: macos\n {8}if: steps\.plan\.outputs\.todo == 'true'\n {8}run: node scripts\/macos-ci\.ts result "\$REF"\n/, f);
    // The commit the build takes too: the one to release, or that of a tag still to publish.
    assert.match(read, /\n {10}REF: \$\{\{ steps\.plan\.outputs\.ref \}\}\n/, f);
    assert.match(job(text, "build"), /\n {6}ref: \$\{\{ needs\.plan\.outputs\.ref \}\}\n/, f);
    const macos = job(text, "macos");
    assert.match(macos, /\n {4}uses: \.\/\.github\/workflows\/macos-gate\.yml\n/, f);
    assert.match(macos, /\n {6}sha: \$\{\{ needs\.plan\.outputs\.sha \}\}\n/, f);
    // What macos-gate.yml's jobs ask for: a called workflow gets no more than its caller's job has.
    assert.match(macos, /\n {4}permissions:\n {6}actions: read\n {6}contents: read\n {6}statuses: write\n {4}uses:/, f);
  }
  // Not success(): a job skipped before them (the check of a commit that has its result) could make it false.
  assert.match(job(build, "native"), /\n {4}if: \$\{\{ !cancelled\(\) \}\}\n/);
  assert.match(job(build, "release"), /\n {4}if: \$\{\{ !cancelled\(\) && needs\.native\.result == 'success' \}\}\n/);
});

test("plan may read the macOS result, and writes nothing it did not before", () => {
  const permissions = (text: string) => /\n {4}permissions:\n((?: {6}.*\n)+)/.exec(text)?.[1].trim().split(/\n */).sort();
  // contents: write is what the workflow gives every job: to narrow it is 4rtofl/Gasho.Epic#1331's.
  assert.deepEqual(permissions(job(canary, "plan")), ["checks: read", "contents: write", "pull-requests: read", "statuses: read"]);
  assert.match(canary, /\npermissions:\n {2}contents: write\n {2}pull-requests: read\n {2}id-token: write\n {2}attestations: write\n\n/);
  assert.deepEqual(permissions(job(stable, "plan")), ["checks: read", "contents: read", "statuses: read"]);
  assert.match(stable, /\npermissions:\n {2}contents: read\n\n/);
});

test("a Stable whose commit is still being checked fails in plan, for a person to start it again", () => {
  const waiting = steps(job(stable, "plan")).at(-1) ?? "";
  assert.match(waiting, /^ {6}- if: steps\.macos\.outputs\.result == 'waiting'\n/);
  assert.ok(waiting.includes('echo "::error::出すコミットの macOS の確かめがまだ終わっていないので、何も変えずに止めました。終わったら、同じ入力でもう一度動かしてください（CONTRIBUTING.md「macOS の確かめ」）"\n'));
  assert.match(waiting, /\n +exit 1\n/);
  // Gasho Canary's is started again by itself, so it succeeds.
  assert.doesNotMatch(canary, /waiting|exit 1/);
});

// 7: the ruleset of stable asks for these (docs/release.md).
test("a pull request to stable runs the checks main requires", () => {
  const ci = code("ci.yml");
  // No branch is named: a pull request to any runs them. Only a push to main does.
  assert.match(ci, /\non:\n {2}pull_request:\n {2}push:\n {4}branches: \[main\]\n/);
  const required = ["fmt", "clippy (linux-x64)", "test (linux-x64)", "windows-x64"];
  const contributing = read("CONTRIBUTING.md");
  const listed = contributing.slice(contributing.indexOf("## 必須のチェック"), contributing.indexOf("- `epic-approved`"));
  assert.deepEqual([...listed.matchAll(/^- `([^`]+)`/gm)].map((m) => m[1]), required);
  // The ruleset a person makes from docs/release.md asks for the same: a check that no pull request gets would hold every one.
  const ruleset = JSON.parse(/<<'JSON'\n([\s\S]*?)\n *JSON\n/.exec(read("docs/release.md"))?.[1] ?? "");
  const rule = ruleset.rules.find((r: { type: string }) => r.type === "required_status_checks");
  assert.deepEqual(rule.parameters.required_status_checks.map((c: { context: string }) => c.context), required);
  assert.match(job(ci, "fmt"), /name: fmt\n/);
  assert.match(job(ci, "linux"), /name: \$\{\{ matrix\.command \}\} \(linux-x64\)\n[\s\S]*command: \[clippy, test\]/);
  assert.match(job(ci, "other"), /\n {4}name: windows-x64\n/);
  assert.doesNotMatch(job(ci, "fmt"), /\n {4}if: /, "fmt is skipped for no branch");
  // Nor are these, and only a pull request to main leaves their steps out (skip-heavy.test.ts).
  for (const name of ["linux", "other"]) assert.match(job(ci, name), /\n {4}if: \$\{\{ !cancelled\(\) \}\}\n/, `${name} is skipped for no branch`);
  assert.match(job(ci, "judge"), /\n {4}if: github\.event_name == 'pull_request' && github\.base_ref == 'main'\n/);
});

// 6: Gasho.app, before a Stable is cut: the release alone has Apple's secrets.
test("the macOS check signs Gasho.app too, checks it as the release does, and starts it from its zip", () => {
  const step = job(darwin, "darwin").split(/\n(?= {6}- )/).find((s) => s.includes("Gasho.app/Contents/MacOS/gasho-gpui")) ?? "";
  // It checks older commits too, those a release still has to publish: before scripts/stable.ts there was no Gasho.app.
  assert.match(step, /run: \|\n\s+if \[ ! -f scripts\/stable\.ts \]; then\n.*\n\s+exit 0\n\s+fi\n/);
  for (const run of ["node scripts/native.ts\n", "node scripts/pack.ts && node scripts/check-release.ts\n", 'node scripts/check-launch.ts "dist/launch/Gasho.app/Contents/MacOS/gasho-gpui"']) assert.ok(step.includes(run), run);
  assert.match(step, /GASHO_SIGNING: trial/);
  assert.match(step, /GASHO_SIGNING_REQUIRED: trial/);
  assert.doesNotMatch(step, /GASHO_NATIVE_FEATURES/);
});

// 8
test("docs/release.md says how to cut a Stable, how to fix it, and what a person sets up", () => {
  const release = read("docs/release.md");
  const section = release.slice(release.indexOf("\n## Gasho（Stable）を出す\n"), release.indexOf("\n## 署名\n"));
  for (const said of ["stable.yml", "gpui-stable-v", "cherry-pick", "STABLE_DEPLOY_KEY", "ルールセット", "Deploy keys", "`stable.json` の `gpui`", "gh workflow run stable.yml", "GPUI_PRERELEASE", "macos.yml", "macOS の確かめ"]) assert.ok(section.includes(said), said);
});
