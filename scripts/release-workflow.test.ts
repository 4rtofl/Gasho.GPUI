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

/** The text of the job `name`: from its key to the next job's. */
function job(text: string, name: string): string {
  const start = text.indexOf(`\n  ${name}:\n`, text.indexOf("\njobs:\n"));
  assert.notEqual(start, -1, `the job ${name}`);
  const next = text.slice(start + 1).search(/\n  [a-z-]+:\n/);
  return next === -1 ? text.slice(start) : text.slice(start, start + 1 + next);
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
  // Both the build and the check of the archives, on the Mac and in the release job, say which app it is.
  assert.equal(build.match(/GASHO_NATIVE_FEATURES: \$\{\{ inputs\.features \}\}/g)?.length, 3);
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
  assert.match(move, /\n {4}needs: plan\n/);
  assert.match(move, /if: needs\.plan\.outputs\.move == 'true'/);
  assert.match(move, /ssh-key: \$\{\{ secrets\.STABLE_DEPLOY_KEY \}\}/);
  assert.match(move, /run: node scripts\/stable\.ts move\n/);
  assert.match(job(stable, "build"), /needs: \[plan, move\]/);
  for (const f of fs.readdirSync(new URL("../.github/workflows/", import.meta.url))) {
    const uses = code(f).match(/secrets\.STABLE_DEPLOY_KEY/g)?.length ?? 0;
    assert.equal(uses, f === "stable.yml" ? move.match(/secrets\.STABLE_DEPLOY_KEY/g)!.length : 0, f);
  }
});

// 7: the ruleset of stable asks for these (README.md).
test("a pull request to stable runs the checks main requires", () => {
  const ci = code("ci.yml");
  // No branch is named: a pull request to any runs them. Only a push to main does.
  assert.match(ci, /\non:\n {2}pull_request:\n {4}types: \[[^\]]*\bready_for_review\b[^\]]*\]\n {2}push:\n {4}branches: \[main\]\n/);
  const required = ["fmt", "clippy (linux-x64)", "test (linux-x64)", "darwin-arm64", "windows-x64"];
  const contributing = read("CONTRIBUTING.md");
  for (const check of required) assert.ok(contributing.includes(`- \`${check}\``), check);
  assert.match(job(ci, "fmt"), /name: fmt\n/);
  assert.match(job(ci, "linux"), /name: \$\{\{ matrix\.command \}\} \(linux-x64\)\n[\s\S]*command: \[clippy, test\]/);
  assert.match(job(ci, "other"), /name: \$\{\{ matrix\.platform \}\}\n[\s\S]*"platform":"darwin-arm64"[\s\S]*"platform":"windows-x64"/);
  for (const name of ["fmt", "linux", "other"]) assert.doesNotMatch(job(ci, name), /\n {4}if: /, `${name} is skipped for no branch`);
});

// 6: Gasho.app, before a Stable is cut: the release alone has Apple's secrets.
test("CI signs Gasho.app too, checks it as the release does, and starts it from its zip", () => {
  const step = job(code("ci.yml"), "other").split(/\n(?= {6}- )/).find((s) => s.includes("Gasho.app/Contents/MacOS/gasho-gpui")) ?? "";
  assert.match(step, /if: matrix\.platform == 'darwin-arm64'/);
  for (const run of ["node scripts/native.ts\n", "node scripts/pack.ts && node scripts/check-release.ts\n", 'node scripts/check-launch.ts "dist/launch/Gasho.app/Contents/MacOS/gasho-gpui"']) assert.ok(step.includes(run), run);
  assert.match(step, /GASHO_SIGNING: trial/);
  assert.match(step, /GASHO_SIGNING_REQUIRED: trial/);
  assert.doesNotMatch(step, /GASHO_NATIVE_FEATURES/);
});

// 8
test("README says how to cut a Stable, how to fix it, and what a person sets up", () => {
  const readme = read("README.md");
  // 4rtofl/Gasho.Epic's documents point to the section「リリース」for how the workflow is started.
  const release = readme.slice(readme.indexOf("\n## リリース\n"));
  const section = release.slice(release.indexOf("### Gasho（Stable）を出す"), release.indexOf("### 署名"));
  for (const said of ["stable.yml", "gpui-stable-v", "cherry-pick", "STABLE_DEPLOY_KEY", "ルールセット", "Deploy keys", "`stable.json` の `gpui`", "gh workflow run stable.yml", "GPUI_PRERELEASE"]) assert.ok(section.includes(said), said);
});
