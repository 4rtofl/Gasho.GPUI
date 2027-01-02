// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test, type TestContext } from "node:test";
import { type CacheLike, type Env, handle, route, stableVersion } from "../src/install.ts";

const RELEASES = "https://github.com/4rtofl/Gasho.GPUI/releases";
const STABLE = "https://raw.githubusercontent.com/4rtofl/Gasho.Epic/main/stable.json";
const PACKAGES = "https://raw.githubusercontent.com/4rtofl/Gasho.GPUI/packages/repository.json";
const env: Env = { RELEASES, STABLE, PACKAGES };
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

// 4rtofl/Gasho.GPUI#1275: an app installed by the MSI gets the next one here.
test("the MSI of Gasho Canary is routed, and of Gasho there is none", () => {
	const msi = "gasho-canary-windows-x64.msi";
	assert.deepEqual(route(`/gpui/1.107.0/${msi}`, RELEASES), { kind: "redirect", url: `${RELEASES}/download/gpui-v1.107.0/${msi}` });
	assert.equal(route(`/gpui/1.107.100/${msi}`, RELEASES), null);
	assert.equal(route("/gpui/1.107.0/gasho-windows-x64.msi", RELEASES), null);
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
		"/gpui/stable",
		"/gpui/stable/",
		"/gpui/stable/manifest.json",
		"/gpui/stable/gasho-gpui-linux-x64.tar.gz",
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
	const res = await handle(get("/gpui/1.0.0/gasho-gpui-windows-x64.zip"), { RELEASES: `${RELEASES}/`, STABLE });
	assert.equal(res.headers.get("Location"), `${RELEASES}/download/gpui-v1.0.0/gasho-gpui-windows-x64.zip`);
});

// ---- Gasho (Stable), Gasho.Epic#1017 ----

/** stable.json naming gpui 1.122.300, and the manifests of that release and of the latest (Gasho Canary, 1.123.0). */
function stableGitHub(stable: string | number = '{"epic":"abc","daemon":"1.42.0","hub":"1.42.0","web":"1.42.0","gpui":"1.122.300"}') {
	return github({
		[STABLE]: stable,
		[`${RELEASES}/download/gpui-stable-v1.122.300/manifest.json`]: '{"version":"1.122.300"}',
		[`${RELEASES}/latest/download/manifest.json`]: '{"version":"1.123.0"}',
	});
}

test("/gpui/stable/latest.json is the manifest.json of the version stable.json names", async () => {
	assert.deepEqual(route("/gpui/stable/latest.json", RELEASES), { kind: "stable" });
	const gh = stableGitHub();
	const c = memoryCache();
	const deps = { fetcher: gh.fetcher, cache: c.cache, waitUntil: c.waitUntil };
	const res = await handle(get("/gpui/stable/latest.json"), env, deps);
	await c.settled();
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Content-Type"), "application/json");
	assert.equal(res.headers.get("Cache-Control"), "public, max-age=300");
	assert.equal(await res.text(), '{"version":"1.122.300"}');
	assert.deepEqual(gh.urls, [STABLE, `${RELEASES}/download/gpui-stable-v1.122.300/manifest.json`]);
	// Kept like the rest: neither stable.json nor the manifest is asked for again.
	assert.equal(await (await handle(get("/gpui/stable/latest.json"), env, deps)).text(), '{"version":"1.122.300"}');
	assert.equal(gh.urls.length, 2);
});

test("/gpui/latest.json stays the latest release, without reading stable.json", async () => {
	const gh = stableGitHub();
	const res = await handle(get("/gpui/latest.json"), env, { fetcher: gh.fetcher });
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Content-Type"), "application/json");
	assert.equal(res.headers.get("Cache-Control"), "public, max-age=300");
	assert.equal(await res.text(), '{"version":"1.123.0"}');
	assert.deepEqual(gh.urls, [`${RELEASES}/latest/download/manifest.json`]);
});

