// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Deletes the older caches Swatinem/rust-cache saved on main, after a run of CI on main has saved new ones
// (.github/workflows/ci.yml, the job cache-cleanup): of each job's caches, only the newest stays. Without this, a job's
// cache of the commit before stays beside the new one until the repository's 10 GB pushes out what was read last, and
// that may be a cache still in use. Caches of other refs, and those that are not rust-cache's, are left alone.
//
//   node scripts/cache-cleanup.ts [--dry-run]    GITHUB_TOKEN (with actions: write; read, for --dry-run) and
//                                                GITHUB_REPOSITORY (owner/name) from the environment
//
// --dry-run says what it would delete and deletes nothing.

/** A cache as the REST API (GET /repos/{owner}/{repo}/actions/caches) lists it, with only what is read here. */
export interface Cache {
  id: number;
  key: string;
  ref: string;
  created_at: string;
}

export const MAIN = "refs/heads/main";

/**
 * The job a key of rust-cache is of: the key without its two hashes at the end (of the toolchain and environment, and of
 * the lock files), as in v0-rust-<key>-<job>-<OS>-<arch>-<hash>-<hash>. null for a key that is not rust-cache's.
 */
export function jobOf(key: string): string | null {
  const m = /^(v0-rust-.+)-[0-9a-f]+-[0-9a-f]+$/.exec(key);
  return m ? m[1] : null;
}

/** The caches of main to delete: of each job's, all but the newest (by created_at, then by id). */
export function staleCaches(caches: Cache[]): Cache[] {
  const byJob = new Map<string, Cache[]>();
  for (const c of caches) {
    if (c.ref !== MAIN) continue;
    const job = jobOf(c.key);
    if (job === null) continue;
    byJob.set(job, [...(byJob.get(job) ?? []), c]);
  }
  const stale: Cache[] = [];
  for (const list of byJob.values()) {
    list.sort((a, b) => Date.parse(b.created_at) - Date.parse(a.created_at) || b.id - a.id);
    stale.push(...list.slice(1));
  }
  return stale;
}

const API = "https://api.github.com";

async function api(method: string, path: string, token: string): Promise<Response> {
  return fetch(`${API}${path}`, {
    method,
    headers: { authorization: `Bearer ${token}`, accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" },
    signal: AbortSignal.timeout(30_000),
  });
}

async function listMain(repo: string, token: string): Promise<Cache[]> {
  const caches: Cache[] = [];
  for (let page = 1; ; page++) {
    const res = await api("GET", `/repos/${repo}/actions/caches?ref=${encodeURIComponent(MAIN)}&per_page=100&page=${page}`, token);
    if (!res.ok) throw new Error(`listing the caches: ${res.status} ${await res.text()}`);
    const body = (await res.json()) as { actions_caches: Cache[] };
    caches.push(...body.actions_caches);
    if (body.actions_caches.length < 100) return caches;
  }
}

async function main(): Promise<void> {
  const dryRun = process.argv.includes("--dry-run");
  const token = process.env.GITHUB_TOKEN;
  const repo = process.env.GITHUB_REPOSITORY;
  if (!token || !repo) throw new Error("GITHUB_TOKEN and GITHUB_REPOSITORY are needed");
  const caches = await listMain(repo, token);
  const stale = staleCaches(caches);
  const staleIds = new Set(stale.map((c) => c.id));
  for (const c of caches) if (jobOf(c.key) !== null && !staleIds.has(c.id)) console.log(`keep    ${c.key} (${c.created_at})`);
  for (const c of stale) {
    console.log(`${dryRun ? "would delete" : "delete"}  ${c.key} (${c.created_at})`);
    if (dryRun) continue;
    const res = await api("DELETE", `/repos/${repo}/actions/caches/${c.id}`, token);
    // 404: a run of main a moment later has deleted it already.
    if (!res.ok && res.status !== 404) throw new Error(`deleting ${c.key}: ${res.status} ${await res.text()}`);
  }
}

if (import.meta.main) await main();
