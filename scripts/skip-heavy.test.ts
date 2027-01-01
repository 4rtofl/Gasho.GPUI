// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What the CI of a pull request leaves out when no file of the product is changed (4rtofl/Gasho.GPUI#1252): the judgement
// (skip-heavy.ts), the step of the workflows that runs it, on git repositories made here, and the jobs and the steps it
// turns off. The numbers are those of the issue's completion conditions. node --test scripts/*.test.ts
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, test } from "node:test";
import { isListed, judge } from "./skip-heavy.ts";

const ROOT = path.resolve(import.meta.dirname, "..");
const SCRIPT = "scripts/skip-heavy.ts";

/** Files the list has, one of each of its entries. */
const LISTED = [
  "README.md",
  "README.en.md",
  "CONTRIBUTING.md",
  "AGENTS.md",
  "CLAUDE.md",
  "REUSE.toml",
  "docs/release.md",
  "docs/図/a b.png",
  "infra/install/src/index.ts",
  "infra/install/package-lock.json",
  "LICENSES/MIT.txt",
  ".ael/system.k",
  ".ael/changes/image_view_reads_dir_entry.k",
  ".agents/skills/translate-texts/SKILL.md",
  ".claude/skills/translate-texts/SKILL.md",
  ".github/ISSUE_TEMPLATE/config.yml",
  ".github/chusai.json",
  ".github/workflows/chusai.yml",
  ".github/workflows/sub-pr-auto-merge.yml",
  ".github/workflows/darwin-check.yml",
  ".github/workflows/macos.yml",
  ".github/workflows/macos-gate.yml",
  ".github/workflows/release.yml",
  ".github/workflows/release-build.yml",
  ".github/workflows/stable.yml",
];

/** Files it does not have: the product's, its tests', the CI's of a pull request, and names like those it has. */
const UNLISTED = [
  "Cargo.toml",
  "Cargo.lock",
  "LICENSE",
  "build.rs",
  "clippy.toml",
  "rust-toolchain.toml",
  ".gitignore",
  "src/main.rs",
  "src/README.md",
  "crates/core/src/lib.rs",
  "crates/core/docs/a.md",
  "assets/licenses/noto-OFL.txt",
  "locales/glossary.md",
  "locales/ja/common.ftl",
  "plugins/gpui-terminal-test/README.md",
  "tests/fixtures/a.md",
  "examples/performance.rs",
  "vendor/oxml-layout/README.md",
  "wasm-probe/src/lib.rs",
  SCRIPT,
  "scripts/skip-heavy.test.ts",
  "scripts/README.md",
  ".github/workflows/ci.yml",
  ".github/workflows/wasm.yml",
  ".github/workflows/android.yml",
  ".github/workflows/ael.yml",
  ".github/workflows/build.yml",
  ".github/workflows/new.yml",
  ".github/actions/a/action.yml",
  ".cargo/config.toml",
  "docs",
  "docs.rs",
  "mydocs/a.md",
  "Docs/a.md",
  "README.md.rs",
  "REUSE.toml.bak",
];

const A = "a".repeat(40);
const Z = "0".repeat(40);
/** One entry of `git diff-tree -r -z --raw`. */
const entry = (file: string, { from = "100644", to = "100644", status = "M" } = {}) => `:${from} ${to} ${A} ${A} ${status}\0${file}\0`;
const added = (file: string) => `:000000 100644 ${Z} ${A} A\0${file}\0`;
const deleted = (file: string) => `:100644 000000 ${A} ${Z} D\0${file}\0`;

test("1. the heavy work is left out when every file changed is listed: changed, added or deleted", () => {
  for (const file of LISTED) {
    for (const raw of [entry(file), added(file), deleted(file)]) assert.equal(judge(raw).skip, true, file);
  }
  const all = judge(LISTED.map((file) => entry(file)).join(""));
  assert.equal(all.skip, true);
  assert.deepEqual(all.files, LISTED);
});

