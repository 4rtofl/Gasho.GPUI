// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// How stable.ts cuts Gasho (Stable) from a version of Gasho Canary, and releases the fixes merged into `stable`
// (4rtofl/Gasho.GPUI#776), in git repositories of their own: node --test scripts/*.test.ts
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, test, type TestContext } from "node:test";
import { pathToFileURL } from "node:url";
import { buildVersion, makePlan, planOutputs, releaseArgs, tagMessage, tagRelease } from "./release.ts";
import { canaryOf, moveStable, nextFix, planCut, planFix, requestOf, type StableOptions, stableVersion } from "./stable.ts";

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gpui-stable-"));
after(() => fs.rmSync(dir, { recursive: true, force: true }));
const env = { ...process.env, GIT_CONFIG_GLOBAL: os.devNull, GIT_CONFIG_NOSYSTEM: "1" };
let count = 0;

function file(name: string, text: string): string {
  const f = path.join(dir, `${count++}-${name}`);
  fs.writeFileSync(f, text);
  return pathToFileURL(f).href;
}

/**
 * This repository as the Stable workflow has it checked out: main with a tag of Gasho Canary on each of `canaries`, a
 * commit after the last, and `stable` in refs/remotes/origin once it is cut.
 */
function repo(canaries: string[]) {
  const root = path.join(dir, `repo-${count++}`);
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  fs.mkdirSync(path.join(root, "scripts"));
  fs.writeFileSync(path.join(root, "Cargo.toml"), '[package]\nname = "gasho-gpui"\nversion.workspace = true\n\n[workspace.package]\nversion = "0.1.0"\n');
  fs.writeFileSync(path.join(root, "src/main.rs"), "fn main() {}\n");
  fs.writeFileSync(path.join(root, "scripts/release.ts"), "process.env.GASHO_GITLINK_URL;\n");
  fs.writeFileSync(path.join(root, "scripts/stable.ts"), "// cuts Stable\n");
  const git = (...args: string[]) =>
    execFileSync("git", ["-c", "user.name=test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false", ...args], { cwd: root, encoding: "utf8", env }).trim();
  git("init", "-q", "-b", "main");
  git("add", ".");
  git("commit", "-q", "-m", "はじめ (#1)");
  let pull = 2;
  const change = (subject = `変える (#${pull++})`) => {
    fs.appendFileSync(path.join(root, "src/main.rs"), `// ${subject}\n`);
    git("commit", "-q", "-am", subject);
    return git("rev-parse", "HEAD");
  };
  const at: Record<string, string> = {};
  for (const version of canaries) {
    at[version] = change();
    git("tag", `gpui-v${version}`);
  }
  const gitlink = git("rev-parse", "HEAD");
  change();
  const refs = () => git("for-each-ref", "--format=%(refname) %(objectname)");
  /** Puts `stable` on `sha`, as the workflow (or a merged pull request) leaves it at origin. */
  const stableAt = (sha: string) => git("update-ref", "refs/remotes/origin/stable", sha);
  /** Merges a fix into `stable`. */
  const fix = (subject: string) => {
    git("checkout", "-q", "--detach", "refs/remotes/origin/stable");
    const sha = change(subject);
    stableAt(sha);
    git("checkout", "-q", "main");
    return sha;
  };
  const options = (more: StableOptions = {}): StableOptions => ({
    root,
    gitlinkUrl: file("gitlink", gitlink),
    published: canaries,
    publishedStable: git("tag", "--list", "gpui-stable-v*").split("\n").filter(Boolean).map((t) => t.slice("gpui-stable-v".length)),
    ...more,
  });
  /** Cuts `canary` whole: `stable` and the tag as the jobs after the plan leave them. */
  const cut = async (canary: string) => {
    const plan = await planCut(canary, options());
    stableAt(plan.base);
    git("tag", "-a", plan.release!.tag, "-m", "cut", plan.base);
    return plan;
  };
  return { root, git, at, gitlink, change, refs, stableAt, fix, options, cut };
}

// ---- 1

