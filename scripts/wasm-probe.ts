// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Builds the tests' app part (wasm-probe, for wasm32-wasip3) with the WIT of the gasho-wasm-host that Cargo.lock pins:
// its folder wit/ is copied from Cargo's checkout of it (`cargo metadata`), so that the probe is built for the WIT the
// app's host is. Prints `GASHO_APP_PROBE=<the component>`, for $GITHUB_ENV: the tests of tests/app_part.rs run it, and
// fail without it in CI.
//
//   node scripts/wasm-probe.ts >>"$GITHUB_ENV"
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const root = path.join(import.meta.dirname, "..");
const probe = path.join(root, "wasm-probe");

/** The folder of the WIT of gasho-wasm-host, as `cargo metadata` gives its manifest. */
export function witOf(metadata: { packages: { name: string; manifest_path: string }[] }): string {
  const host = metadata.packages.find((p) => p.name === "gasho-wasm-host");
  if (!host) throw new Error("gasho-wasm-host is not in Cargo.lock");
  return path.join(path.dirname(host.manifest_path), "wit");
}

if (import.meta.main) {
  const metadata = JSON.parse(
    execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--features", "canary"], {
      cwd: root,
      encoding: "utf8",
      maxBuffer: 256 << 20,
    }),
  );
  const wit = path.join(probe, "wit");
  fs.rmSync(wit, { recursive: true, force: true });
  fs.cpSync(witOf(metadata), wit, { recursive: true });
  execFileSync(
    "cargo",
    ["build", "--release", "--locked", "--target", "wasm32-wasip3", "--manifest-path", path.join(probe, "Cargo.toml")],
    { stdio: ["ignore", "inherit", "inherit"] },
  );
  const built = path.join(probe, "target", "wasm32-wasip3", "release", "gasho_app_probe.wasm");
  if (!fs.existsSync(built)) throw new Error(`${built} was not built`);
  console.log(`GASHO_APP_PROBE=${built}`);
}
