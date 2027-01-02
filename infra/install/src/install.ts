// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Answers https://gasho.4rtofl.org/gpui/ with the releases of gasho-gpui, which live in the GitHub Releases of
// 4rtofl/Gasho.GPUI: Gasho Canary under the tag gpui-v<version> (release.yml, Gasho.Epic#232), Gasho (Stable) under
// gpui-stable-v<version> (Gasho.Epic#1017). The installer is only told the URLs here, so the files can move by changing
// this Worker alone:
//
//   /gpui/latest.json                         manifest.json of the latest release (Gasho Canary)
//   /gpui/stable/latest.json                  manifest.json of the release stable.json names (Gasho)
//   /gpui/<version>/manifest.json             manifest.json of the release of the version (pre-releases too)
//   /gpui/<version>/gasho-gpui-<platform>.*   302 to the file on GitHub (the archives do not pass through here)
//   /gpui/<version>/gasho-canary-*            302 to a package of Gasho Canary (Gasho.Epic#2168): its .dmg, its AppImage,
//                                             the archive Homebrew unpacks on Linux, and its MSI
//   /gpui/latest/gasho-canary-*               302 to the same of the latest release
//   /gpui/apt/, rpm/, arch/, gasho.asc, …     the repositories of apt, dnf and pacman (repository.ts)
//
// The JSON is fetched from GitHub and answered with 200, kept for a few minutes in Cloudflare's cache. Anything else is
// 404, and so is what GitHub has not got: the latest release while there are only pre-releases (GitHub's
// releases/latest leaves them out), or a version not published. No token: the repository is public.
//
// When GitHub fails, cannot be reached, or has not sent the file within 5 seconds, it is a 302 to the same file on
// GitHub (not cached): the one asking may well reach GitHub when this Worker does not (Gasho.Epic#1526).
//
// A Stable version has the z of the Canary it was cut from, plus 1, times 100 (1.122.0 -> 1.122.100, and 1.122.101 for
// a fix to it): 100 or more, while that of a Canary version is less, so the version alone tells the tag.
//
// stable.json is the main branch's of 4rtofl/Gasho.Epic, read without a token (that repository is public too):
// {"epic": "<commit>", …, "gpui": "x.y.z"}. People make a release the Stable one by writing its version there. While it
// has no gpui, or is not there (404), /gpui/stable/latest.json is 404; when it cannot be read within 5 seconds, or its
// gpui is not a version of Stable, it is 502 (not cached): never a redirect to stable.json, which is no manifest.json,
// nor Gasho Canary answered as Gasho. Once the version is known, its manifest.json is answered like the other files, a
// 302 to it included.

import { fromRepository, repositoryRoute } from "./repository.ts";

/** The versions: x.y.z, the way scripts/release.ts makes them. */
export const VERSION_RE = /^\d{1,9}\.\d{1,9}\.\d{1,9}$/;
/** The least z of a Stable version. */
const STABLE_Z = 100;
/** The archives of a release (scripts/pack.ts): a tarball for macOS and Linux, a zip for macOS's app and for Windows. */
export const ARCHIVES = ["gasho-gpui-darwin-arm64.tar.gz", "gasho-gpui-darwin-arm64.zip", "gasho-gpui-linux-x64.tar.gz", "gasho-gpui-windows-x64.zip"];

/** How long an answer from GitHub is kept, in seconds: a file, and the 404 of one that is not there (yet). */
export const FOUND_TTL = 300;
export const MISSING_TTL = 60;
/** How long GitHub is waited for, until the whole file is here, in milliseconds. */
const TIMEOUT_MS = 5_000;

/** The packages of a release whose name is the same in every version (scripts/app.ts, packageFiles). */
export const PACKAGES = ["gasho-canary-darwin-arm64.dmg", "gasho-canary-linux-x64.AppImage", "gasho-canary-linux-x64.tar.gz", "gasho-canary-windows-x64.msi"];

