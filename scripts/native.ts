// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Builds gasho-gpui into native/<platform>/ (platform as RELEASE_TARGETS names it), where pack.ts takes it into the
// archive of each machine. Beside it goes the hash of the source it was built from, so that pack.ts never puts a program
// of another source into a release. Needs cargo (and rustup, for a release target).
//
//   node scripts/native.ts               for this machine
//   node scripts/native.ts <platform>    for one of RELEASE_TARGETS (the release builds each on a runner of its own:
//                                        .github/workflows/release.yml)
import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";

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
/** What the program is built from. */
const SOURCES = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "build.rs", "src", "plugins", "assets"];

export function binaryName(platform: string): string {
  return platform.startsWith("windows-") ? "gasho-gpui.exe" : "gasho-gpui";
}

/** A hash of the program's source, so that no program built from another source gets into a release. */
export function sourceHash(root = ROOT): string {
  const h = crypto.createHash("sha256");
  const walk = (rel: string) => {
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

function build(platform: string, target: string | undefined): void {
  if (target) execFileSync("rustup", ["target", "add", target], { stdio: "inherit", cwd: ROOT });
  execFileSync("cargo", ["build", "--release", "--locked", ...(target ? ["--target", target] : [])], { stdio: "inherit", cwd: ROOT });
  const targetDir = process.env.CARGO_TARGET_DIR ? path.resolve(ROOT, process.env.CARGO_TARGET_DIR) : path.join(ROOT, "target");
  const name = binaryName(platform);
  const dir = path.join(ROOT, NATIVE, platform);
  fs.mkdirSync(dir, { recursive: true });
  fs.copyFileSync(path.join(targetDir, ...(target ? [target] : []), "release", name), path.join(dir, name));
  fs.chmodSync(path.join(dir, name), 0o755);
  fs.writeFileSync(path.join(dir, SOURCE_FILE), `${sourceHash()}\n`);
  console.log(`built ${path.relative(process.cwd(), path.join(dir, name))}`);
}

if (import.meta.main) {
  const platform = process.argv[2];
  if (platform === undefined) {
    build(`${process.platform === "win32" ? "windows" : process.platform}-${process.arch}`, undefined);
  } else if (RELEASE_TARGETS[platform]) {
    build(platform, RELEASE_TARGETS[platform]);
  } else {
    console.error(`usage: node scripts/native.ts [${Object.keys(RELEASE_TARGETS).join(" | ")}]`);
    process.exit(2);
  }
}
