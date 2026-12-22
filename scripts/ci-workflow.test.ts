// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// CI builds and tests both apps (docs/canary.md): Gasho, the default build, and Gasho Canary, with the cargo feature
// canary, in the same required checks, and the translations in fmt. node --test scripts/*.test.ts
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

test("fmt checks the translations against what the pull request is to go into", () => {
  const fmt = job("fmt");
  assert.match(fmt, /name: fmt\n/);
  assert.match(fmt, /node scripts\/check-translations\.ts --locked --base HEAD\^1\n/);
  // HEAD^1 is that branch's tip, or main's commit before, only where the checkout has it.
  assert.match(fmt, /fetch-depth: 2\n/);
});
