// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The gasho-daemon that comes with Gasho Canary (4rtofl/Gasho.Epic#2168): the release of 4rtofl/Gasho.Daemon that is the
// latest as the app is built, as its tarball has it. The app puts it in the user's own folder, as install.sh does, when
// the person sets up this machine; from there on it updates itself as ever, and the one in the app is only read.
//
// What is downloaded is checked against the SHA-256 and the size of the release's manifest.json. macOS's programs in it
// are signed with Developer ID and notarized already (Gasho.Daemon's README.md, 署名と公証), and go into the app as they
// are: signing them again would change nothing but the date.
//
//   node scripts/daemon.ts <platform> <dir>   unpacks the latest one for the platform into dir
import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

/** Where the releases of gasho-daemon are, unless GASHO_DAEMON_RELEASES says another (to try one from elsewhere). */
export const DAEMON_RELEASES = "https://github.com/4rtofl/Gasho.Daemon/releases";
/** The folder it is in, beside the program (crates/core/src/server_setup/this_machine.rs looks for it there). */
export const DAEMON_FOLDER = "gasho-daemon";
/** The programs of its release, on macOS and Linux. */
export const DAEMON_PROGRAMS = ["gasho-daemon", "gasho-terminal-host"];

/** The files of the programs of its release for `platform`: on Windows one more, which starts with the sign-in. */
export function daemonPrograms(platform: string): string[] {
  return platform.startsWith("windows-") ? [...DAEMON_PROGRAMS, "gasho-daemon-service"].map((p) => `${p}.exe`) : DAEMON_PROGRAMS;
}

export interface DaemonRelease {
  version: string;
  file: string;
  sha256: string;
  size: number;
}

/** What the text of its manifest.json says of `platform`. Anything that has not its form throws. */
export function daemonRelease(text: string, platform: string): DaemonRelease {
  const { version, platforms } = JSON.parse(text) as { version?: unknown; platforms?: Record<string, Partial<DaemonRelease>> };
  if (typeof version !== "string" || !/^\d+\.\d+\.\d+$/.test(version)) throw new Error(`gasho-daemon's manifest.json has no version: ${String(version)}`);
  const p = platforms?.[platform];
  if (!p) throw new Error(`gasho-daemon ${version} has no release for ${platform}`);
  const { file, sha256, size } = p;
  if (typeof file !== "string" || !/^gasho-daemon-[a-z0-9-]+\.tar\.gz$/.test(file) || typeof sha256 !== "string" || !/^[0-9a-f]{64}$/.test(sha256) || typeof size !== "number") {
    throw new Error(`gasho-daemon ${version}'s manifest.json has not its form for ${platform}`);
  }
  return { version, file, sha256, size };
}

/** What is wrong with the bytes downloaded as `release`, or undefined. */
export function daemonProblem(bytes: Buffer, release: DaemonRelease): string | undefined {
  if (bytes.length !== release.size) return `${release.file} is ${bytes.length} bytes, its manifest.json says ${release.size}`;
  const hash = crypto.createHash("sha256").update(bytes).digest("hex");
  return hash === release.sha256 ? undefined : `${release.file} has sha256 ${hash}, its manifest.json says ${release.sha256}`;
}

/** Fetches a file, trying again twice: a release must not stop for one connection that was cut. */
export async function download(url: string): Promise<Buffer> {
  for (let left = 2; ; left--) {
    try {
      const res = await fetch(url, { signal: AbortSignal.timeout(120_000) });
      if (!res.ok) throw new Error(`${res.status} ${res.statusText}`);
      return Buffer.from(await res.arrayBuffer());
    } catch (e) {
      if (left === 0) throw new Error(`${url}: ${(e as Error).message}`);
      console.log(`${url}: ${(e as Error).message}; trying again`);
      await new Promise((r) => setTimeout(r, 3_000));
    }
  }
}

/** Unpacks the latest gasho-daemon for `platform`, or the one of `version`, into `dir`, which is made anew, and says its
 * version. */
export async function fetchDaemon(platform: string, dir: string, releases = process.env.GASHO_DAEMON_RELEASES || DAEMON_RELEASES, version?: string): Promise<string> {
  const from = version ? `download/daemon-v${version}` : "latest/download";
  const release = daemonRelease((await download(`${releases}/${from}/manifest.json`)).toString("utf8"), platform);
  // By its version: another may have become the latest meanwhile.
  const bytes = await download(`${releases}/download/daemon-v${release.version}/${release.file}`);
  const problem = daemonProblem(bytes, release);
  if (problem) throw new Error(problem);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-daemon-"));
  try {
    fs.writeFileSync(path.join(tmp, release.file), bytes);
    fs.rmSync(dir, { recursive: true, force: true });
    fs.mkdirSync(dir, { recursive: true });
    // By its name alone: the tar of Git for Windows takes what is before a colon for another machine.
    execFileSync("tar", ["-xzf", release.file, "-C", dir], { stdio: "inherit", cwd: tmp });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
  for (const name of daemonPrograms(platform)) if (!fs.existsSync(path.join(dir, name))) throw new Error(`${release.file} has no ${name}`);
  console.log(`gasho-daemon ${release.version} for ${platform} in ${path.relative(process.cwd(), dir) || "."}`);
  return release.version;
}

if (import.meta.main) {
  const [platform, dir] = process.argv.slice(2);
  if (!platform || !dir) {
    console.error("usage: node scripts/daemon.ts <platform> <dir>");
    process.exit(2);
  }
  await fetchDaemon(platform, path.resolve(dir));
}
