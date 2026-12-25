// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Plans the releases of Gasho, the Stable app (4rtofl/Gasho.GPUI#776, docs/canary.md), for .github/workflows/stable.yml,
// which a person starts:
//
//   cut   takes a published version of Gasho Canary (CANARY=x.y.z): the branch `stable` is moved to the commit of its tag,
//         and Gasho is built from that commit and released
//   fix   releases what was merged into `stable` since the last Stable, if anything was
//
// The version is the Canary's with z made (z+1)×100, so that it is never one of Gasho Canary's: 1.122.3 is cut as
// 1.122.400, and fixed as 1.122.401 to 1.122.499. The tag is gpui-stable-v<version>, on the commit it was built from.
//
// Refused, with nothing changed: a Canary with no published release, whose commit is not in the history of the commit
// 4rtofl/Gasho.Epic's main points to (its gitlink, as in release.ts), with z of 100 or more, older than the Stable of
// today, or from before this file: the jobs after the plan run the scripts of the commit they build. The plan gives them
// the SHA it checked, not the name of a tag.
//
// `stable` is moved once the macOS check of the commit passed (macos-gate.yml) and before anything is built, by a push of
// its own that replaces what it was even when it cannot be fast-forwarded (a Stable with fixes on it stays in its tag),
// unless someone moved it after the plan. When a later job fails, the version has no tag yet, and cutting the same Canary
// again makes it; until then a fix is refused, or has nothing to release when that Canary is on the last Stable's own
// commit. A tag pushed without a published release is published by the next run for that version, or by the next fix, when
// the macOS check of its commit passed too.
//
//   WHAT=cut CANARY=1.122.3 node scripts/stable.ts plan     what to release (also fine to run by hand)
//   WHAT=fix node scripts/stable.ts plan
//   node scripts/stable.ts move                             moves `stable` as the plan in $PLAN says, and pushes it
//
// A cut leaves behind the fixes of the last Stable that its Canary does not have, and only says so: a fix on `stable` is
// another commit than the one in main, and nothing sure tells that they are the same, so every fix is listed for the
// person to look for.
//
// The jobs after them are those of Gasho Canary's release (.github/workflows/release-build.yml), with release.ts.
import { execFileSync, spawnSync } from "node:child_process";
import { ROOT } from "./native.ts";
import { compareVersions, EPIC_REPO, git, gitlinkOrFail, haveCommit, isAncestor, latestTag, output, parseVersion, type Plan, planFromEnv, planOutputs, publishedVersions, STABLE_TAG_PREFIX, TAG_PREFIX } from "./release.ts";

export const BRANCH = "stable";
/** `stable` as the checkout of the workflow has it (fetch-depth: 0). */
const BRANCH_REF = `refs/remotes/origin/${BRANCH}`;
/** Each version of Gasho Canary has this many of Stable: the one cut from it, and its fixes. */
const STEP = 100;
/** How many changes a release says: the plan goes through an environment variable, which holds 128 KiB. */
const MOST_CHANGES = 100;

export interface StablePlan extends Plan {
  /** Where `stable` is to be moved, and from where ("" when there is none yet). */
  move?: { from: string; to: string };
}

export interface StableOptions {
  root?: string;
  gitlinkUrl?: string;
  /** The versions of Gasho Canary, and of Stable, with a published release. */
  published?: string[];
  publishedStable?: string[];
}

function fail(message: string): never {
  throw new Error(message);
}

/** The version of the Stable cut from Gasho Canary's `canary`. */
export function stableVersion(canary: string): string {
  const [x, y, z] = parseVersion(canary);
  if (z >= STEP) fail(`Gasho Canary ${canary} は切り出せません：z が ${STEP} 以上です`);
  return `${x}.${y}.${(z + 1) * STEP}`;
}

/** The version of Gasho Canary that Stable's `stable` was cut from. */
export function canaryOf(stable: string): string {
  const [x, y, z] = parseVersion(stable);
  if (z < STEP) fail(`${stable} is not a version of Gasho (Stable)`);
  return `${x}.${y}.${Math.floor(z / STEP) - 1}`;
}

/** The version of the next fix of Stable's `stable`. */
export function nextFix(stable: string): string {
  const [x, y, z] = parseVersion(stable);
  if (z % STEP === STEP - 1) fail(`Gasho ${stable} の直しは出せません：1 つの切り出しから出せる直しは ${STEP - 1} 回までです。新しい Canary を切り出してください`);
  return `${x}.${y}.${z + 1}`;
}

export type Request = { what: "cut"; canary: string } | { what: "fix" };

/** What the person who started the workflow asked for. */
export function requestOf(env: NodeJS.ProcessEnv = process.env): Request {
  const canary = env.CANARY?.trim() ?? "";
  if (env.WHAT === "fix") {
    if (canary !== "") fail("直しを出すとき（fix）は、版は選べません。版の欄を空にしてください");
    return { what: "fix" };
  }
  if (env.WHAT !== "cut") fail("WHAT は cut か fix です");
  if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(canary)) fail(`切り出す Canary の版を x.y.z の形で書いてください：${JSON.stringify(canary)}`);
  return { what: "cut", canary };
}

