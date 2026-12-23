// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// CI builds and tests both apps (docs/canary.md): Gasho, the default build, and Gasho Canary, with the cargo feature
// canary, in the same required checks. node --test scripts/*.test.ts
import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "node:test";

const ci = fs.readFileSync(new URL("../.github/workflows/ci.yml", import.meta.url), "utf8");

/** The text of the job `name` of ci.yml: from its key to the next job's. */
function job(name: string): string {
  const start = ci.indexOf(`\n  ${name}:\n`);
  assert.notEqual(start, -1, `ci.yml has the job ${name}`);
  const next = ci.slice(start + 1).search(/\n  [a-z-]+:\n/);
  return next === -1 ? ci.slice(start) : ci.slice(start, start + 1 + next);
}

test("Linux's clippy and test check Gasho and Gasho Canary, under the names the ruleset requires", () => {
  const linux = job("linux");
  assert.match(linux, /name: \$\{\{ matrix\.command \}\} \(linux-x64\)/);
  assert.match(linux, /cargo clippy --all-targets --locked -- -D warnings/);
  assert.match(linux, /cargo clippy --all-targets --locked --features canary -- -D warnings/);
  assert.match(linux, /cargo test --locked\b(?! --features)/);
  assert.match(linux, /cargo test --locked --features canary/);
});

test("macOS's and Windows's jobs check both apps too", () => {
  const other = job("other");
  for (const run of [
    "cargo clippy --all-targets --locked -- -D warnings",
    "cargo clippy --all-targets --locked --features canary -- -D warnings",
    "cargo test --locked\n",
    "cargo test --locked --features canary",
  ]) {
    assert.ok(other.includes(run), `other runs ${run.trim()}`);
  }
});

// 4rtofl/Gasho.GPUI#766: the app is Gasho Canary's, so CI signs the build the release signs.
test("macOS's job signs Gasho Canary, checks its app as the release does, and starts it from its zip", () => {
  const steps = job("other").split(/\n(?= {6}- )/);
  const step = (run: string) => steps.find((s) => s.includes(run)) ?? "";
  assert.match(step("node scripts/native.ts"), /\n {10}GASHO_NATIVE_FEATURES: canary\b/);
  assert.match(step("node scripts/check-release.ts"), /\n {10}GASHO_NATIVE_FEATURES: canary\b/);
  const launch = step("node scripts/check-launch.ts");
  assert.ok(launch.includes("ditto -x -k dist/release/gasho-gpui-darwin-arm64.zip dist/launch"));
  assert.ok(launch.includes('node scripts/check-launch.ts "dist/launch/Gasho Canary.app/Contents/MacOS/gasho-gpui"'));
});

test("A draft pull request makes no job on macOS, and leaving draft makes it", () => {
  // GitHub counts a job skipped by `if` as a success, so the matrix itself must leave darwin-arm64 out.
  const m = job("other").match(/include: >-\s+\$\{\{ fromJSON\(github\.event\.pull_request\.draft\s+&& '(.*)'\s+\|\| '(.*)'\) \}\}/);
  assert.ok(m, "other's matrix depends on the draft");
  const windows = { platform: "windows-x64", os: "windows-latest" };
  assert.deepEqual(JSON.parse(m[1]), [windows]);
  assert.deepEqual(JSON.parse(m[2]), [{ platform: "darwin-arm64", os: "macos-15" }, windows]);
  assert.match(ci, /\n  pull_request:\n    types: \[opened, synchronize, reopened, ready_for_review\]\n/);
  // No other job of CI takes a macOS runner.
  assert.equal(ci.match(/macos-/g)?.length, 1);
});
