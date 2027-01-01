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

// 4rtofl/Gasho.GPUI#915: the test profile inherits dev's, so that dev's variable is the tests' too.
const LESS_DEBUG = "\n      CARGO_PROFILE_DEV_DEBUG: line-tables-only\n";

test("Linux's and Windows's jobs build the tests with line tables alone for debug info", () => {
  for (const name of ["linux", "other"]) {
    const text = job(name);
    // The job's own env, which rust-cache's key and every cargo of the job read.
    const env = /\n {4}env:\n(?: {6}.*\n)+/.exec(text)?.[0] ?? "";
    assert.ok(env.includes(LESS_DEBUG), `${name} has it in its env`);
    assert.equal(text.match(/CARGO_PROFILE_/g)?.length, 1, `${name} sets no other profile`);
  }
});

// 4rtofl/Gasho.GPUI#915: Linux's Rust links with its own lld already.
test("Windows's job links with Rust's own lld, and no other job of CI has its linker set", () => {
  const env = /\n {4}env:\n(?: {6}.*\n)+/.exec(job("other"))?.[0] ?? "";
  assert.ok(env.includes("\n      CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER: rust-lld.exe\n"));
  assert.equal(code("ci.yml").match(/_LINKER\b/g)?.length, 1);
});

test("No other build has its debug info or its linker set: the release's, macOS's, the web's and a developer's own", () => {
  const files = fs.readdirSync(WORKFLOWS).filter((f) => f.endsWith(".yml") && f !== "ci.yml");
  assert.ok(files.includes("release-build.yml"));
  for (const f of files) assert.doesNotMatch(code(f), /CARGO_PROFILE_|CARGO_TARGET_\w+_LINKER|RUSTFLAGS/, f);
  assert.equal(code("ci.yml").match(/CARGO_PROFILE_/g)?.length, 2, "ci.yml sets it in the two jobs alone");
  const root = new URL("../", import.meta.url);
  assert.doesNotMatch(fs.readFileSync(new URL("Cargo.toml", root), "utf8"), /^\[profile\.(?:dev|test)\b/m);
  for (const f of [".cargo/config.toml", ".cargo/config"]) assert.ok(!fs.existsSync(new URL(f, root)), f);
});

// 4rtofl/Gasho.GPUI#1078: Cargo takes a profile of the packages from no variable of the environment
// (https://doc.rust-lang.org/cargo/reference/config.html: `[profile.<name>.package.<name>]`, "Environment: not
// supported"), so a step writes it to the runner's own Cargo home, which is no file of the repository.
const DEPS = "CARGO_CI_DEPS_OPT_LEVEL";
const DEPS_STEP = `printf '[profile.dev.package."*"]\\nopt-level = %s\\n' "$${DEPS}" >>"\${CARGO_HOME:-$HOME/.cargo}/config.toml"`;

test("Linux's test builds the dependencies optimized, and the workspace's own crates as before", () => {
  const text = job("linux");
  // In the job's own env, so that rust-cache's key has it: a cache of dependencies built otherwise is not read. Linux's
  // clippy shares nothing with its test, and builds as before: rust-cache leaves an empty variable out of its key.
  const env = /\n {4}env:\n(?: {6}.*\n)+/.exec(text)?.[0] ?? "";
  assert.ok(env.includes(`\n      ${DEPS}: \${{ matrix.command == 'test' && '1' || '' }}\n`), "the job has the level in its env");
  assert.ok(
    text.includes(`\n      - if: matrix.command == 'test'\n        name: the dependencies' optimization\n        shell: bash\n        run: ${DEPS_STEP}\n`),
    "the step that writes it is the test's alone",
  );
  // Written before the first cargo that builds: every cargo of the job after it (test, native) reads it.
  const at = [DEPS_STEP, "node scripts/wasm-probe.ts", "${{ matrix.run }}", "node scripts/native.ts"].map((step) => text.indexOf(`run: ${step}`));
  assert.ok(at.every((i) => i !== -1) && at[0] < Math.min(...at.slice(1)), `it is written before the job builds: ${at}`);
  assert.equal(text.match(/profile\.dev\.package/g)?.length, 1, "it names the dependencies alone");
  assert.doesNotMatch(text, /_OPT_LEVEL(?<!CARGO_CI_DEPS_OPT_LEVEL)|--config/, "nothing else is optimized");
});

test("No other build has its dependencies' optimization changed: Windows's, the release's, macOS's, the web's and a developer's own", () => {
  const files = fs.readdirSync(WORKFLOWS).filter((f) => f.endsWith(".yml") && f !== "ci.yml");
  assert.ok(files.includes("release-build.yml") && files.includes("darwin-check.yml"));
  for (const f of files) assert.doesNotMatch(code(f), /OPT_LEVEL|opt-level|profile\.\w+\.package|config\.toml/, f);
  assert.equal(code("ci.yml").match(new RegExp(`${DEPS}:`, "g"))?.length, 1, "ci.yml sets it in Linux's job alone");
  assert.doesNotMatch(job("other"), /OPT_LEVEL|opt-level|profile\.\w+\.package|config\.toml/);
  const root = new URL("../", import.meta.url);
  assert.doesNotMatch(fs.readFileSync(new URL("Cargo.toml", root), "utf8"), /^\[profile\.(?:dev|test)\b/m);
  for (const f of [".cargo/config.toml", ".cargo/config"]) assert.ok(!fs.existsSync(new URL(f, root)), f);
  // The script that builds the app (the release's, and CI's native) passes cargo no profile of its own.
  assert.doesNotMatch(fs.readFileSync(new URL("scripts/native.ts", root), "utf8"), /--config|opt-level|OPT_LEVEL/);
});

test("Linux's test lets go of the tests' programs before it builds the archive, which the disk has no room for beside them", () => {
  const linux = job("linux");
  const steps = ["- run: ${{ matrix.run }}", "cargo clean --locked -p gasho-gpui", "node scripts/native.ts", "node scripts/pack.ts"];
  const at = steps.map((step) => linux.indexOf(step));
  assert.ok(!at.includes(-1), `${at}`);
  assert.deepEqual(at, at.toSorted((a, b) => a - b));
});

// 4rtofl/Gasho.Epic#2000: a job starts as soon as a runner is free, and waits for no other run's.
test("No job has a concurrency of its own, the heavy ones included", () => {
  for (const name of ["linux", "other"]) {
    assert.doesNotMatch(job(name, code("ci.yml")), /\n {4}concurrency:/, name);
  }
  assert.doesNotMatch(code("ci.yml"), /\n {4}concurrency:/);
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

test("The checks the ruleset requires keep their names", () => {
  assert.match(job("fmt"), /\n {4}name: fmt\n/);
  assert.match(job("linux"), /\n {4}name: \$\{\{ matrix\.command \}\} \(linux-x64\)\n/);
  assert.match(job("linux"), /\n {8}command: \[clippy, test\]\n/);
  assert.match(job("other"), /\n {4}name: windows-x64\n/);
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