/** The commit of a ref, or undefined when it is not there. */
function commitOf(root: string, ref: string): string | undefined {
  const r = spawnSync("git", ["rev-parse", "--verify", "--quiet", `${ref}^{commit}`], { cwd: root, encoding: "utf8" });
  return r.status === 0 ? r.stdout.trim() : undefined;
}

function tagsOf(root: string, prefix: string, ...args: string[]): string[] {
  return git(root, "tag", "--list", `${prefix}*`, ...args).split("\n").filter(Boolean);
}

/** The commit of Gasho Canary's `canary`: published, and in the history of the gitlink; stops otherwise. */
async function canaryCommit(root: string, canary: string, options: StableOptions): Promise<string> {
  const tag = TAG_PREFIX + canary;
  if (!(options.published ?? publishedVersions(root)).includes(canary)) fail(`${tag} は公開されていません`);
  const commit = commitOf(root, `refs/tags/${tag}`) ?? fail(`${tag} のタグがありません`);
  const gitlink = await gitlinkOrFail(options.gitlinkUrl);
  haveCommit(root, gitlink);
  if (!isAncestor(root, commit, gitlink)) fail(`${tag} のコミットが、${EPIC_REPO} の main の gitlink ${gitlink.slice(0, 7)} の履歴にありません`);
  return commit;
}

/** The subjects of the commits of `range`, the newest first: each has its pull request. */
function subjectsOf(root: string, range: string): string[] {
  return git(root, "log", "--first-parent", "--format=%s", range).split("\n").filter(Boolean);
}

/** The changes of `range`, as a release says them. */
function changes(root: string, range: string): string {
  const subjects = subjectsOf(root, range);
  const lines = subjects.slice(0, MOST_CHANGES).map((s) => `- ${s}`);
  if (subjects.length > MOST_CHANGES) lines.push(`- ほか ${subjects.length - MOST_CHANGES} 件`);
  return `\n## 入った変更\n\n${lines.length ? lines.join("\n") : "なし"}\n`;
}

/** Shows a warning of several lines on the run. */
function warn(text: string): void {
  console.log(`::warning::${text.replaceAll("%", "%25").replaceAll("\r", "%0D").replaceAll("\n", "%0A")}`);
}

/** The plan that publishes the last Stable's tag, pushed by a run that failed before its release was published. */
function pending(tag: string, commit: string): StablePlan {
  console.log(`::notice::${tag} はタグだけがあり、まだ公開されていません。この run では、それを公開します`);
  return { base: commit, ref: commit, pending: tag };
}

export async function planCut(canary: string, options: StableOptions = {}): Promise<StablePlan> {
  const root = options.root ?? ROOT;
  const version = stableVersion(canary);
  const tag = STABLE_TAG_PREFIX + version;
  const commit = await canaryCommit(root, canary, options);
  if (spawnSync("git", ["cat-file", "-e", `${commit}:scripts/stable.ts`], { cwd: root, stdio: "ignore" }).status !== 0) {
    fail(`Gasho Canary ${canary} は切り出せません：Stable を出せるようになる前の版です（scripts/stable.ts がありません）`);
  }
  const branch = commitOf(root, BRANCH_REF);
  const move = { from: branch ?? "", to: commit };

  const last = latestTag(tagsOf(root, STABLE_TAG_PREFIX), STABLE_TAG_PREFIX);
  const from = last?.slice(STABLE_TAG_PREFIX.length) ?? "";
  const order = last === undefined ? 1 : compareVersions(version, from);
  if (order < 0) fail(`Gasho ${version} は、今の Stable ${from} より古い版です`);
  if (order === 0) {
    if ((options.publishedStable ?? publishedVersions(root, STABLE_TAG_PREFIX)).includes(version)) fail(`Gasho ${version} は、もう出しています`);
    if (commitOf(root, `refs/tags/${tag}`) !== commit) fail(`${tag} が ${TAG_PREFIX}${canary} と別のコミットにあります`);
    // `stable` may have gone on from it with a fix.
    return { ...pending(tag, commit), ...(branch && isAncestor(root, commit, branch) ? {} : { move }) };
  }

  if (branch && tagsOf(root, STABLE_TAG_PREFIX, "--contains", branch).length === 0 && !isAncestor(root, branch, commit)) {
    console.log(`::warning::${BRANCH} の ${branch.slice(0, 7)} には、まだ出していない直しがあります。${BRANCH} を ${TAG_PREFIX}${canary} に付け替えるので、その直しは Stable に残りません（main に入っているかを確かめてください）`);
  }
  // At most STEP - 1 of them were released, and what to do comes first, should GitHub cut the warning short.
  const fixes = last ? subjectsOf(root, `${TAG_PREFIX}${canaryOf(from)}..refs/tags/${last}`) : [];
  if (fixes.length > 0) {
    warn(`今の Stable ${from} で出した次の直しは、${TAG_PREFIX}${canary} に入っていないかもしれません。入っていない直しは、${version} から消えます。1 つずつ、入っているかを確かめてください（docs/release.md「切り出す」）\n${fixes.map((s) => `- ${s}`).join("\n")}`);
  }
  const why = `Gasho Canary ${canary} から切り出し`;
  const notes = last ? `Gasho ${from} → ${version}（${why}）\n${changes(root, `${TAG_PREFIX}${canaryOf(from)}..${commit}`)}` : `Gasho ${version}（${why}）\n`;
  console.log(`Gasho ${from || "(none)"} → ${version} from ${TAG_PREFIX}${canary} (${commit.slice(0, 7)})`);
  return { base: commit, ref: commit, move, release: { from, version, tag, bump: "cut", why, pulls: [], notes } };
}