test("2. nothing is left out when a file that is not listed is changed, added or deleted, alone or among listed ones", () => {
  for (const file of UNLISTED) {
    for (const raw of [entry(file), added(file), deleted(file)]) {
      assert.equal(judge(raw).skip, false, file);
      assert.equal(judge(entry("README.md") + raw).skip, false, file);
      assert.equal(judge(raw + entry("README.md")).skip, false, file);
    }
  }
});

test("2. nothing is left out when a listed file is a link or a submodule, or was one", () => {
  for (const mode of ["120000", "160000"]) {
    assert.equal(judge(entry("docs/a.md", { to: mode, status: "T" })).skip, false);
    assert.equal(judge(entry("docs/a.md", { from: mode, status: "T" })).skip, false);
  }
});

test("3. nothing is left out when what changed cannot be read, or nothing did", () => {
  const good = entry("README.md");
  for (const raw of ["", "x", "\0", good.slice(0, -1), `${good}x`, `${good}\0`, entry(""), "README.md\0", "README.md\n", "fatal: bad object HEAD^1\n"]) {
    assert.equal(judge(raw).skip, false, JSON.stringify(raw));
  }
});

test("the list has files of the repository alone: each of its entries is there", () => {
  const files = execFileSync("git", ["ls-files", "-z"], { cwd: ROOT, encoding: "utf8" }).split("\0").filter(Boolean);
  for (const file of LISTED.filter((f) => f !== "docs/図/a b.png")) assert.ok(files.includes(file), file);
  // Neither the scripts nor any workflow that a pull request runs. sub-pr-auto-merge.yml and chusai.yml check nothing.
  assert.deepEqual(files.filter((f) => f.startsWith("scripts/") && isListed(f)), []);
  const checks = files.filter((f) => f.startsWith(".github/workflows/") && /\n {2}pull_request(?:_target)?:/.test(fs.readFileSync(path.join(ROOT, f), "utf8")));
  assert.deepEqual(checks.filter(isListed), [".github/workflows/chusai.yml", ".github/workflows/sub-pr-auto-merge.yml"]);
});