test("a version whose z is 100 or more is taken from gpui-stable-v, any other from gpui-v", async () => {
	for (const [version, tag] of [
		["1.122.0", "gpui-v1.122.0"],
		["1.122.3", "gpui-v1.122.3"],
		["1.122.99", "gpui-v1.122.99"],
		["100.100.99", "gpui-v100.100.99"],
		["1.122.100", "gpui-stable-v1.122.100"],
		["1.122.400", "gpui-stable-v1.122.400"],
		["1.122.401", "gpui-stable-v1.122.401"],
		["1.0.123456789", "gpui-stable-v1.0.123456789"],
	]) {
		assert.deepEqual(route(`/gpui/${version}/manifest.json`, RELEASES), { kind: "fetch", url: `${RELEASES}/download/${tag}/manifest.json`, type: "application/json" });
		for (const file of ARCHIVES) {
			const res = await handle(get(`/gpui/${version}/${file}`), env, { fetcher: github().fetcher });
			assert.equal(res.status, 302, version);
			assert.equal(res.headers.get("Location"), `${RELEASES}/download/${tag}/${file}`);
		}
	}
});

test("stable.json's gpui: a version of Stable (z of 100 or more), none (undefined), or not one (null)", () => {
	assert.equal(stableVersion('{"epic":"abc","daemon":"1.2.3","gpui":"1.122.300"}'), "1.122.300");
	for (const text of ["{}", '{"epic":"abc","daemon":"1.42.0","hub":"1.42.0","web":"1.42.0"}']) {
		assert.equal(stableVersion(text), undefined, text);
	}
	for (const text of ["", "<html>", "null", "[]", '"1.122.300"', '{"gpui":null}', '{"gpui":""}', '{"gpui":"v1.122.300"}', '{"gpui":"1.122"}', '{"gpui":122}', '{"gpui":"1.122.300/../x"}', '{"gpui":"1.122.3"}', '{"gpui":"1.122.99"}']) {
		assert.equal(stableVersion(text), null, text);
	}
});

test("while stable.json has no gpui, or is not there, /gpui/stable/latest.json is 404 for a minute", async () => {
	for (const stable of ['{"epic":"abc","daemon":"1.42.0","hub":"1.42.0","web":"1.42.0"}', 404]) {
		const gh = stableGitHub(stable);
		const c = memoryCache();
		const res = await handle(get("/gpui/stable/latest.json"), env, { fetcher: gh.fetcher, cache: c.cache, waitUntil: c.waitUntil });
		await c.settled();
		assert.equal(res.status, 404);
		assert.equal(res.headers.get("Cache-Control"), "public, max-age=60");
		assert.deepEqual(gh.urls, [STABLE]);
		assert.equal(c.entries.size, 1);
	}
});

/** Checks that the answer is a 502 which leads nowhere else and which nothing keeps, and that why was logged. */
function assertNoStable({ res, logs, cached }: Awaited<ReturnType<typeof ask>>, what: string) {
	assert.equal(res.status, 502, what);
	assert.equal(res.headers.get("Location"), null, what);
	assert.equal(res.headers.get("Cache-Control"), "no-store", what);
	assert.equal(cached, 0, what);
	assert.equal(logs.length, 1, what);
}

test("a stable.json that cannot be read, or whose gpui is not a version of Stable, is 502, not cached, and never a redirect to it", async () => {
	const cases: [string, typeof fetch][] = [
		["unreadable", stableGitHub(503).fetcher],
		["unreachable", unreachable],
		["not JSON", stableGitHub("<html>").fetcher],
		["not an object", stableGitHub("[]").fetcher],
		["not a version", stableGitHub('{"gpui":"latest"}').fetcher],
		["a version of Gasho Canary", stableGitHub('{"gpui":"1.122.3"}').fetcher],
		["not a string", stableGitHub('{"gpui":null}').fetcher],
	];
	for (const [what, fetcher] of cases) assertNoStable(await ask("/gpui/stable/latest.json", fetcher), what);
});