export async function planFix(options: StableOptions = {}): Promise<StablePlan> {
  const root = options.root ?? ROOT;
  const branch = commitOf(root, BRANCH_REF) ?? fail(`${BRANCH} ブランチがありません。先に Canary を切り出してください（cut）`);
  const last = latestTag(tagsOf(root, STABLE_TAG_PREFIX), STABLE_TAG_PREFIX) ?? fail("Stable はまだ 1 つも出ていません。先に Canary を切り出してください（cut）");
  const from = last.slice(STABLE_TAG_PREFIX.length);
  const canary = canaryOf(from);
  const cutFrom = await canaryCommit(root, canary, options);
  const at = commitOf(root, `refs/tags/${last}`) ?? fail(`${last} のタグがありません`);

  // `stable` holds the Canary it was cut from and the fixes merged into it. A newer Canary in it was cut, and has no tag,
  // unless it is in the last Stable already and `stable` goes on from that: when the series goes up, the same commit gets
  // the next version of Gasho Canary too, with nothing changed.
  const newest = latestTag(tagsOf(root, TAG_PREFIX, "--merged", branch), TAG_PREFIX)?.slice(TAG_PREFIX.length);
  const goesOn = isAncestor(root, at, branch);
  if (newest && compareVersions(newest, canary) > 0 && !(goesOn && isAncestor(root, `refs/tags/${TAG_PREFIX}${newest}`, at))) fail(`Gasho Canary ${newest} の切り出しが途中です（${BRANCH} は進みましたが、まだ出ていません）。もう一度 ${newest} を切り出してください（cut）`);
  if (!isAncestor(root, cutFrom, at) || !goesOn) fail(`${BRANCH} の ${branch.slice(0, 7)} は、${TAG_PREFIX}${canary} から切り出した ${last} の続きではありません`);

  if (!(options.publishedStable ?? publishedVersions(root, STABLE_TAG_PREFIX)).includes(from)) return pending(last, at);
  if (git(root, "diff", "--name-only", at, branch) === "") {
    console.log(`::notice::${last} のあとに ${BRANCH} に入った直しはありません。何も出しません`);
    return { base: branch, ref: branch };
  }
  const version = nextFix(from);
  const notes = `Gasho ${from} → ${version}（Gasho Canary ${canary} から切り出した版の直し）\n${changes(root, `${at}..${branch}`)}`;
  console.log(`Gasho ${from} → ${version} from ${BRANCH} (${branch.slice(0, 7)})`);
  return { base: branch, ref: branch, release: { from, version, tag: STABLE_TAG_PREFIX + version, bump: "fix", why: "直し", pulls: [], notes } };
}

/**
 * Moves `stable` at origin to the commit of the plan, whatever it holds, but only from where the plan saw it. Nothing
 * else is pushed.
 */
export function moveStable(plan: StablePlan, root = ROOT): void {
  if (!plan.move) return;
  const { from, to } = plan.move;
  const ref = `refs/heads/${BRANCH}`;
  execFileSync("git", ["push", `--force-with-lease=${ref}:${from}`, "origin", `${to}:${ref}`], { cwd: root, stdio: "inherit" });
  console.log(`${BRANCH}: ${from.slice(0, 7) || "(none)"} → ${to.slice(0, 7)}`);
}

if (import.meta.main) {
  const step = process.argv[2];
  try {
    if (step === "plan") {
      const request = requestOf();
      const plan = await (request.what === "cut" ? planCut(request.canary) : planFix());
      console.log(JSON.stringify(plan, null, 2));
      output({ ...planOutputs(plan), move: String(plan.move !== undefined) });
    } else if (step === "move") {
      moveStable(planFromEnv());
    } else {
      console.error("usage: node scripts/stable.ts plan | move");
      process.exit(2);
    }
  } catch (e) {
    // One line, so that GitHub Actions shows it on the run.
    console.error(`::error::${(e as Error).message.replaceAll("\n", " ")}`);
    process.exit(1);
  }
}