export const TEXT = "text/plain; charset=utf-8";
export const JSON_TYPE = "application/json";

export interface Env {
	/** The Releases of the repository, e.g. https://github.com/4rtofl/Gasho.GPUI/releases (env in cloudflare.config.ts). */
	RELEASES: string;
	/** Gasho.Epic's stable.json, e.g. https://raw.githubusercontent.com/4rtofl/Gasho.Epic/main/stable.json. */
	STABLE: string;
	/** repository.json, e.g. https://raw.githubusercontent.com/4rtofl/Gasho.GPUI/packages/repository.json. */
	PACKAGES: string;
}

/** What a path is answered with: a file fetched from GitHub, a redirect to one, or the manifest.json of the Stable release. */
export type Route = { kind: "fetch"; url: string; type: string } | { kind: "redirect"; url: string } | { kind: "stable" } | { kind: "index"; file: string };

/** Whether the version (x.y.z) is one of Gasho (Stable), not of Gasho Canary. */
function isStable(version: string): boolean {
	return Number(version.split(".")[2]) >= STABLE_Z;
}

/** Where the files of the release of the version are. */
export function releaseFiles(version: string, releases: string): string {
	return `${releases}/download/${isStable(version) ? "gpui-stable-v" : "gpui-v"}${version}`;
}

/** The route of the path, or null for one this Worker does not answer (404). */
export function route(pathname: string, releases: string): Route | null {
	if (pathname === "/gpui/latest.json") return { kind: "fetch", url: `${releases}/latest/download/manifest.json`, type: JSON_TYPE };
	if (pathname === "/gpui/stable/latest.json") return { kind: "stable" };
	const ofRepository = repositoryRoute(pathname, releases);
	if (ofRepository) return ofRepository;
	const latest = /^\/gpui\/latest\/([^/]+)$/.exec(pathname)?.[1];
	if (latest !== undefined) return PACKAGES.includes(latest) ? { kind: "redirect", url: `${releases}/latest/download/${latest}` } : null;
	const m = /^\/gpui\/([^/]+)\/([^/]+)$/.exec(pathname);
	if (!m || !VERSION_RE.test(m[1]!)) return null;
	const [, version, file] = m as unknown as [string, string, string];
	const at = releaseFiles(version, releases);
	if (file === "manifest.json") return { kind: "fetch", url: `${at}/manifest.json`, type: JSON_TYPE };
	if (ARCHIVES.includes(file) || (PACKAGES.includes(file) && !isStable(version))) return { kind: "redirect", url: `${at}/${file}` };
	return null;
}

/** The part of Cloudflare's Cache (caches.default) used here. */
export interface CacheLike {
	match(key: Request): Promise<Response | undefined>;
	put(key: Request, response: Response): Promise<void>;
}

export interface Deps {
	fetcher?: typeof fetch;
	cache?: CacheLike;
	/** Lets the cache be written after the answer is sent (ctx.waitUntil). */
	waitUntil?: (p: Promise<unknown>) => void;
}

function cacheControl(seconds: number): string {
	return `public, max-age=${seconds}`;
}

function notFound(seconds = MISSING_TTL): Response {
	return new Response("Not Found\n", { status: 404, headers: { "Content-Type": TEXT, "Cache-Control": cacheControl(seconds) } });
}

function badGateway(): Response {
	return new Response("Bad Gateway\n", { status: 502, headers: { "Content-Type": TEXT, "Cache-Control": "no-store" } });
}

/** The version of Stable a stable.json names: undefined when it has no gpui, null when it is broken or gpui is no such version. */
export function stableVersion(text: string): string | undefined | null {
	let v: unknown;
	try {
		v = JSON.parse(text);
	} catch {
		return null;
	}
	if (v === null || typeof v !== "object" || Array.isArray(v)) return null;
	const { gpui } = v as Record<string, unknown>;
	if (gpui === undefined) return undefined;
	return typeof gpui === "string" && VERSION_RE.test(gpui) && isStable(gpui) ? gpui : null;
}

