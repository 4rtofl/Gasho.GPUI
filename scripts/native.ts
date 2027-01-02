// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Builds gasho-gpui into native/<platform>/ (platform as RELEASE_TARGETS names it), where pack.ts takes it into the
// archive of each machine. Beside it goes the hash of the source it was built from, so that pack.ts never puts a program
// of another source into a release. Needs cargo (and rustup, for a release target).
//
// darwin's is then signed as GASHO_SIGNING says (sign.ts): with Developer ID and notarized when the Actions secrets of
// Apple are given (the release), with a certificate made for the run (trial: CI), or left as the linker signed it (ad
// hoc), with a warning when the secrets are missing. How it was signed goes to the step's output `signing` (developer-id,
// trial or ad-hoc), for the release's step that checks it.
//
// darwin's is put into an app too, Gasho.app or Gasho Canary.app (app.ts), which is signed with it and zipped into
// native/<platform>/app.zip: the zip carries the app's modes and signature to the release job, which runs on Linux.
// Gasho Canary.app has the latest gasho-daemon in it (daemon.ts), and goes into native/<platform>/packages/ as a .dmg too
// (dmg.ts). Linux's packages are made after this, by packages.ts.
//
// It is built for release (cargo build --release), unless GASHO_NATIVE_PROFILE=dev: CI's darwin-arm64 builds it so,
// with the dependencies cargo test built, to sign it as the release does in a few minutes, and so does its test
// (linux-x64), for the job launch to start. Only the profile differs: it is signed and checked the same way.
// release-build.yml never sets it.
//
// It is Gasho, unless GASHO_NATIVE_FEATURES=canary builds Gasho Canary (the cargo feature canary, docs/canary.md):
// release.yml's release is Gasho Canary's, and stable.yml's Gasho's.
//
// It looks for its own updates when it is built for release (GASHO_GPUI_UPDATES, updatesOf below; docs/self-update.md).
//
//   node scripts/native.ts               for this machine
//   node scripts/native.ts <platform>    for one of RELEASE_TARGETS (the release builds each on a runner of its own:
//                                        .github/workflows/release.yml)
import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { APP_ZIP, GASHO_CANARY, macApp, makeApp, packageFiles, PACKAGES, zipApp } from "./app.ts";
import { fetchDaemon } from "./daemon.ts";
import { dmgIdentifier, makeDmg } from "./dmg.ts";
import { signDmg, signRelease } from "./sign.ts";

export const ROOT = path.resolve(import.meta.dirname, "..");
export const NATIVE = "native";
/** Beside the program: the sourceHash it was built from. */
export const SOURCE_FILE = "source";
/** The machines a release has an archive for, and Rust's target for each. */
export const RELEASE_TARGETS: Record<string, string> = {
  "darwin-arm64": "aarch64-apple-darwin",
  // GPUI links with the machine's Wayland and X11 libraries, so not musl.
  "linux-x64": "x86_64-unknown-linux-gnu",
  "windows-x64": "x86_64-pc-windows-msvc",
};
/** What the program is built from. release.ts releases a change of these. */
export const SOURCES = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "build.rs", "src", "crates", "vendor", "assets", "locales"];
/** What of SOURCES is the tests' alone: no program has it, and a change of it alone releases nothing. */
export const TESTS = ["crates/core/tests", "crates/primitives/tests", "crates/test-support"];

export function binaryName(platform: string): string {
  return platform.startsWith("windows-") ? "gasho-gpui.exe" : "gasho-gpui";
}

/** A hash of the program's source, so that no program built from another source gets into a release. */
export function sourceHash(root = ROOT): string {
  const h = crypto.createHash("sha256");
  const walk = (rel: string) => {
    if (TESTS.includes(rel)) return;
    const full = path.join(root, rel);
    if (fs.statSync(full).isDirectory()) {
      for (const e of fs.readdirSync(full).sort()) walk(path.posix.join(rel, e));
    } else {
      h.update(`${rel}\0`).update(fs.readFileSync(full)).update("\0");
    }
  };
  for (const s of SOURCES) walk(s);
  return h.digest("hex");
}

/** Whether the build of platform is put into an app too (app.ts) and signed (sign.ts): macOS's alone. */
export function signs(platform: string): boolean {
  return platform.startsWith("darwin-");
}

/** cargo's profile: release, or dev for CI (GASHO_NATIVE_PROFILE, above). */
export type Profile = "release" | "dev";

export function profileOf(env: NodeJS.ProcessEnv = process.env): Profile {
  const profile = env.GASHO_NATIVE_PROFILE ?? "";
  if (profile === "" || profile === "release") return "release";
  if (profile === "dev") return "dev";
  throw new Error(`GASHO_NATIVE_PROFILE is ${profile}: it is dev, release or not set`);
}

/**
 * The cargo features the app is built with (GASHO_NATIVE_FEATURES): none for Gasho, ["canary"] for Gasho Canary
 * (docs/canary.md).
 */
