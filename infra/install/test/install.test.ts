// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

import assert from "node:assert/strict";
import { test, type TestContext } from "node:test";
import { type CacheLike, type Env, handle, route } from "../src/install.ts";

const RELEASES = "https://github.com/4rtofl/Gasho.GPUI/releases";
const env: Env = { RELEASES };
const BASE = "https://gasho.4rtofl.org";
const ARCHIVES = ["gasho-gpui-darwin-arm64.tar.gz", "gasho-gpui-darwin-arm64.zip", "gasho-gpui-linux-x64.tar.gz", "gasho-gpui-windows-x64.zip"];

/** Answers GitHub's URLs from the files given (404 for the rest), and records the URLs fetched. */
function github(files: Record<string, string | number> = {}) {
	const urls: string[] = [];
	const fetcher = (async (url: string) => {
		urls.push(url);
		const f = files[url];
		if (typeof f === "number") return new Response("error", { status: f });
		return f === undefined ? new Response("Not Found", { status: 404 }) : new Response(f, { status: 200, headers: { "Content-Type": "application/octet-stream" } });
	}) as typeof fetch;
	return { urls, fetcher };
}

/** A cache kept in a map, with the writes waited for by waitUntil. */
function memoryCache() {
	const entries = new Map<string, Response>();
	const pending: Promise<unknown>[] = [];
	const cache: CacheLike = {
		async match(key) {
			return entries.get(key.url)?.clone();
		},
		async put(key, res) {
			entries.set(key.url, res);
		},
	};
	return { entries, cache, waitUntil: (p: Promise<unknown>) => pending.push(p), settled: () => Promise.all(pending) };
}

function get(path: string, method = "GET"): Request {
	return new Request(`${BASE}${path}`, { method });
}

/** A GitHub that cannot be reached. */
const unreachable = (async () => {
	throw new Error("network down");
}) as typeof fetch;

/** Answers GitHub's URLs from the files given; the rest stop before the answer, or in the middle of the file, until the signal. */
function stalledGitHub(part: "answer" | "file", files: Record<string, string> = {}) {
	return (async (url: string, init: RequestInit) => {
		if (files[url] !== undefined) return new Response(files[url]);
		const givenUp = new Promise<never>((_, reject) => init.signal!.addEventListener("abort", () => reject(init.signal!.reason)));
		if (part === "answer") return givenUp;
		return new Response(new ReadableStream({ start: (c) => c.enqueue(new TextEncoder().encode("{")), pull: () => givenUp }));
	}) as typeof fetch;
}

/** Lets the time GitHub is waited for run out at once, and records how long it was to be. */
function noWaiting(t: TestContext): number[] {
	const waits: number[] = [];
	t.mock.method(AbortSignal, "timeout", (ms: number) => {
		waits.push(ms);
		const c = new AbortController();
		setTimeout(() => c.abort(new DOMException("The operation was aborted due to timeout", "TimeoutError")));
		return c.signal;
	});
	return waits;
}

/** Asks for the path with an empty cache, and gives what was logged and cached with the answer. */
async function ask(path: string, fetcher: typeof fetch) {
	const c = memoryCache();
	const logs: string[] = [];
	const deps = { fetcher, cache: c.cache, waitUntil: c.waitUntil };
	const res = await handle(get(path), env, deps, (s) => logs.push(s));
	await c.settled();
	return { res, logs, cached: c.entries.size, deps };
}

/** Checks that the answer is a 302 to the file on GitHub, which nothing keeps, and that why was logged. */
function assertSentToGitHub({ res, logs, cached }: Awaited<ReturnType<typeof ask>>, url: string, what: string) {
	assert.equal(res.status, 302, what);
	assert.equal(res.headers.get("Location"), url, what);
	assert.equal(res.headers.get("Cache-Control"), "no-store", what);
	assert.equal(cached, 0, what);
	assert.equal(logs.length, 1, what);
}

test("routes the paths of the table in the issue", () => {
	assert.deepEqual(route("/gpui/latest.json", RELEASES), { kind: "fetch", url: `${RELEASES}/latest/download/manifest.json`, type: "application/json" });
	assert.deepEqual(route("/gpui/1.107.0/manifest.json", RELEASES), { kind: "fetch", url: `${RELEASES}/download/gpui-v1.107.0/manifest.json`, type: "application/json" });
	for (const file of ARCHIVES) {
		assert.deepEqual(route(`/gpui/1.107.0/${file}`, RELEASES), { kind: "redirect", url: `${RELEASES}/download/gpui-v1.107.0/${file}` });
	}
	assert.deepEqual(route("/gpui/123456789.0.10/gasho-gpui-linux-x64.tar.gz", RELEASES), {
		kind: "redirect",
		url: `${RELEASES}/download/gpui-v123456789.0.10/gasho-gpui-linux-x64.tar.gz`,
	});
});