test("the version of Stable is x.y.((z+1)×100) of the Canary it is cut from, and its tag gpui-stable-v…", async () => {
  assert.equal(stableVersion("1.122.0"), "1.122.100");
  assert.equal(stableVersion("1.122.3"), "1.122.400");
  assert.equal(stableVersion("2.0.99"), "2.0.10000");
  for (const canary of ["1.122.0", "1.122.3", "2.0.99"]) assert.equal(canaryOf(stableVersion(canary)), canary);
  assert.equal(canaryOf("1.122.401"), "1.122.3");
  assert.equal(canaryOf("1.122.499"), "1.122.3");
  // Not a version of Stable: a Canary's.
  assert.throws(() => canaryOf("1.122.3"), /not a version of Gasho \(Stable\)/);

  const r = repo(["1.122.0", "1.122.3"]);
  const plan = await planCut("1.122.3", r.options());
  assert.equal(plan.release?.version, "1.122.400");
  assert.equal(plan.release?.tag, "gpui-stable-v1.122.400");
  assert.equal(buildVersion(plan), "1.122.400");
  // Built and tagged on the commit of the Canary, by its SHA: what was checked is what the jobs check out.
  assert.equal(plan.base, r.at["1.122.3"]);
  assert.equal(plan.ref, r.at["1.122.3"]);
  assert.deepEqual(plan.move, { from: "", to: r.at["1.122.3"] });
  const outputs = planOutputs(plan);
  assert.equal(outputs.todo, "true");
  assert.equal(outputs.release, "true");
});

test("a newer Canary is cut over a Stable that was fixed, which stays in its tag", async () => {
  const r = repo(["1.122.0", "1.122.3"]);
  await r.cut("1.122.0");
  const fixed = r.fix("急ぎの直し (#90)");
  r.git("tag", "gpui-stable-v1.122.101", fixed);
  const plan = await planCut("1.122.3", r.options());
  assert.equal(plan.release?.version, "1.122.400");
  assert.equal(plan.release?.from, "1.122.101");
  assert.deepEqual(plan.move, { from: fixed, to: r.at["1.122.3"] });
});

// ---- 2

test("a Canary that cannot be cut is refused, and nothing is changed", async () => {
  const r = repo(["1.121.0", "1.122.0", "1.122.3", "1.122.100"]);
  await r.cut("1.122.0");
  // A Canary tagged on a commit Gasho.Epic's main does not point past: main went on, and a branch beside it.
  r.git("tag", "gpui-v1.123.0", "main");
  r.git("checkout", "-q", "-b", "side", r.at["1.121.0"]);
  r.change("脇の変更");
  r.git("tag", "gpui-v1.122.4");
  r.git("checkout", "-q", "main");
  const before = r.refs();
  const all = ["1.121.0", "1.122.0", "1.122.3", "1.122.4", "1.122.100", "1.123.0"];
  for (const [canary, published, want] of [
    ["1.122.3", ["1.122.0"], /gpui-v1\.122\.3 .*公開されていません/],
    ["1.122.9", all, /gpui-v1\.122\.9 .*公開されていません/],
    ["1.122.9", [...all, "1.122.9"], /gpui-v1\.122\.9 .*タグがありません/],
    ["1.123.0", all, /gpui-v1\.123\.0 .*gitlink .*履歴にありません/],
    ["1.122.4", all, /gpui-v1\.122\.4 .*gitlink .*履歴にありません/],
    ["1.121.0", all, /1\.121\.100 .*今の Stable 1\.122\.100 より古い/],
    ["1.122.0", all, /1\.122\.100 .*もう出しています/],
    ["1.122.100", all, /z が 100 以上/],
  ] as const) {
    await assert.rejects(planCut(canary, r.options({ published: [...published] })), want, canary);
  }
  assert.equal(r.refs(), before);
});

