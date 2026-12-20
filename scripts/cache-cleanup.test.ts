// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Which caches cache-cleanup.ts deletes after a run of CI on main, on lists like the one the API gave on 2026-12-20:
// node --test scripts/*.test.ts
import assert from "node:assert/strict";
import { test } from "node:test";
import { type Cache, jobOf, staleCaches } from "./cache-cleanup.ts";

let next = 1;
function cache(key: string, created_at: string, ref = "refs/heads/main"): Cache {
  return { id: next++, key, ref, created_at };
}

const ids = (caches: Cache[]) => caches.map((c) => c.id).sort((a, b) => a - b);

test("the job of a key of rust-cache is the key without its two hashes", () => {
  assert.equal(jobOf("v0-rust-test-linux-Linux-x64-55590f80-3e381a89"), "v0-rust-test-linux-Linux-x64");
  assert.equal(jobOf("v0-rust-other-Windows_NT-x64-4e92d04a-cefbf11c"), "v0-rust-other-Windows_NT-x64");
  assert.equal(jobOf("v0-rust-other-Darwin-arm64-8c98addd-2f932303"), "v0-rust-other-Darwin-arm64");
});

test("a key that is not rust-cache's has no job", () => {
  assert.equal(jobOf("node-cache-Linux-x64-npm-39d4bfc726d507210ce06813018e1c02350ff47334c80ed1cabce1ca227480ce"), null);
  assert.equal(jobOf("v0-rust-test-linux"), null);
  assert.equal(jobOf("v0-rust-test-linux-Linux-x64-55590f80"), null);
});

test("of each job's caches on main, all but the newest are deleted", () => {
  const old = [
    cache("v0-rust-test-linux-Linux-x64-55590f80-2f932303", "2026-12-20T02:13:09Z"),
    cache("v0-rust-clippy-linux-Linux-x64-55590f80-2f932303", "2026-12-20T02:09:37Z"),
    cache("v0-rust-other-Darwin-arm64-8c98addd-2f932303", "2026-12-20T02:14:16Z"),
    cache("v0-rust-other-Windows_NT-x64-4e92d04a-284106df", "2026-12-20T02:22:24Z"),
  ];
  const newest = [
    cache("v0-rust-test-linux-Linux-x64-55590f80-3e381a89", "2026-12-20T11:27:57Z"),
    cache("v0-rust-clippy-linux-Linux-x64-55590f80-3e381a89", "2026-12-20T11:23:52Z"),
    cache("v0-rust-other-Darwin-arm64-8c98addd-3e381a89", "2026-12-20T11:24:19Z"),
    cache("v0-rust-other-Windows_NT-x64-4e92d04a-cefbf11c", "2026-12-20T11:32:53Z"),
  ];
  // The API lists the caches by when they were last read, not by when they were made.
  assert.deepEqual(ids(staleCaches([newest[0], old[1], newest[2], old[0], newest[3], old[3], newest[1], old[2]])), ids(old));
});

test("a job's older caches go even when the toolchain changed their first hash", () => {
  const older = cache("v0-rust-test-linux-Linux-x64-11111111-2f932303", "2026-12-19T02:00:00Z");
  const old = cache("v0-rust-test-linux-Linux-x64-55590f80-2f932303", "2026-12-20T02:00:00Z");
  const newest = cache("v0-rust-test-linux-Linux-x64-55590f80-3e381a89", "2026-12-20T11:00:00Z");
  assert.deepEqual(ids(staleCaches([newest, older, old])), ids([older, old]));
});

test("a job with one cache keeps it", () => {
  assert.deepEqual(staleCaches([cache("v0-rust-other-Darwin-arm64-8c98addd-3e381a89", "2026-12-20T11:24:19Z")]), []);
  assert.deepEqual(staleCaches([]), []);
});

test("the caches of another ref, and those that are not rust-cache's, are kept", () => {
  const kept = [
    cache("v0-rust-test-linux-Linux-x64-55590f80-2f932303", "2026-12-19T02:00:00Z", "refs/pull/600/merge"),
    cache("v0-rust-test-linux-Linux-x64-55590f80-1f932303", "2026-12-18T02:00:00Z", "refs/heads/feat/614-ci-cache-cleanup"),
    cache("node-cache-Linux-x64-npm-39d4bfc726d507210ce06813018e1c02350ff47334c80ed1cabce1ca227480ce", "2026-12-09T01:04:58Z"),
    cache("node-cache-Linux-x64-npm-0000000000000000000000000000000000000000000000000000000000000000", "2026-12-08T01:04:58Z"),
  ];
  const newest = cache("v0-rust-test-linux-Linux-x64-55590f80-3e381a89", "2026-12-20T11:00:00Z");
  assert.deepEqual(staleCaches([...kept, newest]), []);
});

test("of two caches made at the same time, the later one (the higher id) is kept", () => {
  const first = cache("v0-rust-clippy-linux-Linux-x64-55590f80-2f932303", "2026-12-20T11:00:00Z");
  const second = cache("v0-rust-clippy-linux-Linux-x64-55590f80-3e381a89", "2026-12-20T11:00:00Z");
  assert.deepEqual(ids(staleCaches([second, first])), ids([first]));
});