test("stable.json is waited for 5 seconds, for the answer and for the whole of it: then the same 502", async (t) => {
	const waits = noWaiting(t);
	for (const part of ["answer", "file"] as const) assertNoStable(await ask("/gpui/stable/latest.json", stalledGitHub(part)), part);
	assert.deepEqual(waits, [5000, 5000]);
});

test("when GitHub fails after stable.json is read, it is a 302 to the manifest.json of that Stable release", async (t) => {
	const url = `${RELEASES}/download/gpui-stable-v1.122.300/manifest.json`;
	const stable = '{"gpui":"1.122.300"}';
	const down = (async (u: string) => (u === STABLE ? new Response(stable) : unreachable(u))) as typeof fetch;
	for (const fetcher of [github({ [STABLE]: stable, [url]: 503 }).fetcher, down]) assertSentToGitHub(await ask("/gpui/stable/latest.json", fetcher), url, "failing");
	noWaiting(t);
	for (const part of ["answer", "file"] as const) assertSentToGitHub(await ask("/gpui/stable/latest.json", stalledGitHub(part, { [STABLE]: stable })), url, part);
});

test("stable.json naming a version without a release is 404", async () => {
	const res = await handle(get("/gpui/stable/latest.json"), env, { fetcher: stableGitHub('{"gpui":"9.9.900"}').fetcher });
	assert.equal(res.status, 404);
});

test("stable.json is read without a token", async () => {
	let init: RequestInit | undefined;
	await handle(get("/gpui/stable/latest.json"), env, {
		fetcher: (async (url: string, i: RequestInit) => {
			if (url === STABLE) init = i;
			return new Response(url === STABLE ? '{"gpui":"1.0.100"}' : "{}");
		}) as typeof fetch,
	});
	const headers = init?.headers as Record<string, string>;
	assert.ok(headers["User-Agent"]);
	assert.equal(headers.Authorization, undefined);
});

/** A file of infra/install, as text. CI runs these tests without npm install, so cloudflare.config.ts (which imports cf/config) is read, not imported. */
const read = (path: string) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

test("cloudflare.config.ts keeps the name, route, zone, variables, workersDev, observability and compatibility date that wrangler.jsonc had", () => {
	const config = read("cloudflare.config.ts").replace(/^\s*\/\/.*$/gm, "").replace(/\s+/g, " ");
	for (const setting of [
		'name: "gasho-gpui-install"',
		'entrypoint: "src/index.ts"',
		'compatibilityDate: "2026-11-01"',
		"workersDev: false",
		"observability: { enabled: true, }",
		'triggers: [ triggers.fetch({ pattern: "gasho.4rtofl.org/gpui/*", zone: "4rtofl.org", }), ]',
		`env: { RELEASES: bindings.text("${RELEASES}"), STABLE: bindings.text("${STABLE}"), PACKAGES: bindings.text("${PACKAGES}"), }`,
	]) {
		assert.ok(config.includes(setting), setting);
	}
});

test("wrangler.jsonc is gone, and the scripts of package.json call cf", () => {
	assert.equal(existsSync(new URL("../wrangler.jsonc", import.meta.url)), false);
	const { scripts } = JSON.parse(read("package.json"));
	assert.equal(scripts.dev, "cf dev");
	assert.equal(scripts.deploy, "cf deploy");
	assert.equal(scripts.tail, "cf observability tail --worker gasho-gpui-install");
});

test("the README tells of no wrangler command or wrangler.jsonc", () => {
	const readme = read("README.md");
	assert.doesNotMatch(readme, /wrangler (login|deploy|dev|tail)|npx wrangler|wrangler\.jsonc/);
	for (const command of ["npx cf auth login", "npx cf deploy", "npx cf dev", "npx cf observability tail --worker gasho-gpui-install"]) {
		assert.ok(readme.includes(command), command);
	}
});