export function featuresOf(env: NodeJS.ProcessEnv = process.env): string[] {
  const features = env.GASHO_NATIVE_FEATURES ?? "";
  if (features === "") return [];
  if (features === "canary") return ["canary"];
  throw new Error(`GASHO_NATIVE_FEATURES is ${features}: it is canary or not set`);
}

/**
 * GASHO_GPUI_UPDATES as cargo builds the app with it: where the app looks for its own updates (crates/core/src/self_update/feed.rs,
 * docs/self-update.md). A build for release looks at the releases (release), unless it is set to a URL to try the
 * updates; a dev build does not look, its version being older than every release.
 */
export function updatesOf(profile: Profile, env: NodeJS.ProcessEnv = process.env): string {
  return env.GASHO_GPUI_UPDATES || (profile === "release" ? "release" : "");
}

/** cargo's arguments to build gasho-gpui for target (none: this machine) in profile, with features. */
export function cargoBuildArgs(target: string | undefined, profile: Profile, features: string[] = []): string[] {
  return [
    "build",
    ...(profile === "release" ? ["--release"] : []),
    "--locked",
    ...(target ? ["--target", target] : []),
    ...(features.length ? ["--features", features.join(",")] : []),
  ];
}

/** Where cargo puts the program `name` it built for target in profile, under targetDir. */
export function builtPath(targetDir: string, target: string | undefined, profile: Profile, name: string): string {
  return path.join(targetDir, ...(target ? [target] : []), profile === "release" ? "release" : "debug", name);
}

/** The version of gasho-gpui in Cargo.toml, as cargo reads it. */
function cargoVersion(): string {
  const metadata = execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1"], { encoding: "utf8", cwd: ROOT, stdio: ["ignore", "pipe", "inherit"], maxBuffer: 64 << 20 });
  const { packages } = JSON.parse(metadata) as { packages: { name: string; version: string }[] };
  const version = packages.find((p) => p.name === "gasho-gpui")?.version;
  if (!version) throw new Error("cargo metadata has no package gasho-gpui");
  return version;
}

async function build(platform: string, target: string | undefined): Promise<void> {
  const profile = profileOf();
  const features = featuresOf();
  if (target) execFileSync("rustup", ["target", "add", target], { stdio: "inherit", cwd: ROOT });
  execFileSync("cargo", cargoBuildArgs(target, profile, features), {
    stdio: "inherit",
    cwd: ROOT,
    env: { ...process.env, GASHO_GPUI_UPDATES: updatesOf(profile) },
  });
  const targetDir = process.env.CARGO_TARGET_DIR ? path.resolve(ROOT, process.env.CARGO_TARGET_DIR) : path.join(ROOT, "target");
  const name = binaryName(platform);
  const dir = path.join(ROOT, NATIVE, platform);
  fs.mkdirSync(dir, { recursive: true });
  fs.copyFileSync(builtPath(targetDir, target, profile, name), path.join(dir, name));
  fs.chmodSync(path.join(dir, name), 0o755);
  if (signs(platform)) {
    // Not one of an earlier build.
    fs.rmSync(path.join(dir, APP_ZIP), { force: true });
    fs.rmSync(path.join(dir, PACKAGES), { recursive: true, force: true });
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-gpui-app-"));
    let signing: string;
    try {
      const app = macApp(features);
      const version = cargoVersion();
      const daemon = app === GASHO_CANARY ? path.join(tmp, "daemon") : undefined;
      if (daemon) await fetchDaemon(platform, daemon);
      const file = makeApp({ app, program: path.join(dir, name), dir: tmp, version, root: ROOT, daemon });
      signing = signRelease(dir, process.env, { file, identifier: app.identifier });
      zipApp(file, path.join(dir, APP_ZIP));
      if (app === GASHO_CANARY) {
        const dmg = path.join(dir, PACKAGES, packageFiles(app, version).dmg);
        makeDmg(app, file, dmg);
        signDmg(dmg, dmgIdentifier(app));
      }
    } finally {
      fs.rmSync(tmp, { recursive: true, force: true });
    }
    if (process.env.GITHUB_OUTPUT) fs.appendFileSync(process.env.GITHUB_OUTPUT, `signing=${signing}\n`);
  }
  fs.writeFileSync(path.join(dir, SOURCE_FILE), `${sourceHash()}\n`);
  console.log(
    `built ${path.relative(process.cwd(), path.join(dir, name))}${profile === "dev" ? " (dev)" : ""}${features.length ? ` (${features.join(",")})` : ""}`,
  );
}

if (import.meta.main) {
  const platform = process.argv[2];
  if (platform === undefined) {
    await build(`${process.platform === "win32" ? "windows" : process.platform}-${process.arch}`, undefined);
  } else if (RELEASE_TARGETS[platform]) {
    await build(platform, RELEASE_TARGETS[platform]);
  } else {
    console.error(`usage: node scripts/native.ts [${Object.keys(RELEASE_TARGETS).join(" | ")}]`);
    process.exit(2);
  }
}
