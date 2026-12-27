// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Whether a commit's macOS check passed, for a release (.github/workflows/macos-gate.yml): pull requests are not checked
// on macOS, main is (macos.yml), but not every commit of it: one that waited behind another gives way to a newer push
// (4rtofl/Gasho.GPUI#814).
//
//   node scripts/macos-ci.ts result <commit or tag>   writes the commit (sha) and its result to $GITHUB_OUTPUT:
//        success   its macOS check passed                      failure   it failed
//        waiting   it waits for a runner, or runs              none      it has none: cancelled, or never started
//   node scripts/macos-ci.ts gate                     whether the release may go on, from that $RESULT of the commit $SHA
//        and, for none, from the check this run ($GITHUB_RUN_ID, the release) made itself: from its job, not from
//        needs.<job>.result, since a check no runner took has not failed. It writes ready=true, or ready=false while
//        main's check still waits or runs, and fails otherwise. The release's own check is kept on the commit, as the
//        commit status RELEASE_STATUS, so that the releases after it (one every 15 minutes) do not take a macOS runner
//        for the same check again; one that did not run to its end is not kept, and the next release checks again.
//
// Both read GITHUB_REPOSITORY (owner/name) and GITHUB_TOKEN: checks: read, contents: read and statuses: read for result,
// actions: read and statuses: write for gate.
import fs from "node:fs";

/** The check of macos.yml: the name of its job, then that of darwin-check.yml's. */
export const MAIN_CHECK = "macOS / darwin-arm64";
/** The check ci.yml made of every commit of main before macos.yml, for the releases of those commits. */
export const OLD_CHECK = "darwin-arm64";
/** The commit status a release keeps the result of its own check in. */
export const RELEASE_STATUS = "macOS (release)";

/** A check run as the REST API (GET /repos/{owner}/{repo}/commits/{ref}/check-runs) lists it, with what is read here. */
export interface CheckRun {
  id: number;
  name: string;
  status: string;
  conclusion: string | null;
  completed_at: string | null;
  app: { slug: string } | null;
}

/** The last status of a context, as GET /repos/{owner}/{repo}/commits/{ref}/status lists it. */
export interface CommitStatus {
  context: string;
  state: string;
  updated_at: string;
}

export type Result = "success" | "failure" | "waiting" | "none";

/**
 * The macOS result of a commit. The last check that passed or failed counts, so that a check run again, or by hand, takes
 * the place of a failed one; one that is still to end counts before a failed one. A cancelled check says nothing.
 */
export function verdict(checks: CheckRun[], statuses: CommitStatus[] = []): Result {
  const ours = checks.filter((c) => [MAIN_CHECK, OLD_CHECK].includes(c.name) && c.app?.slug === "github-actions");
  const ended: { at: number; passed: boolean }[] = [];
  for (const c of ours) {
    if (c.status !== "completed") continue;
    if (c.conclusion === "success" || c.conclusion === "failure" || c.conclusion === "timed_out") {
      ended.push({ at: Date.parse(c.completed_at ?? "") || 0, passed: c.conclusion === "success" });
    }
  }
  for (const s of statuses) {
    if (s.context !== RELEASE_STATUS || (s.state !== "success" && s.state !== "failure")) continue;
    ended.push({ at: Date.parse(s.updated_at), passed: s.state === "success" });
  }
  const last = ended.sort((a, b) => a.at - b.at).at(-1);
  if (last?.passed) return "success";
  if (ours.some((c) => c.status !== "completed")) return "waiting";
  return last ? "failure" : "none";
}

/** A job as GET /repos/{owner}/{repo}/actions/runs/{run_id}/jobs lists it. */
export interface Job {
  name: string;
  status: string;
  conclusion: string | null;
}

/** What the macOS check a release made itself found: none when it did not run to its end (no runner took it, say). */
export function ownCheck(jobs: Job[]): "success" | "failure" | "none" {
  // darwin-check.yml's job, after the names of the jobs that call it.
  const job = jobs.find((j) => j.name.endsWith(" / darwin-arm64"));
  if (job?.status !== "completed") return "none";
  if (job.conclusion === "success") return "success";
  return job.conclusion === "failure" || job.conclusion === "timed_out" ? "failure" : "none";
}

