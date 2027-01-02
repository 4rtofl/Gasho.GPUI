// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// linux-x64 is built on Ubuntu 22.04 (glibc 2.35) by the release, CI and build.yml alike, and what CI builds is started
// on Ubuntu 22.04 and 24.04 (4rtofl/Gasho.GPUI#775): node --test scripts/*.test.ts
import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "node:test";

const workflow = (name: string) => fs.readFileSync(new URL(`../.github/workflows/${name}.yml`, import.meta.url), "utf8");

/** The text of the job `name` of a workflow: from its key to the next job's. */
function job(text: string, name: string): string {
  const start = text.indexOf(`\n  ${name}:\n`);
  assert.notEqual(start, -1, `there is the job ${name}`);
  const next = text.slice(start + 1).search(/\n  [a-z-]+:\n/);
  return next === -1 ? text.slice(start) : text.slice(start, start + 1 + next);
}

/** The steps of a job, each from its dash. */
const steps = (text: string) => text.slice(text.indexOf("\n    steps:\n")).split(/\n(?= {6}- )/).slice(1);

/** The step that makes the bare container ready to build, without its `if`. */
function setup(text: string): string {
  const step = steps(text).find((s) => s.includes("- name: Ubuntu 22.04"));
  assert.ok(step, "it makes the container ready");
  return step.replace(/\n {8}if: .*/, "").replace(/\n {6}#.*/g, "").trimEnd();
}

// Gasho Canary's release and Gasho's are both built by release-build.yml (release-workflow.test.ts).
test("the release builds linux-x64, and it alone, in a container of ubuntu:22.04", () => {
  const native = job(workflow("release-build"), "native");
  assert.match(native, /\n {10}- platform: linux-x64\n {12}runner: ubuntu-latest\n {12}container: ubuntu:22\.04\n/);
  assert.equal(native.match(/container: ubuntu/g)?.length, 1);
  assert.match(native, /\n {4}container: \$\{\{ matrix\.container \}\}\n/);
  // Before the first step that needs git, which the container has only once it is ready.
  assert.ok(steps(native)[0].includes("- name: Ubuntu 22.04"));
  assert.match(steps(native)[0], /\n {8}if: matrix\.platform == 'linux-x64'\n/);
});

test("CI and build.yml build linux-x64 in a container of ubuntu:22.04, made ready as the release's", () => {
  const want = setup(job(workflow("release-build"), "native"));
  for (const text of [job(workflow("ci"), "linux"), job(workflow("build"), "build"), job(workflow("packages"), "build")]) {
    assert.match(text, /\n {4}container: ubuntu:22\.04\n/);
    assert.equal(setup(text), want);
  }
});

test("CI checks the program of linux-x64 as the release does, and starts it on Ubuntu 22.04 and 24.04", () => {
  const ci = workflow("ci");
  const linux = job(ci, "linux");
  assert.match(linux, /run: node scripts\/native\.ts\n/);
  assert.match(linux, /node scripts\/pack\.ts && node scripts\/check-release\.ts\n/);
  const launch = job(ci, "launch");
  assert.match(launch, /\n {8}ubuntu: \["22\.04", "24\.04"\]\n/);
  assert.match(launch, /\n {4}container: ubuntu:\$\{\{ matrix\.ubuntu \}\}\n/);
  assert.match(launch, /xvfb-run .*node scripts\/check-launch\.ts dist\/launch\/gasho-gpui\n/);
  // The libraries it runs with, and none of those it is built with.
  assert.doesNotMatch(launch, /-dev\b/);
});