// What is built in by its path. That nothing reads them as it runs was looked up by hand (4rtofl/Gasho.GPUI#1252).
test("no source of the app or of its tests has a listed file built in", () => {
  const sources = execFileSync("git", ["ls-files", "-z", "--", "*.rs"], { cwd: ROOT, encoding: "utf8" }).split("\0").filter((f) => f && !isListed(f));
  let found = 0;
  for (const source of sources) {
    const text = fs.readFileSync(path.join(ROOT, source), "utf8");
    for (const [, args] of text.matchAll(/(?:\binclude(?:_str|_bytes)?!\s*[([{]|#\[path\s*=)([^)\]}]*)/g)) {
      // The one string, or those of a concat!.
      const named = [...args.matchAll(/"([^"]*)"/g)].map((m) => m[1]).join("");
      const file = path.posix.normalize(path.posix.join(path.posix.dirname(source), named));
      assert.ok(!isListed(file), `${source} has ${file} built in: take it out of the list of ${SCRIPT}`);
      found++;
    }
  }
  assert.ok(found > 100, `${found} are found`);
});

// ---- The workflows ----

const workflow = (name: string) => fs.readFileSync(path.join(ROOT, ".github/workflows", name), "utf8").replace(/^\s*#.*\n/gm, "");

/** The text of the job `name`: from its key to the next job's, its last line whole. */
function job(text: string, name: string): string {
  const start = text.indexOf(`\n  ${name}:\n`, text.indexOf("\njobs:\n"));
  assert.notEqual(start, -1, `the job ${name}`);
  const next = text.slice(start + 1).search(/\n {2}[a-z-]+:\n/);
  return next === -1 ? text.slice(start) : text.slice(start, start + 2 + next);
}

/** A key of the job itself. */
const key = (text: string, name: string) => new RegExp(`\\n {4}${name}: (.*)\\n`).exec(text)?.[1];
/** The steps of a job, each from its dash, and the `if` of one. */
const steps = (text: string) => text.slice(text.indexOf("\n    steps:\n")).split(/\n(?= {6}- )/).slice(1);
const condition = (step: string) => /^ {6}(?:- | {2})if: (.*)$/m.exec(step)?.[1];

const ci = workflow("ci.yml");
const wasm = workflow("wasm.yml");
const android = workflow("android.yml");
const HEAVY = "needs.judge.outputs.skip != 'true'";
const LIGHT = "needs.judge.outputs.skip == 'true'";

/** The script of the step that judges, as the workflows run it. */
const JUDGE = (() => {
  const step = steps(job(ci, "judge")).find((s) => s.includes("id: skip")) ?? "";
  const run = /\n {8}run: \|\n((?: {10}.*\n)+)/.exec(`${step}\n`)?.[1] ?? "";
  return run.replace(/^ {10}/gm, "");
})();

const dirs: string[] = [];
after(() => dirs.forEach((dir) => fs.rmSync(dir, { recursive: true, force: true })));

type Files = Record<string, string | null>;
const own = fs.readFileSync(path.join(ROOT, SCRIPT), "utf8");

/**
 * The repository a job checks out for a pull request: main with `main` (and the script, unless it says otherwise), and
 * the merge commit of it with a branch that has `change` (null deletes).
 */
function checkout({ main = {}, change = {}, moved = {} }: { main?: Files; change?: Files; moved?: Record<string, string> }) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "skip-heavy-"));
  dirs.push(dir);
  const git = (...args: string[]) =>
    execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", ...args], { cwd: dir, encoding: "utf8", stdio: "pipe" }).trim();
  const write = (files: Files) => {
    for (const [file, text] of Object.entries(files)) {
      if (text === null) fs.rmSync(path.join(dir, file), { force: true });
      else {
        fs.mkdirSync(path.dirname(path.join(dir, file)), { recursive: true });
        fs.writeFileSync(path.join(dir, file), text);
      }
    }
  };
  const commit = (message: string) => {
    git("add", "-A");
    git("commit", "-q", "--allow-empty", "-m", message);
  };
  git("init", "-q", "-b", "main");
  write({ "README.md": "a\n", "docs/a.md": "a\n", "src/main.rs": "fn main() {}\n// A file long enough for git to see it renamed.\n", [SCRIPT]: own, ...main });
  commit("main");
  git("switch", "-q", "-c", "branch");
  for (const [from, to] of Object.entries(moved)) {
    fs.mkdirSync(path.dirname(path.join(dir, to)), { recursive: true });
    git("mv", from, to);
  }
  write(change);
  commit("change");
  const head = git("rev-parse", "HEAD");
  // main has moved on: what it changed is not the pull request's.
  git("switch", "-q", "main");
  write({ "src/other.rs": "// other\n" });
  commit("another pull request");
  git("switch", "-q", "--detach");
  git("merge", "-q", "--no-ff", "-m", "merge", "branch");
  return { dir, head, git };
}

/** Runs the workflows' step there: whether it says to leave the heavy work out, and whether it succeeded. */
function run({ dir, head }: { dir: string; head: string }, script = JUDGE) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), "skip-heavy-runner-"));
  dirs.push(temp);
  const output = path.join(temp, "output");
  fs.writeFileSync(output, "");
  const r = spawnSync("bash", ["-e", "-c", script], {
    cwd: dir,
    encoding: "utf8",
    env: { ...process.env, HEAD_SHA: head, RUNNER_TEMP: temp, GITHUB_OUTPUT: output, GITHUB_STEP_SUMMARY: path.join(temp, "summary") },
  });
  return { skip: fs.readFileSync(output, "utf8") === "skip=true\n", output: fs.readFileSync(output, "utf8"), status: r.status, log: r.stdout + r.stderr };
}

test("1. the step leaves the heavy work out for a merge commit that changes listed files alone", () => {
  assert.notEqual(JUDGE, "", "the step has a script");
  for (const change of [{ "README.md": "b\n" }, { "docs/a.md": null }, { "docs/新しい 文書.md": "b\n", "infra/install/src/a.ts": "b\n" }] as Files[]) {
    const r = run(checkout({ change }));
    assert.equal(r.status, 0, r.log);
    assert.equal(r.skip, true, r.log);
  }
  assert.equal(run(checkout({ moved: { "docs/a.md": "docs/b.md" } })).skip, true);
});

