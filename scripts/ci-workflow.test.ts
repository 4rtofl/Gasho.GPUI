// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// CI builds and tests both apps (docs/canary.md): Gasho, the default build, and Gasho Canary, with the cargo feature
// canary, each with every crate of the workspace, in the same required checks, and the translations in fmt. macOS is checked after a pull request, on main and
// before a release (4rtofl/Gasho.GPUI#814). node --test scripts/*.test.ts
import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "node:test";
import { MAIN_CHECK, ownCheck } from "./macos-ci.ts";

const WORKFLOWS = new URL("../.github/workflows/", import.meta.url);
const read = (file: string) => fs.readFileSync(new URL(file, WORKFLOWS), "utf8");
/** Without its comments, which name what is elsewhere. */
const code = (file: string) => read(file).replace(/^\s*#.*\n/gm, "");
const ci = read("ci.yml");

/** The text of the job `name` of a workflow: from its key to the next job's, its last line whole. */
function job(name: string, workflow = ci): string {
  const jobs = workflow.slice(workflow.indexOf("\njobs:\n"));
  const start = jobs.indexOf(`\n  ${name}:\n`);
  assert.notEqual(start, -1, `the workflow has the job ${name}`);
  const next = jobs.slice(start + 1).search(/\n  [a-z-]+:\n/);
  return next === -1 ? jobs.slice(start) : jobs.slice(start, start + 2 + next);
}

test("Linux's clippy and test check Gasho and Gasho Canary, under the names the ruleset requires", () => {
  const linux = job("linux");
  assert.match(linux, /name: \$\{\{ matrix\.command \}\} \(linux-x64\)/);
  assert.match(linux, /cargo clippy --workspace --all-targets --locked -- -D warnings/);
  assert.match(linux, /cargo clippy --workspace --all-targets --locked --features canary -- -D warnings/);
  assert.match(linux, /cargo test --workspace --locked\b(?! --features)/);
  assert.match(linux, /cargo test --workspace --locked --features canary/);
});

// 4rtofl/Gasho.GPUI#1077: side by side, a pull request waits for the longer of the two, not for their sum.
test("Each app's tests are in a job of their own, with a cache of its own", () => {
  const linux = job("linux");
  assert.match(linux, /\n {8}command: \[clippy, test-gasho, test-canary\]\n/);
  assert.match(linux, /\n {10}- command: test-gasho\n {12}run: cargo test --workspace --locked\n/);
  assert.match(linux, /\n {10}- command: test-canary\n {12}run: cargo test --workspace --locked --features canary\n/);
  assert.match(linux, /\n {10}key: \$\{\{ matrix\.command \}\}-ubuntu-22\.04\n/);
  const windows = job("other");
  assert.match(windows, /\n {4}name: windows-x64 \(\$\{\{ matrix\.app \}\}\)\n/);
  assert.match(windows, /\n {8}app: \[gasho, canary\]\n/);
  assert.match(windows, /\n {10}- app: gasho\n {12}clippy: cargo clippy --workspace --all-targets --locked -- -D warnings\n {12}test: cargo test --workspace --locked\n/);
  assert.match(
    windows,
    /\n {10}- app: canary\n {12}clippy: cargo clippy --workspace --all-targets --locked --features canary -- -D warnings\n {12}test: cargo test --workspace --locked --features canary\n/,
  );
  assert.match(windows, /\n {10}key: \$\{\{ matrix\.app \}\}\n/);
  // Each command of the matrix is run, and no other clippy or test beside it.
  for (const run of ["clippy", "test"]) assert.ok(windows.includes(`\n      - name: ${run}\n        run: \${{ matrix.${run} }}\n`), run);
  assert.equal(windows.match(/cargo (?:clippy|test)/g)?.length, 4);
});

test("Linux's archive, which the job launch starts, is built after Gasho Canary's tests alone", () => {
  const steps = job("linux").split(/\n(?= {6}- )/);
  for (const run of ["cargo clean --locked -p gasho-gpui", "node scripts/native.ts", "node scripts/pack.ts", "name: launch-linux-x64"]) {
    const step = steps.find((s) => s.includes(run)) ?? "";
    assert.match(step, /^ {6}- if: matrix\.command == 'test-canary'\n/, run);
  }
  // Both apps' tests run the app parts.
  assert.match(steps.find((s) => s.includes("node scripts/wasm-probe.ts")) ?? "", /^ {6}- if: matrix\.command != 'clippy'\n/);
});

test("Linux's test lets go of the tests' programs before it builds the archive, which the disk has no room for beside them", () => {
  const linux = job("linux");
  const steps = ["- run: ${{ matrix.run }}", "cargo clean --locked -p gasho-gpui", "node scripts/native.ts", "node scripts/pack.ts"];
  const at = steps.map((step) => linux.indexOf(step));
  assert.ok(!at.includes(-1), `${at}`);
  assert.deepEqual(at, at.toSorted((a, b) => a - b));
});

// 4rtofl/Gasho.GPUI#921: how many of the heavy jobs may run at once, of the 20 the organization has for everything.
const WINDOWS_CAP = 8;
const LINUX_CAP = 12;

/** The job's own `concurrency`, its lines without their indent: an alias (`*name`) is its anchor's (`&name`). */
function concurrency(name: string): string {
  const own = /\n {4}concurrency:(.*)\n((?: {6}.*\n)*)/.exec(job(name, code("ci.yml")));
  assert.ok(own, `${name} has a concurrency of its own`);
  const alias = /^ \*(\w+)$/.exec(own[1])?.[1];
  const block = alias ? new RegExp(`\\n {4}concurrency: &${alias}\\n((?: {6}.*\\n)+)`).exec(code("ci.yml"))?.[1] : own[2];
  assert.ok(block, `${name}'s concurrency is written out`);
  return block.replace(/^ {6}/gm, "");
}

/** The group the job is in, in the run `run_number` of CI: what GitHub makes of the expressions in its name. */
function group(name: string, run_number: number, matrix: { command?: string; app?: string }): string {
  const text = /^group: (?:>-\n((?: {2}.*\n)+)|(.+)\n)/m.exec(concurrency(name));
  assert.ok(text, `${name}'s concurrency has a group`);
  const template = (text[1] ?? text[2]).trim().replace(/\s*\n\s*/g, " ");
  const endsWith = (s: unknown, end: string) => String(s).toLowerCase().endsWith(end.toLowerCase());
  // `||`, `&&` and the quoted strings mean the same in JavaScript.
  return template.replace(/\$\{\{(.+?)\}\}/g, (_, expression) =>
    String(new Function("github", "matrix", "endsWith", `return (${expression});`)({ run_number: String(run_number) }, matrix, endsWith)));
}

const RUNS = Array.from({ length: 200 }, (_, i) => 1800 + i);

/** Every group the job can be in, each of which one job at a time runs in. */
function groups(name: string, matrix: { command?: string; app?: string }): Set<string> {
  const each = RUNS.map((run) => group(name, run, matrix));
  const all = new Set(each);
  for (const g of all) {
    assert.ok(each.filter((other) => other === g).length <= 0.3 * RUNS.length, `${g} is given no more than 3 of 10 runs`);
  }
  return all;
}

const LINUX = ["clippy", "test-gasho", "test-canary"].map((command) => ({ command }));
const WINDOWS = ["gasho", "canary"].map((app) => ({ app }));
const distinct = (all: Set<string>[]) => new Set(all.flatMap((g) => [...g])).size;

test("At most 4 of each of Windows's checks run at once, and the others wait for them", () => {
  const all = WINDOWS.map((matrix) => groups("other", matrix));
  for (const g of all) assert.equal(g.size, WINDOWS_CAP / WINDOWS.length);
  assert.equal(distinct(all), WINDOWS_CAP);
  // The default, `single`, would cancel the job already waiting; `max` is not allowed with a cancel-in-progress.
  assert.match(concurrency("other"), /^queue: max$/m);
  assert.doesNotMatch(concurrency("other"), /cancel-in-progress/);
});

test("At most 4 of each of Linux's checks run at once, and the others wait for them", () => {
  const all = LINUX.map((matrix) => groups("linux", matrix));
  for (const g of all) assert.equal(g.size, LINUX_CAP / LINUX.length);
  assert.equal(distinct(all), LINUX_CAP);
  assert.match(concurrency("linux"), /^queue: max$/m);
  assert.doesNotMatch(concurrency("linux"), /cancel-in-progress/);
});

test("No heavy job waits for one of another kind, those of its own run included", () => {
  const all = [...LINUX.map((matrix) => groups("linux", matrix)), ...WINDOWS.map((matrix) => groups("other", matrix))];
  assert.equal(distinct(all), all.reduce((sum, g) => sum + g.size, 0));
});

test("A newer push to a pull request still cancels its older run, and main's runs are all kept", () => {
  const text = code("ci.yml");
  assert.ok(text.includes(`
concurrency:
  group: ci-\${{ github.event_name == 'pull_request' && github.ref || github.sha }}
  cancel-in-progress: \${{ github.event_name == 'pull_request' }}

jobs:
`));
});

test("The checks the ruleset requires keep their names, and only the heavy jobs have a cap", () => {
  assert.match(job("fmt"), /\n {4}name: fmt\n/);
  assert.match(job("linux"), /\n {4}name: \$\{\{ matrix\.command \}\} \(linux-x64\)\n/);
  assert.match(job("linux"), /\n {8}command: \[clippy, test\]\n/);
  assert.match(job("other"), /\n {4}name: windows-x64\n/);
  assert.equal(code("ci.yml").match(/\n {4}concurrency:/g)?.length, 2);
});

test("macOS's and Windows's jobs check both apps too", () => {
  assert.match(job("other"), /\n    name: windows-x64 \(\$\{\{ matrix\.app \}\}\)\n    runs-on: windows-latest\n/);
  for (const [name, text] of [["windows-x64", job("other")], ["darwin-arm64", job("darwin", read("darwin-check.yml"))]]) {
    for (const run of [
      "cargo clippy --workspace --all-targets --locked -- -D warnings",
      "cargo clippy --workspace --all-targets --locked --features canary -- -D warnings",
      "node scripts/wasm-probe.ts",
      "cargo test --workspace --locked\n",
      "cargo test --workspace --locked --features canary",
    ]) {
      assert.ok(text.includes(run), `${name} runs ${run.trim()}`);
    }
  }
});

// 4rtofl/Gasho.GPUI#766: the app is Gasho Canary's, so CI signs the build the release signs.
test("macOS's job signs Gasho Canary, checks its app as the release does, and starts it from its zip", () => {
  const darwin = job("darwin", read("darwin-check.yml"));
  const steps = darwin.split(/\n(?= {6}- )/);
  const step = (run: string) => steps.find((s) => s.includes(run)) ?? "";
  assert.ok(darwin.includes("node --test scripts/sign.test.ts"));
  assert.match(step("node scripts/native.ts"), /\n {10}GASHO_NATIVE_FEATURES: canary\b/);
  assert.match(step("node scripts/check-release.ts"), /\n {10}GASHO_NATIVE_FEATURES: canary\b/);
  const launch = step("node scripts/check-launch.ts");
  assert.ok(launch.includes("ditto -x -k dist/release/gasho-gpui-darwin-arm64.zip dist/launch"));
  assert.ok(launch.includes('node scripts/check-launch.ts "dist/launch/Gasho Canary.app/Contents/MacOS/gasho-gpui"'));
  assert.ok(darwin.includes('wasm-check "$GASHO_APP_PROBE"'));
  // Nothing of it is left to a condition: every run checks everything.
  assert.doesNotMatch(darwin, /\n {4,8}(?:- )?if:/);
});

test("No pull request makes a job on macOS, skipped ones included", () => {
  // GitHub counts a job skipped by `if` as a success, so no workflow of a pull request may have one at all.
  const files = fs.readdirSync(WORKFLOWS).filter((f) => f.endsWith(".yml"));
  const onPull = files.filter((f) => /\n  pull_request(?:_target)?:/.test(code(f)));
  assert.ok(onPull.includes("ci.yml"));
  for (const f of onPull) {
    assert.doesNotMatch(code(f), /macos-|darwin|uses: \.\/\.github\/workflows\//, `${f} runs on a pull request`);
  }
});

test("Every push to main is checked on macOS, and a branch when asked", () => {
  const macos = code("macos.yml");
  const on = macos.slice(macos.indexOf("\non:\n"), macos.indexOf("\npermissions:"));
  assert.equal(on.trim(), "on:\n  push:\n    branches: [main]\n  workflow_dispatch:");
  const check = job("check", macos);
  assert.match(check, /\n    uses: \.\/\.github\/workflows\/darwin-check\.yml\n/);
  assert.doesNotMatch(check, /\n    (?:if|needs):/, "the check waits for no other job");
  // The name of its check, which scripts/macos-ci.ts looks for: the calling job's, then the called one's.
  const name = (text: string) => /\n    name: (.+)\n/.exec(text)?.[1];
  assert.equal(`${name(check)} / ${name(job("darwin", code("darwin-check.yml")))}`, MAIN_CHECK);
});

test("Of the pushes to main, the newest one waits behind the check already taken, which is not stopped", () => {
  const macos = code("macos.yml");
  assert.match(macos, /\nconcurrency:\n  group: macos-\$\{\{ github\.ref \}\}\n  cancel-in-progress: false\n/);
  // Linux's and Windows's results stay for every commit: they are another run, whose group on main is the commit's.
  assert.match(ci, /\n  group: ci-\$\{\{ github\.event_name == 'pull_request' && github\.ref \|\| github\.sha \}\}\n/);
});

// Which jobs a release runs, by the result its plan read: release-workflow.test.ts.
test("A release of a commit without a macOS result makes the same check itself, and keeps its result", () => {
  const gate = code("macos-gate.yml");
  assert.deepEqual([...gate.slice(gate.indexOf("\njobs:\n")).matchAll(/\n  ([a-z-]+):(?=\n)/g)].map((m) => m[1]), ["check", "gate"]);
  const check = job("check", gate);
  assert.doesNotMatch(check, /\n    (?:if|needs):/, "it is called for such a commit alone");
  assert.match(check, /\n    uses: \.\/\.github\/workflows\/darwin-check\.yml\n/);
  assert.match(check, /\n      ref: \$\{\{ inputs\.sha \}\}\n/);
  const decides = job("gate", gate);
  assert.match(decides, /\n    needs: check\n    if: \$\{\{ !cancelled\(\) \}\}\n/, "a check that failed, or that no runner took, is looked at too");
  assert.match(decides, /\n          SHA: \$\{\{ inputs\.sha \}\}\n/);
  // What writes the status runs no code of the dependencies, and the check may not write it.
  assert.match(decides, /\n      statuses: write\n/);
  assert.equal(gate.match(/statuses: write/g)?.length, 1);
  assert.match(gate, /\n        value: \$\{\{ jobs\.gate\.outputs\.ready \}\}\n/);
});

test("The gate finds the release's own check by the name GitHub gives its job", () => {
  const name = (text: string) => /\n    name: (.+)\n/.exec(text)?.[1];
  for (const f of ["release.yml", "stable.yml"]) {
    // The calling jobs' names, then the called one's; macos has none, so its key.
    assert.equal(name(job("macos", code(f))), undefined);
    const own = `macos / ${name(job("check", code("macos-gate.yml")))} / ${name(job("darwin", code("darwin-check.yml")))}`;
    assert.equal(ownCheck([{ name: own, status: "completed", conclusion: "success" }]), "success", own);
  }
});

// 4rtofl/Gasho.Epic#1331: the check runs the code of the dependencies.
test("The macOS check is given no secret and may only read", () => {
  const darwin = code("darwin-check.yml");
  assert.doesNotMatch(darwin, /secrets/);
  assert.match(darwin, /\npermissions:\n  contents: read\n\n/);
  assert.equal(darwin.match(/permissions:/g)?.length, 1);
  for (const text of [job("check", code("macos.yml")), job("check", code("macos-gate.yml")), job("macos", code("release.yml")), job("macos", code("stable.yml"))]) {
    assert.doesNotMatch(text, /secrets/);
  }
  assert.match(job("check", code("macos-gate.yml")), /\n    permissions:\n      contents: read\n/);
});

test("fmt checks the translations, and writes nothing", () => {
  const fmt = job("fmt");
  assert.match(fmt, /name: fmt\n/);
  assert.match(fmt, /node scripts\/check-translations\.ts --locked\n/);
});
