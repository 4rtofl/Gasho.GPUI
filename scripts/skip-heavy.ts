// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Whether a pull request changes no file of the product, so that its CI can leave out the builds and the tests of the app
// (4rtofl/Gasho.GPUI#1252): every file it changes is in the list below. The job `judge` of ci.yml, wasm.yml and
// android.yml runs it, and the jobs after that one look at its output.
//
// It runs at the merge commit that actions/checkout leaves for a pull request, with its parents there (fetch-depth: 2),
// and compares it with the first of them, main's side: that is what the merge changes. It writes `skip=true` to
// GITHUB_OUTPUT only when it is sure. Anything else, a failure too, leaves the output empty, and everything runs.
//
// The workflows run main's copy of this file (`git show HEAD^1:scripts/skip-heavy.ts`), so that a pull request that
// rewrites it is judged by the one before. So it stays in one file, and imports nothing but Node's own modules.
//
// Environment: HEAD_SHA (the pull request's head, the merge commit's second parent), GITHUB_OUTPUT, GITHUB_STEP_SUMMARY.
import { execFileSync } from "node:child_process";
import { appendFileSync } from "node:fs";

// The list. A file may be in it only when nothing left out reads it: not the build of the app (the sources, build.rs,
// Cargo, scripts/native.ts, scripts/web.ts), not its tests, not the scripts that check what was built. Look for its name in
// include_str!, in what reads files, and in the workflows first, and leave out what is in doubt. What is checked by a job
// that always runs (reuse lint, install-worker, scripts, ael) may be in it. Never scripts/, nor a workflow that checks
// pull requests.

/** Everything in them. */
const FOLDERS = [
  "docs/",
  "infra/", // the job install-worker tests it
  "LICENSES/", // reuse lint reads them. The app carries those of assets/licenses/
  ".ael/", // the job ael reads it
  ".agents/", // the job scripts compares its skills with .claude/'s
  ".claude/",
  ".github/ISSUE_TEMPLATE/",
];
const FILES = new Set([
  "REUSE.toml", // reuse lint reads it
  ".github/chusai.json",
  // The workflows that check no pull request. The job scripts reads them.
  ".github/workflows/chusai.yml",
  ".github/workflows/darwin-check.yml",
  ".github/workflows/macos-gate.yml",
  ".github/workflows/macos.yml",
  ".github/workflows/release-build.yml",
  ".github/workflows/release.yml",
  ".github/workflows/stable.yml",
  ".github/workflows/sub-pr-auto-merge.yml",
]);
/** README.md, CONTRIBUTING.md and the like, at the top alone. */
const TOP_MARKDOWN = /^[^/]+\.md$/;

export function isListed(file: string): boolean {
  return FILES.has(file) || TOP_MARKDOWN.test(file) || FOLDERS.some((folder) => file.startsWith(folder));
}

export interface Judgement {
  skip: boolean;
  /** Why, in a line for the log. */
  reason: string;
  /** What changed, when skip. */
  files: string[];
}

const full = (reason: string): Judgement => ({ skip: false, reason, files: [] });

/** What `git diff-tree` says of one file: its mode before and after (000000 when it is not there), and the status. */
const ENTRY = /^:(\d{6}) (\d{6}) [0-9a-f]{40,64} [0-9a-f]{40,64} [A-Z]$/;
/** No link, and no submodule. */
const PLAIN = ["000000", "100644", "100755"];

/** `raw`: what `git diff-tree -r -z --raw --no-renames` says of the two commits. A renamed file is there by both names. */
export function judge(raw: string): Judgement {
  if (raw === "") return full("変えたファイルが無い");
  if (!raw.endsWith("\0")) return full("変えたファイルの一覧が途中で切れている");
  const fields = raw.slice(0, -1).split("\0");
  if (fields.length % 2) return full("変えたファイルの一覧を読めない");
  const files: string[] = [];
  for (let i = 0; i < fields.length; i += 2) {
    const [, from, to] = ENTRY.exec(fields[i]) ?? [];
    const file = fields[i + 1];
    if (!from || !file) return full("変えたファイルの一覧を読めない");
    if (!isListed(file)) return full(`省いてよい一覧に無いファイルを変えている：${JSON.stringify(file)}`);
    if (![from, to].every((mode) => PLAIN.includes(mode))) return full(`ふつうのファイルでないものを変えている：${JSON.stringify(file)}`);
    files.push(file);
  }
  return { skip: true, reason: "変えたのは、製品のビルドにも試験にも使わないファイルだけ", files };
}

function main() {
  const git = (...args: string[]) => execFileSync("git", args, { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  const [, ...parents] = git("rev-list", "--parents", "-n", "1", "HEAD").trim().split(" ");
  const merge = parents.length === 2 && parents[1] === process.env.HEAD_SHA;
  const { skip, reason, files } = merge
    ? judge(git("diff-tree", "-r", "-z", "--raw", "--no-renames", "--no-abbrev", parents[0], "HEAD"))
    : full("main と PR の head のマージのコミットではない");
  const text = skip ? `重いビルドと試験を省く：${reason}（CONTRIBUTING.md「重い確かめを省く PR」）` : `すべて流す：${reason}`;
  console.log(text);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${text}\n${files.map((f) => `\n- \`${f}\``).join("")}\n`);
  // The last thing it does: a failure before it leaves the output empty.
  if (skip && process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, "skip=true\n");
}

if (import.meta.main) main();