/** Answers /gpui/stable/latest.json: reads stable.json, then the manifest.json of the release it names. */
async function fromStable(env: Env, releases: string, fetcher: typeof fetch, log: (s: string) => void): Promise<Response> {
	let text: string;
	try {
		const res = await fetcher(env.STABLE, { headers: { "User-Agent": "gasho-gpui-install" }, redirect: "follow", signal: AbortSignal.timeout(TIMEOUT_MS) });
		if (res.status !== 200) {
			await res.body?.cancel();
			if (res.status === 404) return notFound();
			log(`GET ${env.STABLE}: HTTP ${res.status}`);
			return badGateway();
		}
		text = await res.text();
	} catch (e) {
		log(`GET ${env.STABLE} failed: ${e instanceof Error ? e.message : String(e)}`);
		return badGateway();
	}
	const version = stableVersion(text);
	if (version === undefined) return notFound();
	if (version === null) {
		log(`${env.STABLE} names no version of Gasho (Stable) in gpui`);
		return badGateway();
	}
	return fromGitHub({ kind: "fetch", url: `${releaseFiles(version, releases)}/manifest.json`, type: JSON_TYPE }, fetcher, log);
}

/** Fetches the file from GitHub (which redirects to its storage): 200 with it, 404 when GitHub has none, a 302 to it otherwise. */
async function fromGitHub(r: Extract<Route, { kind: "fetch" }>, fetcher: typeof fetch, log: (s: string) => void): Promise<Response> {
	try {
		const res = await fetcher(r.url, { headers: { "User-Agent": "gasho-gpui-install" }, redirect: "follow", signal: AbortSignal.timeout(TIMEOUT_MS) });
		if (res.status === 200) {
			const body = await res.arrayBuffer();
			return new Response(body, {
				status: 200,
				headers: { "Content-Type": r.type, "Cache-Control": cacheControl(FOUND_TTL), "X-Content-Type-Options": "nosniff" },
			});
		}
		await res.body?.cancel();
		if (res.status === 404) return notFound();
		log(`GET ${r.url}: HTTP ${res.status}`);
	} catch (e) {
		log(`GET ${r.url} failed: ${e instanceof Error ? e.message : String(e)}`);
	}
	return new Response(null, { status: 302, headers: { Location: r.url, "Cache-Control": "no-store" } });
}

/** Answers a request to the Worker. */
export async function handle(request: Request, env: Env, deps: Deps = {}, log: (s: string) => void = console.log): Promise<Response> {
	const { fetcher = fetch, cache, waitUntil = () => undefined } = deps;
	if (request.method !== "GET" && request.method !== "HEAD") {
		return new Response("Method Not Allowed\n", { status: 405, headers: { Allow: "GET, HEAD", "Content-Type": TEXT } });
	}
	const url = new URL(request.url);
	const releases = env.RELEASES.replace(/\/+$/, "");
	const r = route(url.pathname, releases);
	let res: Response;
	if (r === null) {
		res = notFound(FOUND_TTL);
	} else if (r.kind === "index") {
		res = await fromRepository(r.file, env.PACKAGES, { fetcher, cache, waitUntil }, log);
	} else if (r.kind === "redirect") {
		res = new Response(null, { status: 302, headers: { Location: r.url, "Cache-Control": cacheControl(FOUND_TTL) } });
	} else {
		// The query is left out of the key, so that it cannot make every request go to GitHub.
		const key = new Request(`${url.origin}${url.pathname}`);
		const hit = await cache?.match(key);
		if (hit) {
			res = hit;
		} else {
			res = r.kind === "stable" ? await fromStable(env, releases, fetcher, log) : await fromGitHub(r, fetcher, log);
			if (cache && (res.status === 200 || res.status === 404)) waitUntil(cache.put(key, res.clone()));
		}
	}
	if (request.method === "HEAD") return new Response(null, { status: res.status, headers: res.headers });
	return res;
}