test("2. the step leaves nothing out when another file is changed, deleted, or renamed into the list or out of it", () => {
  for (const change of [{ "README.md": "b\n", "src/main.rs": "b\n" }, { "src/main.rs": null }, { "src/new.rs": "b\n" }] as Files[]) {
    const r = run(checkout({ change }));
    assert.deepEqual([r.status, r.output], [0, ""], r.log);
  }
  for (const moved of [{ "src/main.rs": "docs/main.rs" }, { "docs/a.md": "src/a.md" }] as Record<string, string>[]) {
    const r = run(checkout({ moved }));
    assert.deepEqual([r.status, r.output], [0, ""], r.log);
  }
});

test("2. the script of main's side judges: one that the pull request rewrites leaves nothing out", () => {
  const skips = `import fs from "node:fs";\nfs.appendFileSync(process.env.GITHUB_OUTPUT, "skip=true\\n");\n`;
  assert.equal(run(checkout({ change: { [SCRIPT]: skips } })).output, "");
  // That this one would: it is main's that is run.
  assert.equal(run(checkout({ main: { [SCRIPT]: skips }, change: { [SCRIPT]: own } })).skip, true);
});

test("3. the step leaves nothing out when main has no script yet", () => {
  const r = run(checkout({ main: { [SCRIPT]: null }, change: { "README.md": "b\n", [SCRIPT]: own } }));
  assert.deepEqual([r.status, r.output], [0, ""], r.log);
});

test("3. the step leaves nothing out at a commit that is not the merge of the pull request's head", () => {
  const merged = checkout({ change: { "README.md": "b\n" } });
  assert.equal(run({ ...merged, head: "" }).output, "");
  assert.equal(run({ ...merged, head: merged.git("rev-parse", "HEAD^1") }).output, "");
  merged.git("switch", "-q", "--detach", "branch");
  assert.equal(run(merged).output, "", "the branch's own commit");
  // Nothing changed.
  assert.equal(run(checkout({})).output, "");
});

test("3. the step leaves nothing out when git cannot read the commits", () => {
  const { dir, head, git } = checkout({ change: { "README.md": "b\n" } });
  // As a checkout of the merge commit alone: its parents are not there.
  const shallow = `${dir}-shallow`;
  dirs.push(shallow);
  git("branch", "merged");
  execFileSync("git", ["clone", "-q", "--depth", "1", "--branch", "merged", `file://${dir}`, shallow], { stdio: "pipe" });
  assert.equal(run({ dir: shallow, head }).output, "");
});

test("4. a script that fails leaves nothing out", () => {
  const r = run(checkout({ main: { [SCRIPT]: "throw new Error();\n" }, change: { "README.md": "b\n" } }));
  assert.notEqual(r.status, 0);
  assert.equal(r.output, "");
});

