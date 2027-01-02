// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// gasho-canary-darwin-arm64.dmg (4rtofl/Gasho.Epic#2168): Gasho Canary.app, as it is in the release's .zip (signed,
// notarized, with its ticket stapled to it), and beside it a link to the Applications folder to drag it to. native.ts
// makes it on a Mac, and sign.ts signs it as the app is, and has it notarized too, with its own ticket stapled to it:
// Gatekeeper then opens it without the network. check-release.ts reads it again.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import type { MacApp } from "./app.ts";

/** The identifier the .dmg is signed with. */
export function dmgIdentifier(app: MacApp): string {
  return `${app.identifier}.dmg`;
}

/** hdiutil's arguments to make the .dmg `out` of the folder `from`, named as the app in Finder. LZFSE: what every macOS
 * that runs the app reads, smaller and faster to open than zlib's. */
export function createArgs(app: MacApp, from: string, out: string): string[] {
  return ["create", "-volname", app.name, "-srcfolder", from, "-fs", "HFS+", "-format", "ULFO", "-ov", out];
}

/** Makes the .dmg `out` of the app at `bundle`. */
export function makeDmg(app: MacApp, bundle: string, out: string): void {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-dmg-"));
  try {
    const from = path.join(tmp, "volume");
    fs.mkdirSync(from);
    // As zipApp: the signature and the ticket are files of the app.
    execFileSync("ditto", ["--norsrc", "--noextattr", "--noqtn", "--noacl", bundle, path.join(from, app.bundle)], { stdio: "inherit" });
    fs.symlinkSync("/Applications", path.join(from, "Applications"));
    fs.mkdirSync(path.dirname(out), { recursive: true });
    fs.rmSync(out, { force: true });
    // Now and then a runner's disk is busy ("Resource busy"): hdiutil is asked again.
    for (let left = 3; ; left--) {
      try {
        execFileSync("hdiutil", createArgs(app, from, out), { stdio: "inherit" });
        break;
      } catch (e) {
        if (left === 0) throw e;
        execFileSync("sleep", ["5"]);
      }
    }
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

/** Opens the .dmg read-only, as Finder does but in a folder of its own, and gives that folder to `use`. */
export function withDmg<T>(dmg: string, use: (volume: string) => T): T {
  const at = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-volume-"));
  execFileSync("hdiutil", ["attach", dmg, "-readonly", "-nobrowse", "-noautoopen", "-mountpoint", at], { stdio: ["ignore", "ignore", "inherit"] });
  try {
    return use(at);
  } finally {
    execFileSync("hdiutil", ["detach", at, "-force"], { stdio: ["ignore", "ignore", "inherit"] });
    fs.rmSync(at, { recursive: true, force: true });
  }
}