test("anything else is not routed", () => {
	for (const path of [
		"/",
		"/gpui",
		"/gpui/",
		"/gpui/latest",
		"/gpui/manifest.json",
		"/gpui/latest.json/",
		"/gpui/latest/manifest.json",
		"/gpui/install.sh",
		"/gpui/1.0.0/install.sh",
		"/gpui/1.0.0",
		"/gpui/1.0.0/",
		"/gpui/1.0.0/README.md",
		"/gpui/1.0.0/latest.json",
		"/gpui/1.0.0/gasho-gpui-linux-arm64.tar.gz",
		"/gpui/1.0.0/gasho-gpui-darwin-x64.tar.gz",
		"/gpui/1.0.0/gasho-gpui-windows-x64.tar.gz",
		"/gpui/1.0.0/gasho-gpui-linux-x64.zip",
		"/gpui/1.0.0/gasho-gpui-darwin-x64.zip",
		"/gpui/1.0.0/gasho-gpui-linux-x64.tar",
		"/gpui/1.0.0/manifest.json/x",
		"/gpui/1.0/manifest.json",
		"/gpui/1.0.0.0/manifest.json",
		"/gpui/v1.0.0/manifest.json",
		"/gpui/1.0.0-rc.1/manifest.json",
		"/gpui/1234567890.0.0/manifest.json",
		"/gpui/1.0.x/manifest.json",
		"/gpui/..%2F/manifest.json",
		"/gpui/1.0.0%2Fmanifest.json",
		"/gpui/1.0.0/gasho-hub-linux-x64.tar.gz",
		"/gpui/1.0.0/gasho-senju-linux-x64.tar.gz",
		"/gpui/stable/latest.json",
		"/gpui/stable/1.0.0/manifest.json",
		"/hub/latest.json",
		"/senju/latest.json",
	]) {
		assert.equal(route(path, RELEASES), null, path);
	}
});

test("the JSON is fetched from GitHub and answered as JSON", async () => {
	const gh = github({
		[`${RELEASES}/download/gpui-v1.106.0/manifest.json`]: '{"version":"1.106.0"}',
		[`${RELEASES}/latest/download/manifest.json`]: '{"version":"1.107.0"}',
	});
	for (const [path, body] of [
		["/gpui/1.106.0/manifest.json", '{"version":"1.106.0"}'],
		["/gpui/latest.json", '{"version":"1.107.0"}'],
	]) {
		const res = await handle(get(path!), env, { fetcher: gh.fetcher });
		assert.equal(res.status, 200, path);
		assert.equal(res.headers.get("Content-Type"), "application/json", path);
		assert.equal(res.headers.get("Cache-Control"), "public, max-age=300", path);
		assert.equal(await res.text(), body, path);
	}
	// Each was fetched once, and GitHub's own Content-Type (application/octet-stream) was not passed on.
	assert.equal(gh.urls.length, 2);
});

test("GitHub follows its redirects, with a User-Agent", async () => {
	let init: RequestInit | undefined;
	await handle(get("/gpui/1.0.0/manifest.json"), env, {
		fetcher: (async (_url: string, i: RequestInit) => {
			init = i;
			return new Response("{}");
		}) as typeof fetch,
	});
	assert.equal(init?.redirect, "follow");
	const headers = init?.headers as Record<string, string>;
	assert.ok(headers["User-Agent"]);
	assert.equal(headers.Authorization, undefined);
});

test("a file GitHub has not got is 404: the latest while there are only pre-releases, a version not published", async () => {
	const gh = github({ [`${RELEASES}/download/gpui-v1.0.0/manifest.json`]: "{}" });
	for (const path of ["/gpui/latest.json", "/gpui/9.9.9/manifest.json"]) {
		const res = await handle(get(path), env, { fetcher: gh.fetcher });
		assert.equal(res.status, 404, path);
		assert.equal(res.headers.get("Cache-Control"), "public, max-age=60", path);
	}
});

test("paths not routed are 404 without asking GitHub", async () => {
	const gh = github();
	for (const path of ["/gpui/", "/gpui/1.0/manifest.json", "/gpui/1.0.0/gasho-gpui-linux-arm64.tar.gz", "/gpui/install.sh"]) {
		const res = await handle(get(path), env, { fetcher: gh.fetcher });
		assert.equal(res.status, 404, path);
		assert.equal(res.headers.get("Cache-Control"), "public, max-age=300", path);
	}
	assert.deepEqual(gh.urls, []);
});