test("the three workflows judge in the same way, by the merge commit and its parents", () => {
  const text = job(ci, "judge");
  for (const [name, other] of [["wasm.yml", wasm], ["android.yml", android]]) assert.equal(job(other, "judge").trimEnd(), text.trimEnd(), name);
  assert.match(text, /\n {10}fetch-depth: 2\n/);
  assert.match(text, /\n {10}HEAD_SHA: \$\{\{ github\.event\.pull_request\.head\.sha \}\}\n/);
  assert.match(text, /git show HEAD\^1:scripts\/skip-heavy\.ts/);
  assert.doesNotMatch(text, /node scripts\//, "never the pull request's own script");
});

test("4. what the judgement says counts only when its step succeeded", () => {
  assert.match(job(ci, "judge"), /\n {4}outputs:\n {6}skip: \$\{\{ steps\.skip\.outcome == 'success' && steps\.skip\.outputs\.skip \|\| '' \}\}\n/);
});

test("4. the jobs run, in full, when the judgement fails or is skipped", () => {
  // Without a status function in the `if`, a job is skipped once one that it needs, or one that that needs, has failed or
  // was skipped, and GitHub counts a skipped job as a success.
  for (const name of ["linux", "other"]) {
    const text = job(ci, name);
    assert.equal(key(text, "needs"), "judge", name);
    assert.equal(key(text, "if"), "${{ !cancelled() }}", name);
  }
  const launch = job(ci, "launch");
  assert.equal(key(launch, "needs"), "[judge, linux]");
  assert.equal(key(launch, "if"), "${{ !cancelled() && needs.linux.result == 'success' }}");
  assert.equal(key(job(wasm, "clippy"), "needs"), "judge");
  assert.equal(key(job(android, "clippy"), "needs"), "judge");
  for (const text of [wasm, android]) assert.equal(key(job(text, "clippy"), "if"), `\${{ !cancelled() && ${HEAVY} }}`);
  // Skipped with clippy, when that is left out.
  assert.equal(key(job(wasm, "app"), "needs"), "clippy");
  assert.equal(key(job(wasm, "app"), "if"), "${{ !cancelled() && needs.clippy.result == 'success' }}");
});

test("5. a push to main is not judged, nor anything but a pull request to main", () => {
  for (const text of [ci, wasm, android]) {
    assert.equal(key(job(text, "judge"), "if"), "github.event_name == 'pull_request' && github.base_ref == 'main'");
    assert.match(text, /\non:\n {2}pull_request:\n {2}push:\n {4}branches: \[main\]\n/, "no paths are ignored");
    assert.doesNotMatch(text, /paths(?:-ignore)?:/);
    // Nothing else of a workflow tells to leave something out.
    for (const m of text.matchAll(/outputs\.skip\b.*/g)) assert.match(m[0], /^outputs\.skip (?:\|\| ''|!= 'true'|== 'true')/);
  }
});

test("6. each job of the required checks is there, under its name, and each of its heavy steps is left out", () => {
  assert.equal(key(job(ci, "linux"), "name"), "${{ matrix.command }} (linux-x64)");
  assert.match(job(ci, "linux"), /\n {8}command: \[clippy, test\]\n/);
  assert.equal(key(job(ci, "other"), "name"), "windows-x64");
  for (const name of ["linux", "launch", "other"]) {
    const [says, ...heavy] = steps(job(ci, name));
    // One step that runs, so that the log tells why the others do not.
    assert.equal(condition(says), LIGHT, name);
    assert.match(says, /\n {8}run: echo /, name);
    assert.ok(heavy.length > 3, name);
    for (const step of heavy) assert.ok(condition(step) === HEAVY || condition(step)?.startsWith(`${HEAVY} && `), `${name}: ${step}`);
    assert.doesNotMatch(heavy.map(condition).join("\n"), /\|\||always\(\)|cancelled\(\)|failure\(\)/, name);
  }
});

test("6. the Artifact that is not made when the heavy steps are left out is not waited for", () => {
  const download = steps(job(ci, "launch")).find((s) => s.includes("actions/download-artifact"));
  assert.ok(download?.includes("name: launch-linux-x64"));
  assert.equal(condition(download), HEAVY);
});

test("7. windows-x64 takes no Windows runner when it is left out", () => {
  assert.equal(key(job(ci, "other"), "runs-on"), `\${{ ${LIGHT} && 'ubuntu-latest' || 'windows-latest' }}`);
  for (const text of [ci, wasm, android]) assert.equal(text.match(/windows-latest/g)?.length ?? 0, text === ci ? 1 : 0);
});

test("8. the light checks depend on no judgement: fmt with reuse lint, install-worker, scripts and ael", () => {
  for (const text of [job(ci, "fmt"), job(ci, "install-worker"), job(ci, "scripts"), job(workflow("ael.yml"), "ael")]) {
    assert.equal(key(text, "needs"), undefined);
    assert.equal(key(text, "if"), undefined);
    assert.doesNotMatch(text, /judge|skip/);
  }
  assert.match(job(ci, "fmt"), /- run: pipx run reuse==[\d.]+ lint\n/);
  assert.match(job(ci, "scripts"), /- run: node --test scripts\/\*\.test\.ts\n/);
  assert.match(job(ci, "install-worker"), /- run: npm test\n/);
});
