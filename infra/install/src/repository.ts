// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The repositories of apt, dnf and pacman at https://gasho.4rtofl.org/gpui/ (4rtofl/Gasho.Epic#2168), which
// scripts/repository.ts makes and signs once a day:
//
//   /gpui/apt/dists/…, rpm/repodata/…, arch/x86_64/gasho.*   the signed indexes
//   /gpui/gasho.asc, gasho.repo, packages/<package>.json      the public key, what dnf reads, the version that is out
//   /gpui/apt/pool/<file>.deb, arch/x86_64/<file>.zst        302 to the file of the app's release on GitHub
//   /gpui/rpm/packages/<file>.rpm, arch/x86_64/<file>.sig    302 to the release gpui-packages-v<version>, which has what
//                                                            signing made
//
// The first two are in one file, repository.json on the branch packages, kept for a few minutes: the indexes sign for each
// other, and so all of them change at once. When it cannot be read, the last one that could is answered, for a week at
// most: what it names is still on GitHub. A package is told by its name alone, so that one an older index names is there.
//
// pacman asks for the .sig here too, beside where it asked for the package, though it was sent on to GitHub for that.
import { type CacheLike, FOUND_TTL, MISSING_TTL, releaseFiles, type Route, TEXT } from "./install.ts";

/** How long the last repository.json that could be read stands in for one that cannot, in seconds. */
const KEPT_TTL = 7 * 24 * 60 * 60;
const TIMEOUT_MS = 5_000;

const NAME = String.raw`gasho(?:-canary)?`;
const VERSION = String.raw`(\d{1,9}\.\d{1,9}\.\d{1,9})`;
const DEB = new RegExp(`^/gpui/apt/pool/(${NAME}_${VERSION}_amd64\\.deb)$`);
const RPM = new RegExp(`^/gpui/rpm/packages/(${NAME}-${VERSION}-1\\.x86_64\\.rpm)$`);
const PACMAN = new RegExp(`^/gpui/arch/x86_64/(${NAME}-${VERSION}-1-x86_64\\.pkg\\.tar\\.zst(\\.sig)?)$`);
const INDEX = /^\/gpui\/((?:apt\/dists|rpm\/repodata|arch\/x86_64|packages)\/[\w./-]+|gasho\.(?:asc|repo))$/;

/** The route of a path of the repositories, or undefined for another's. */
export function repositoryRoute(pathname: string, releases: string): Route | undefined {
	const deb = DEB.exec(pathname);
	if (deb) return { kind: "redirect", url: `${releaseFiles(deb[2]!, releases)}/${deb[1]}` };
	const signed = (version: string, file: string): Route => ({ kind: "redirect", url: `${releases}/download/gpui-packages-v${version}/${file}` });
	const rpm = RPM.exec(pathname);
	if (rpm) return signed(rpm[2]!, rpm[1]!);
	const pacman = PACMAN.exec(pathname);
	if (pacman) return pacman[3] ? signed(pacman[2]!, pacman[1]!) : { kind: "redirect", url: `${releaseFiles(pacman[2]!, releases)}/${pacman[1]}` };
	const index = INDEX.exec(pathname);
	return index ? { kind: "index", file: index[1]! } : undefined;
}

function typeOf(file: string): string {
	if (file.endsWith(".json")) return "application/json";
	if (file.endsWith(".xml")) return "application/xml";
	return /\.(gz|sig|db|files|zst)$/.test(file) ? "application/octet-stream" : TEXT;
}

interface Deps {
	fetcher: typeof fetch;
	cache?: CacheLike;
	waitUntil: (p: Promise<unknown>) => void;
}

/** The files of a repository.json, or null when it has not its form. */
function filesOf(text: string): Record<string, string> | null {
	try {
		const { files } = JSON.parse(text) as { files?: unknown };
		return files !== null && typeof files === "object" && !Array.isArray(files) ? (files as Record<string, string>) : null;
	} catch {
		return null;
	}
}

/** repository.json as it is now, or as it was last: undefined when neither is had, null when there is none yet. */
async function read(url: string, { fetcher, cache, waitUntil }: Deps, log: (s: string) => void): Promise<Record<string, string> | null | undefined> {
	const [now, last] = [new Request(url), new Request(`${url}?last`)];
	const hit = await cache?.match(now);
	if (hit) return hit.status === 404 ? null : filesOf(await hit.text());
	const keep = (key: Request, text: string, status: number, seconds: number) => cache && waitUntil(cache.put(key, new Response(text, { status, headers: { "Cache-Control": `public, max-age=${seconds}` } })));
	try {
		const res = await fetcher(url, { headers: { "User-Agent": "gasho-gpui-install" }, redirect: "follow", signal: AbortSignal.timeout(TIMEOUT_MS) });
		const text = await res.text();
		if (res.status === 200) {
			const files = filesOf(text);
			if (files) {
				keep(now, text, 200, FOUND_TTL);
				keep(last, text, 200, KEPT_TTL);
				return files;
			}
			log(`${url} has not its form`);
		} else {
			log(`GET ${url}: HTTP ${res.status}`);
		}
		const kept = await cache?.match(last);
		if (!kept && res.status === 404) {
			keep(now, "", 404, MISSING_TTL);
			return null;
		}
		return kept ? (filesOf(await kept.text()) ?? undefined) : undefined;
	} catch (e) {
		log(`GET ${url} failed: ${e instanceof Error ? e.message : String(e)}`);
		const kept = await cache?.match(last);
		return kept ? (filesOf(await kept.text()) ?? undefined) : undefined;
	}
}

/** Answers with the file of repository.json, which is at `url`: 404 when it has none of the name, 502 when it is not had. */
export async function fromRepository(file: string, url: string, deps: Deps, log: (s: string) => void): Promise<Response> {
	const files = await read(url, deps, log);
	if (files === undefined) return new Response("Bad Gateway\n", { status: 502, headers: { "Content-Type": TEXT, "Cache-Control": "no-store" } });
	const found = files && Object.hasOwn(files, file) ? files[file] : undefined;
	// Not longer than what is kept here: the indexes of one version have to come together.
	const cached = { "Cache-Control": `public, max-age=${MISSING_TTL}` };
	if (found === undefined) return new Response("Not Found\n", { status: 404, headers: { "Content-Type": TEXT, ...cached } });
	const bytes = Uint8Array.from(atob(found), (c) => c.charCodeAt(0));
	return new Response(bytes, { status: 200, headers: { "Content-Type": typeOf(file), "X-Content-Type-Options": "nosniff", ...cached } });
}
