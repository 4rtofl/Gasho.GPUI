// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// A stand-in for Gasho Canary.app (or Gasho.app) in the tests (app.test.ts, pack.test.ts): what app.ts puts together from this
// repository, with a stand-in for the program and for the signature, as the entries of a zip. On a Mac, native.ts signs
// it and zips it with ditto.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { GASHO_CANARY, type MacApp, makeApp } from "./app.ts";
import { daemonPrograms } from "./daemon.ts";
import { ROOT } from "./native.ts";

export interface FakeEntry {
  name: string;
  data: Buffer;
  mode: number;
}

/** The files under dir as entries of a zip, named from dir. */
function entriesOf(dir: string, rel = ""): FakeEntry[] {
  return fs.readdirSync(path.join(dir, rel), { withFileTypes: true }).flatMap((e) => {
    const name = path.posix.join(rel, e.name);
    if (e.isDirectory()) return entriesOf(dir, name);
    const file = path.join(dir, name);
    return [{ name, data: fs.readFileSync(file), mode: fs.statSync(file).mode & 0o777 }];
  });
}

/** Puts a stand-in for what gasho-daemon's release for `platform` has (daemon.ts) in the folder `dir`. */
export function fakeDaemon(dir: string, platform = "darwin-arm64"): string {
  fs.mkdirSync(path.join(dir, "claude-plugin"), { recursive: true });
  for (const name of daemonPrograms(platform)) fs.writeFileSync(path.join(dir, name), `${name}\n`, { mode: 0o755 });
  fs.writeFileSync(path.join(dir, "claude-plugin/plugin.json"), "{}\n");
  return dir;
}

export function fakeApp(version = "1.8.0", program: string | Buffer = "the program for darwin-arm64\n", app: MacApp = GASHO_CANARY): FakeEntry[] {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-gpui-fake-app-"));
  try {
    const built = path.join(dir, "gasho-gpui");
    fs.writeFileSync(built, program);
    const into = path.join(dir, "app");
    const daemon = app === GASHO_CANARY ? fakeDaemon(path.join(dir, "daemon")) : undefined;
    makeApp({ app, program: built, dir: into, version, root: ROOT, daemon });
    return [...entriesOf(into), { name: `${app.bundle}/Contents/_CodeSignature/CodeResources`, data: Buffer.from("the signature\n"), mode: 0o644 }];
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}
