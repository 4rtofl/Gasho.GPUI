// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The repositories of apt, dnf and pacman, and the packages by name (4rtofl/Gasho.GPUI#1271). What was answered before is
// checked by install.test.ts, as it was. scripts/check-repository.ts has the package managers themselves ask this Worker.
import assert from "node:assert/strict";
import { test } from "node:test";
import { type CacheLike, type Env, handle, route } from "../src/install.ts";

const RELEASES = "https://github.com/4rtofl/Gasho.GPUI/releases";
const PACKAGES = "https://raw.githubusercontent.com/4rtofl/Gasho.GPUI/packages/repository.json";
const env: Env = { RELEASES, STABLE: "https://stable", PACKAGES };
const b64 = (s: string) => Buffer.from(s).toString("base64");
const repository = (version: string) => JSON.stringify({ versions: {}, casks: {}, files: { "apt/dists/gasho/InRelease": b64(`signed ${version}`), "arch/x86_64/gasho.db": b64(`db ${version}\u00e9`), "gasho.asc": b64("key"), "packages/gasho-canary.json": b64(`{"version":"${version}","platforms":{}}`) } });

/** The Worker with a GitHub that answers `answers.now`, and Cloudflare's cache, from which `forget` drops what is for minutes. */
function worker(now: string | number | Error) {
	const answers = { now, asked: 0 };
	const entries = new Map<string, Response>();
	const cache: CacheLike = { match: async (key) => entries.get(key.url)?.clone(), put: async (key, res) => void entries.set(key.url, res) };
	const fetcher = (async () => {
		answers.asked++;
		if (answers.now instanceof Error) throw answers.now;
		return typeof answers.now === "number" ? new Response("x", { status: answers.now }) : new Response(answers.now);
	}) as typeof fetch;
	const get = async (path: string, method = "GET") => {
		const res = await handle(new Request(`https://gasho.4rtofl.org/gpui/${path}`, { method }), env, { fetcher, cache, waitUntil: () => undefined }, () => undefined);
		return { status: res.status, type: res.headers.get("content-type"), cached: res.headers.get("cache-control"), text: await res.text() };
	};
	return { answers, get, forget: () => entries.delete(PACKAGES) };
}

test("an index, the key and the version that is out are answered from repository.json, read once for all of them", async () => {
	const { get, answers } = worker(repository("1.0.9"));
	assert.deepEqual(await get("apt/dists/gasho/InRelease"), { status: 200, type: "text/plain; charset=utf-8", cached: "public, max-age=60", text: "signed 1.0.9" });
	assert.equal((await get("arch/x86_64/gasho.db")).text, "db 1.0.9\u00e9");
	assert.equal((await get("gasho.asc")).text, "key");
	assert.deepEqual(JSON.parse((await get("packages/gasho-canary.json")).text), { version: "1.0.9", platforms: {} });
	assert.deepEqual([(await get("gasho.asc", "HEAD")).text, (await get("gasho.asc", "POST")).status], ["", 405]);
	assert.equal((await get("apt/dists/gasho/Release")).status, 404);
	assert.equal(answers.asked, 1);
});

// 6: what was published stays.
test("while GitHub fails, the repository that could be read last is answered", async () => {
	const { get, answers, forget } = worker(repository("1.0.9"));
	await get("gasho.asc");
	for (const failure of [500, 404, new Error("network down"), "<html>", '{"files":[]}']) {
		answers.now = failure;
		forget();
		assert.equal((await get("apt/dists/gasho/InRelease")).text, "signed 1.0.9", String(failure));
	}
	answers.now = repository("1.0.10");
	forget();
	assert.equal((await get("apt/dists/gasho/InRelease")).text, "signed 1.0.10");
});

test("before anything is published it is 404, and what cannot be read is 502, which is not kept", async () => {
	assert.equal((await worker(404).get("gasho.asc")).status, 404);
	const { get, answers } = worker(500);
	assert.deepEqual([(await get("gasho.asc")).status, (await get("gasho.asc")).cached], [502, "no-store"]);
	answers.now = repository("1.0.9");
	assert.equal((await get("gasho.asc")).status, 200);
});

test("a package is a redirect to the release its name tells, and what signing made to that version's own", () => {
	const at = (path: string) => {
		const r = route(`/gpui/${path}`, RELEASES);
		return r?.kind === "redirect" ? r.url.slice(`${RELEASES}/`.length) : r;
	};
	assert.equal(at("apt/pool/gasho-canary_1.187.0_amd64.deb"), "download/gpui-v1.187.0/gasho-canary_1.187.0_amd64.deb");
	assert.equal(at("rpm/packages/gasho-canary-1.187.0-1.x86_64.rpm"), "download/gpui-packages-v1.187.0/gasho-canary-1.187.0-1.x86_64.rpm");
	const zst = "gasho-canary-1.187.0-1-x86_64.pkg.tar.zst";
	assert.equal(at(`arch/x86_64/${zst}`), `download/gpui-v1.187.0/${zst}`);
	assert.equal(at(`arch/x86_64/${zst}.sig`), `download/gpui-packages-v1.187.0/${zst}.sig`);
	// Gasho (Stable), once it has packages.
	assert.equal(at("apt/pool/gasho_1.187.100_amd64.deb"), "download/gpui-stable-v1.187.100/gasho_1.187.100_amd64.deb");
	for (const file of ["gasho-canary-darwin-arm64.dmg", "gasho-canary-linux-x64.AppImage", "gasho-canary-linux-x64.tar.gz"]) {
		assert.equal(at(`1.187.0/${file}`), `download/gpui-v1.187.0/${file}`);
		assert.equal(at(`latest/${file}`), `latest/download/${file}`);
		assert.equal(at(`1.187.100/${file}`), null, "Stable has none");
	}
	for (const path of ["apt/pool/other_1.0.0_amd64.deb", "apt/pool/gasho-canary_latest_amd64.deb", "rpm/packages/x.rpm", "latest/manifest.json", "latest/gasho-gpui-linux-x64.tar.gz", "repository.json", "apt/", "casks/gasho-canary"]) assert.equal(at(path), null, path);
});