test("an older Canary than the fixed Stable's is refused", async () => {
  const r = repo(["1.122.0", "1.122.3"]);
  await r.cut("1.122.3");
  r.git("tag", "gpui-stable-v1.122.401", r.fix("急ぎの直し (#90)"));
  await assert.rejects(planCut("1.122.0", r.options()), /1\.122\.100 .*今の Stable 1\.122\.401 より古い/);
  await assert.rejects(planCut("1.122.3", r.options()), /1\.122\.400 .*今の Stable 1\.122\.401 より古い/);
});

test("a Canary from before Stable could be cut is refused: the jobs after the plan run its scripts", async () => {
  const r = repo(["1.122.0"]);
  r.git("rm", "-q", "scripts/stable.ts");
  r.git("commit", "-q", "-m", "without stable.ts");
  r.git("tag", "gpui-v1.122.1");
  const gitlinkUrl = file("gitlink", r.git("rev-parse", "HEAD"));
  await assert.rejects(planCut("1.122.1", r.options({ gitlinkUrl, published: ["1.122.0", "1.122.1"] })), /scripts\/stable\.ts/);
});

test("a gitlink that cannot be read stops the plan", async () => {
  const r = repo(["1.122.0"]);
  await assert.rejects(planCut("1.122.0", r.options({ gitlinkUrl: file("gitlink", "<html>") })), /cannot read the gitlink/);
});

test("what the person typed is a version of the form x.y.z, or refused", () => {
  assert.deepEqual(requestOf({ WHAT: "cut", CANARY: " 1.122.3 " }), { what: "cut", canary: "1.122.3" });
  assert.deepEqual(requestOf({ WHAT: "fix", CANARY: "" }), { what: "fix" });
  for (const canary of [undefined, "", "gpui-v1.122.3", "1.122", "1.122.3.4", "1.122.03", "1.122.3; id", "$(id)", "1.122.3\n1.122.4", "--help"]) {
    assert.throws(() => requestOf({ WHAT: "cut", CANARY: canary }), /x\.y\.z/, String(canary));
  }
  assert.throws(() => requestOf({ WHAT: "fix", CANARY: "1.122.3" }), /版は選べません/);
  assert.throws(() => requestOf({ WHAT: "", CANARY: "1.122.3" }), /cut か fix/);
});

// ---- 3