test("the archives are a 302 to GitHub's releases/download, without asking GitHub", async () => {
	const gh = github();
	for (const file of ARCHIVES) {
		const res = await handle(get(`/gpui/1.107.0/${file}`), env, { fetcher: gh.fetcher });
		assert.equal(res.status, 302, file);
		assert.equal(res.headers.get("Location"), `https://github.com/4rtofl/Gasho.GPUI/releases/download/gpui-v1.107.0/${file}`);
		assert.equal(res.headers.get("Cache-Control"), "public, max-age=300");
	}
	assert.deepEqual(gh.urls, []);
});

test("when GitHub fails, its files are a 302 to GitHub, not cached: the next request asks GitHub again", async () => {
	const files: [string, string][] = [
		["/gpui/latest.json", `${RELEASES}/latest/download/manifest.json`],
		["/gpui/1.0.0/manifest.json", `${RELEASES}/download/gpui-v1.0.0/manifest.json`],
	];
	for (const [path, url] of files) {
		for (const fetcher of [github({ [url]: 503 }).fetcher, unreachable]) {
			const asked = await ask(path, fetcher);
			assertSentToGitHub(asked, url, path);
			const next = await handle(get(path), env, { ...asked.deps, fetcher: github({ [url]: "back" }).fetcher });
			assert.equal(next.status, 200, path);
			assert.equal(await next.text(), "back", path);
		}
	}
});

test("GitHub is waited for 5 seconds, for its answer and for the whole file: then the same 302", async (t) => {
	const waits = noWaiting(t);
	for (const part of ["answer", "file"] as const) {
		assertSentToGitHub(await ask("/gpui/1.0.0/manifest.json", stalledGitHub(part)), `${RELEASES}/download/gpui-v1.0.0/manifest.json`, part);
	}
	assert.deepEqual(waits, [5000, 5000]);
});

test("found files and 404s from GitHub are cached by path, without the query", async () => {
	const gh = github({ [`${RELEASES}/download/gpui-v1.0.0/manifest.json`]: '{"version":"1.0.0"}' });
	const c = memoryCache();
	const deps = { fetcher: gh.fetcher, cache: c.cache, waitUntil: c.waitUntil };
	assert.equal((await handle(get("/gpui/1.0.0/manifest.json"), env, deps)).status, 200);
	assert.equal((await handle(get("/gpui/latest.json"), env, deps)).status, 404);
	await c.settled();
	assert.deepEqual([...c.entries.keys()].sort(), [`${BASE}/gpui/1.0.0/manifest.json`, `${BASE}/gpui/latest.json`]);
	assert.equal(gh.urls.length, 2);

	const again = await handle(get("/gpui/1.0.0/manifest.json?x=1"), env, deps);
	assert.equal(again.status, 200);
	assert.equal(again.headers.get("Content-Type"), "application/json");
	assert.equal(await again.text(), '{"version":"1.0.0"}');
	assert.equal((await handle(get("/gpui/latest.json"), env, deps)).status, 404);
	assert.equal(gh.urls.length, 2);
});

test("HEAD answers like GET without the body; other methods are 405", async () => {
	const gh = github({ [`${RELEASES}/download/gpui-v1.0.0/manifest.json`]: "{}" });
	const head = await handle(get("/gpui/1.0.0/manifest.json", "HEAD"), env, { fetcher: gh.fetcher });
	assert.equal(head.status, 200);
	assert.equal(head.headers.get("Content-Type"), "application/json");
	assert.equal(head.body, null);
	const redirect = await handle(get("/gpui/1.0.0/gasho-gpui-linux-x64.tar.gz", "HEAD"), env, { fetcher: gh.fetcher });
	assert.equal(redirect.status, 302);
	const post = await handle(get("/gpui/1.0.0/manifest.json", "POST"), env, { fetcher: gh.fetcher });
	assert.equal(post.status, 405);
	assert.equal(post.headers.get("Allow"), "GET, HEAD");
});

test("a trailing slash on RELEASES makes no difference", async () => {
	const res = await handle(get("/gpui/1.0.0/gasho-gpui-windows-x64.zip"), { RELEASES: `${RELEASES}/` });
	assert.equal(res.headers.get("Location"), `${RELEASES}/download/gpui-v1.0.0/gasho-gpui-windows-x64.zip`);
});