function need(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`${name} is needed`);
  return value;
}

async function api<T>(method: string, path: string, body?: unknown): Promise<T> {
  const url = `${process.env.GITHUB_API_URL || "https://api.github.com"}/repos/${need("GITHUB_REPOSITORY")}${path}`;
  const res = await fetch(url, {
    method,
    headers: {
      authorization: `Bearer ${need("GITHUB_TOKEN")}`,
      accept: "application/vnd.github+json",
      "x-github-api-version": "2022-11-28",
    },
    ...(body === undefined ? {} : { body: JSON.stringify(body) }),
    signal: AbortSignal.timeout(30_000),
  });
  if (!res.ok) throw new Error(`${method} ${url}: ${res.status} ${await res.text()}`);
  return (await res.json()) as T;
}

function output(values: Record<string, string>): void {
  const text = Object.entries(values).map(([k, v]) => `${k}=${v}\n`).join("");
  process.stdout.write(text);
  if (process.env.GITHUB_OUTPUT) fs.appendFileSync(process.env.GITHUB_OUTPUT, text);
}

async function result(ref: string): Promise<void> {
  const { sha } = await api<{ sha: string }>("GET", `/commits/${encodeURIComponent(ref)}`);
  const checks: CheckRun[] = [];
  // By name: a commit of main has more check runs than a page holds.
  for (const name of [MAIN_CHECK, OLD_CHECK]) {
    const page = await api<{ check_runs: CheckRun[] }>("GET", `/commits/${sha}/check-runs?check_name=${encodeURIComponent(name)}&per_page=100`);
    checks.push(...page.check_runs);
  }
  const { statuses } = await api<{ statuses: CommitStatus[] }>("GET", `/commits/${sha}/status?per_page=100`);
  output({ sha, result: verdict(checks, statuses) });
}

async function gate(): Promise<void> {
  const sha = need("SHA");
  const short = sha.slice(0, 7);
  const { RESULT } = process.env;
  if (RESULT === "success") {
    console.log(`the macOS check of ${short} passed`);
    return output({ ready: "true" });
  }
  if (RESULT === "waiting") {
    console.log(`::notice::${short} の macOS の確かめがまだ終わっていないので、公開しません。次の起動で見直します`);
    return output({ ready: "false" });
  }
  if (RESULT === "failure") throw new Error(`${short} の macOS の確かめが落ちているので、公開しません（CONTRIBUTING.md「macOS の確かめ」）`);
  if (RESULT !== "none") throw new Error(`not a result: ${RESULT}`);
  const run = need("GITHUB_RUN_ID");
  const { jobs } = await api<{ jobs: Job[] }>("GET", `/actions/runs/${run}/jobs?per_page=100`);
  const own = ownCheck(jobs);
  if (own === "none") throw new Error(`${short} の macOS の確かめが最後まで流れなかったので、公開しません。次の起動でもう一度確かめます`);
  await api("POST", `/statuses/${sha}`, {
    context: RELEASE_STATUS,
    state: own,
    description: "リリースの中で流した macOS の確かめ（darwin-check.yml）",
    target_url: `${process.env.GITHUB_SERVER_URL}/${need("GITHUB_REPOSITORY")}/actions/runs/${run}`,
  });
  if (own === "failure") throw new Error(`${short} の macOS の確かめがこのリリースの中で落ちたので、公開しません`);
  output({ ready: "true" });
}

async function main(): Promise<void> {
  const [command, ref] = process.argv.slice(2);
  if (command === "result" && ref) return result(ref);
  if (command === "gate") return gate();
  throw new Error("usage: node scripts/macos-ci.ts result <commit or tag> | gate");
}

if (import.meta.main) {
  try {
    await main();
  } catch (e) {
    console.log(`::error::${(e as Error).message}`);
    process.exitCode = 1;
  }
}