test("a fix merged into stable is released with z one higher; without one, nothing is", async () => {
  const r = repo(["1.122.0", "1.122.3"]);
  await r.cut("1.122.0");
  const none = await planFix(r.options());
  assert.equal(none.release, undefined);
  assert.equal(none.pending, undefined);
  assert.equal(planOutputs(none).todo, "false");

  const first = r.fix("急ぎの直し (#90)");
  const plan = await planFix(r.options());
  assert.equal(plan.release?.version, "1.122.101");
  assert.equal(plan.release?.tag, "gpui-stable-v1.122.101");
  assert.equal(plan.base, first);
  assert.equal(plan.ref, first);
  assert.equal(plan.move, undefined, "a fix does not move stable");
  assert.match(plan.release!.notes!, /1\.122\.100 → 1\.122\.101/);
  assert.match(plan.release!.notes!, /^- 急ぎの直し \(#90\)$/m);
  r.git("tag", "gpui-stable-v1.122.101", first);
  assert.equal(planOutputs(await planFix(r.options())).todo, "false");

  // Merged and taken back: the same source.
  r.fix("もう 1 つの直し (#91)");
  assert.equal((await planFix(r.options())).release?.version, "1.122.102");
  const back = r.git("commit-tree", `${first}^{tree}`, "-p", "refs/remotes/origin/stable", "-m", "戻す (#92)");
  r.stableAt(back);
  assert.equal(planOutputs(await planFix(r.options())).todo, "false");
});

test("the 100th fix, whose version would be of the next Canary's, is refused", async () => {
  assert.equal(nextFix("1.122.400"), "1.122.401");
  assert.equal(nextFix("1.122.498"), "1.122.499");
  assert.throws(() => nextFix("1.122.499"), /99 回/);
  const r = repo(["1.122.0"]);
  await r.cut("1.122.0");
  r.git("tag", "gpui-stable-v1.122.199", r.fix("99 回目 (#90)"));
  r.fix("100 回目 (#91)");
  await assert.rejects(planFix(r.options()), /99 回/);
});

test("a fix is released only from a stable that goes on from the last Stable", async () => {
  const none = repo(["1.122.0"]);
  await assert.rejects(planFix(none.options()), /stable ブランチがありません/);

  // A cut that failed after stable was moved: its version is made by cutting it again, not as a fix of the one before.
  const r = repo(["1.122.0", "1.122.3"]);
  await r.cut("1.122.0");
  r.stableAt(r.at["1.122.3"]);
  await assert.rejects(planFix(r.options()), /1\.122\.3 の切り出しが途中/);
  assert.equal((await planCut("1.122.3", r.options())).release?.version, "1.122.400");

  // A stable moved to a commit beside the last Stable.
  r.git("checkout", "-q", "--detach", `${r.at["1.122.0"]}^`);
  r.stableAt(r.change("脇の変更"));
  r.git("checkout", "-q", "main");
  await assert.rejects(planFix(r.options()), /gpui-stable-v1\.122\.100 の続きではありません/);
});

// When the series goes up, the commit of the last Gasho Canary gets the first version of the new one too, with nothing
// changed (gpui-v1.122.0 and gpui-v1.123.0 are on one commit): a tag newer than the Canary Stable was cut from is then no
// sign of a newer cut.
for (const when of ["after", "before"]) {
  test(`a fix is released when the commit Stable was cut from has a newer Canary's tag too, put there ${when} the cut`, async () => {
    const r = repo(["1.125.0"]);
    const newer = () => r.git("tag", "gpui-v1.126.0", r.at["1.125.0"]);
    if (when === "before") newer();
    await r.cut("1.125.0");
    if (when === "after") newer();
    assert.equal(planOutputs(await planFix(r.options())).todo, "false", "there is no fix yet");

    for (const version of ["1.125.101", "1.125.102"]) {
      const fixed = r.fix(`${version} の直し (#90)`);
      const plan = await planFix(r.options());
      assert.equal(plan.release?.version, version);
      assert.equal(plan.ref, fixed);
      r.git("tag", `gpui-stable-v${version}`, fixed);
    }
  });
}

test("a cut of the newer Canary on the same commit that failed after stable was moved makes no fix of the wrong source", async () => {
  const r = repo(["1.125.0"]);
  r.git("tag", "gpui-v1.126.0", r.at["1.125.0"]);
  const published = ["1.125.0", "1.126.0"];
  await r.cut("1.125.0");

  // stable is where the last Stable is: there is nothing to release, and a fix merged now goes on from that Stable.
  r.stableAt((await planCut("1.126.0", r.options({ published }))).move!.to);
  assert.equal(planOutputs(await planFix(r.options({ published }))).todo, "false");
  const fixed = r.fix("急ぎの直し (#90)");
  assert.equal((await planFix(r.options({ published }))).release?.version, "1.125.101");
  r.git("tag", "gpui-stable-v1.125.101", fixed);

  // stable went back from a fix that was released: neither it nor a fix merged into it since is 1.125.102, which would
  // lose the first fix.
  r.stableAt((await planCut("1.126.0", r.options({ published }))).move!.to);
  await assert.rejects(planFix(r.options({ published })), /1\.126\.0 の切り出しが途中/);
  r.fix("次の直し (#91)");
  await assert.rejects(planFix(r.options({ published })), /1\.126\.0 の切り出しが途中/);
  assert.equal((await planCut("1.126.0", r.options({ published }))).release?.version, "1.126.100");
});

test("a Stable tagged but not published is published by the next run, from the tag's commit", async () => {
  const r = repo(["1.122.0", "1.122.3"]);
  await r.cut("1.122.0");
  r.fix("急ぎの直し (#90)");
  const publishedStable: string[] = [];
  const again = await planFix(r.options({ publishedStable }));
  assert.equal(again.pending, "gpui-stable-v1.122.100");
  assert.equal(again.ref, r.at["1.122.0"]);
  assert.equal(again.release, undefined);
  assert.equal(buildVersion(again), "1.122.100");
  const cut = await planCut("1.122.0", r.options({ publishedStable }));
  assert.equal(cut.pending, "gpui-stable-v1.122.100");
  assert.equal(cut.move, undefined, "stable already has a fix on it");
  // Both go through the macOS check as a new version does (stable.yml's macos), of the commit of the tag.
  for (const plan of [again, cut]) {
    const { todo, ref } = planOutputs(plan);
    assert.deepEqual({ todo, ref }, { todo: "true", ref: r.at["1.122.0"] });
  }
  // A newer Canary does not wait for it.
  assert.equal((await planCut("1.122.3", r.options({ publishedStable }))).release?.version, "1.122.400");

  // A tag that is not of the Canary its version says is never published.
  r.git("tag", "-d", "gpui-stable-v1.122.100");
  r.git("tag", "gpui-stable-v1.122.100", "main");
  await assert.rejects(planCut("1.122.0", r.options({ publishedStable })), /gpui-stable-v1\.122\.100/);
  await assert.rejects(planFix(r.options({ publishedStable })), /gpui-stable-v1\.122\.100/);
});

test("stable is moved to the Canary's commit even when it cannot be fast-forwarded, unless someone moved it since the plan", async () => {
  const r = repo(["1.122.0", "1.122.3"]);
  const origin = path.join(dir, `origin-${count++}.git`);
  execFileSync("git", ["init", "-q", "--bare", origin], { env });
  r.git("remote", "add", "origin", origin);
  const at = () => execFileSync("git", ["for-each-ref", "--format=%(refname) %(objectname)"], { cwd: origin, encoding: "utf8", env }).trim();
  const first = await planCut("1.122.0", r.options());
  moveStable(first, r.root);
  assert.equal(at(), `refs/heads/stable ${r.at["1.122.0"]}`);
  r.git("tag", "gpui-stable-v1.122.100", first.base);
  r.git("fetch", "-q", "origin");
  const fixed = r.fix("急ぎの直し (#90)");
  r.git("push", "-q", "origin", `${fixed}:refs/heads/stable`);
  const next = await planCut("1.122.3", r.options());
  const late = r.fix("計画のあとの直し (#91)");
  r.git("push", "-q", "origin", `${late}:refs/heads/stable`);
  assert.throws(() => moveStable(next, r.root));
  assert.equal(at(), `refs/heads/stable ${late}`);
  moveStable(await planCut("1.122.3", r.options()), r.root);
  assert.equal(at(), `refs/heads/stable ${r.at["1.122.3"]}`, "no tag and no other branch is pushed");
});

// ---- 4

test("Stable's release is never the latest; Gasho Canary's is made as before", () => {
  const stable = releaseArgs("gpui-stable-v1.122.100", "notes.md", ["a.zip"], true);
  assert.deepEqual(stable.create, ["release", "create", "gpui-stable-v1.122.100", "--draft", "--verify-tag", "--title", "Gasho 1.122.100", "--notes-file", "notes.md", "a.zip"]);
  assert.deepEqual(stable.publish, ["release", "edit", "gpui-stable-v1.122.100", "--draft=false", "--latest=false"]);
  const canary = releaseArgs("gpui-v1.122.1", "notes.md", ["a.zip"], false);
  assert.deepEqual(canary.create, ["release", "create", "gpui-v1.122.1", "--draft", "--verify-tag", "--title", "gasho-gpui 1.122.1", "--notes-file", "notes.md", "a.zip"]);
  assert.deepEqual(canary.publish, ["release", "edit", "gpui-v1.122.1", "--draft=false"]);
  assert.deepEqual(releaseArgs("gpui-v1.122.1", "notes.md", ["a.zip"], true).create.slice(-2), ["--prerelease", "a.zip"]);
});

test("the version of the next Gasho Canary does not see the versions of Stable", async () => {
  const r = repo(["1.122.0"]);
  const canary = () =>
    makePlan({ root: r.root, gitlinkUrl: file("gitlink", r.git("rev-parse", "main")), versionsUrl: file("versions.json", '{"series": "1.122", "issue": 1}'), published: ["1.122.0"], pulls: () => [], epicPull: () => undefined });
  const before = await canary();
  assert.equal(before.release?.version, "1.122.1");
  assert.equal(before.release?.tag, "gpui-v1.122.1");
  await r.cut("1.122.0");
  r.git("tag", "gpui-stable-v1.122.101", r.fix("急ぎの直し (#90)"));
  assert.deepEqual(await canary(), before);
});

test("the tag of Stable keeps what its release says: where it was cut from, and what is new since the last one", async () => {
  const r = repo(["1.121.0", "1.122.0", "1.122.3"]);
  const first = await r.cut("1.121.0");
  assert.match(first.release!.notes!, /^Gasho 1\.121\.100（Gasho Canary 1\.121\.0 から切り出し）\n/);
  assert.doesNotMatch(first.release!.notes!, /^- /m, "nothing to compare with");
  const plan = await planCut("1.122.3", r.options());
  assert.match(plan.release!.notes!, /^Gasho 1\.121\.100 → 1\.122\.400（Gasho Canary 1\.122\.3 から切り出し）\n/);
  assert.match(plan.release!.notes!, /^## 入った変更\n\n- 変える \(#4\)\n- 変える \(#3\)$/m);
  assert.equal(tagMessage(plan.release!), plan.release!.notes);
  r.git("checkout", "-q", "--detach", plan.base);
  assert.deepEqual(tagRelease(plan, r.root), { tag: "gpui-stable-v1.122.400", made: true });
  assert.equal(r.git("rev-parse", "gpui-stable-v1.122.400^{commit}"), r.at["1.122.3"]);
  // The headings are not taken for comments.
  assert.equal(r.git("for-each-ref", "--format=%(contents)", "refs/tags/gpui-stable-v1.122.400"), plan.release!.notes!.trim());
});

test("a long list of what is new is cut short, to fit where the plan is passed", async () => {
  const r = repo(["1.121.0"]);
  await r.cut("1.121.0");
  for (let i = 0; i < 105; i++) r.git("commit", "-q", "--allow-empty", "-m", `変更 ${i}`);
  r.git("tag", "gpui-v1.122.0");
  const plan = await planCut("1.122.0", r.options({ published: ["1.122.0"], gitlinkUrl: file("gitlink", r.git("rev-parse", "HEAD")) }));
  const lines = plan.release!.notes!.split("\n").filter((l) => l.startsWith("- "));
  assert.equal(lines.length, 101);
  assert.equal(lines[0], "- 変更 104");
  assert.equal(lines[100], "- ほか 6 件");
});

// ---- 4rtofl/Gasho.GPUI#826: a cut that may lose the fixes of the last Stable says so

/** The warnings of a cut of `canary` from `r`, as GitHub shows them, and its plan. */
async function warned(t: TestContext, r: ReturnType<typeof repo>, canary: string) {
  const log = t.mock.method(console, "log", () => {});
  try {
    const plan = await planCut(canary, r.options());
    const lines = log.mock.calls.map((c) => String(c.arguments[0])).filter((l) => l.startsWith("::warning::"));
    // GitHub takes a warning up to the end of its line.
    for (const line of lines) assert.doesNotMatch(line, /[\r\n]/);
    const warnings = lines.map((l) => l.slice("::warning::".length).replaceAll("%0D", "\r").replaceAll("%0A", "\n").replaceAll("%25", "%"));
    return { plan, warnings };
  } finally {
    log.mock.restore();
  }
}

/** A Stable cut from 1.122.0 whose two fixes were released, in two versions. */
async function fixedTwice() {
  const r = repo(["1.121.0", "1.122.0", "1.122.3"]);
  await r.cut("1.122.0");
  r.git("tag", "gpui-stable-v1.122.101", r.fix("急ぎの直し (#90)"));
  r.git("tag", "gpui-stable-v1.122.102", r.fix("100% で落ちる%0Aのを直す (#91)"));
  return r;
}

test("a cut that may lose the released fixes of the last Stable warns, with the subject of each", async (t) => {
  const r = await fixedTwice();
  const { warnings } = await warned(t, r, "1.122.3");
  assert.equal(warnings.length, 1);
  assert.match(warnings[0], /1\.122\.102 .*gpui-v1\.122\.3 に入っていないかもしれません/);
  // Every fix since the Canary it was cut from, not the last version's alone; and nothing of the Canaries.
  assert.deepEqual(warnings[0].split("\n").slice(1), ["- 100% で落ちる%0Aのを直す (#91)", "- 急ぎの直し (#90)"]);
});

test("a cut warns of a released fix that main has too: their commits differ, and it is not guessed", async (t) => {
  const r = repo(["1.122.0"]);
  await r.cut("1.122.0");
  const inMain = r.change("急ぎの直し (#90)");
  r.git("tag", "gpui-v1.122.1", inMain);
  r.git("tag", "gpui-stable-v1.122.101", r.fix("急ぎの直し (#91)"));
  const options = r.options({ published: ["1.122.0", "1.122.1"], gitlinkUrl: file("gitlink", inMain) });
  const { warnings } = await warned(t, { ...r, options: () => options }, "1.122.1");
  assert.equal(warnings.length, 1);
  assert.match(warnings[0], /^- 急ぎの直し \(#91\)$/m);
});

test("a cut over a Stable with no fix does not warn", async (t) => {
  const r = repo(["1.121.0", "1.122.0", "1.122.3"]);
  assert.deepEqual((await warned(t, r, "1.121.0")).warnings, [], "the first cut");
  await r.cut("1.121.0");
  assert.deepEqual((await warned(t, r, "1.122.0")).warnings, []);
  // The fixes of a Stable before the last are not in what is cut over: that cut warned of them.
  r.git("tag", "gpui-stable-v1.121.101", r.fix("前の Stable の直し (#90)"));
  await r.cut("1.122.0");
  assert.deepEqual((await warned(t, r, "1.122.3")).warnings, []);
});

test("a cut warns of the fixes that were not released as before, alone or beside those that were", async (t) => {
  const unreleased = (sha: string) =>
    `stable の ${sha.slice(0, 7)} には、まだ出していない直しがあります。stable を gpui-v1.122.3 に付け替えるので、その直しは Stable に残りません（main に入っているかを確かめてください）`;
  const r = repo(["1.122.0", "1.122.3"]);
  await r.cut("1.122.0");
  const alone = r.fix("まだ出していない直し (#90)");
  assert.deepEqual((await warned(t, r, "1.122.3")).warnings, [unreleased(alone)]);

  const both = await fixedTwice();
  const sha = both.fix("まだ出していない直し (#92)");
  const { warnings } = await warned(t, both, "1.122.3");
  assert.equal(warnings.length, 2);
  assert.ok(warnings.includes(unreleased(sha)));
  const released = warnings.find((w) => w !== unreleased(sha))!;
  assert.deepEqual(released.split("\n").slice(1), ["- 100% で落ちる%0Aのを直す (#91)", "- 急ぎの直し (#90)"], "only what was released");
});

test("a cut that warns has the same plan", async (t) => {
  const r = await fixedTwice();
  const from = r.fix("まだ出していない直し (#92)");
  const before = r.refs();
  const { plan, warnings } = await warned(t, r, "1.122.3");
  assert.equal(warnings.length, 2);
  const to = r.at["1.122.3"];
  const why = "Gasho Canary 1.122.3 から切り出し";
  assert.deepEqual(plan, {
    base: to,
    ref: to,
    move: { from, to },
    release: { from: "1.122.102", version: "1.122.400", tag: "gpui-stable-v1.122.400", bump: "cut", why, pulls: [], notes: `Gasho 1.122.102 → 1.122.400（${why}）\n\n## 入った変更\n\n- 変える (#4)\n` },
  });
  assert.equal(r.refs(), before);
});
