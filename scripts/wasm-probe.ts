// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Builds the tests' app part (wasm-probe, for wasm32-wasip3) with the WIT of the gasho-wasm-host that Cargo.lock pins:
// its folder wit/ is copied from Cargo's checkout of it (`cargo metadata`), so that the probe is built for the WIT the
// app's host is. It is built once more with the WIT of plugin API 2.0 (the checkout's probe/wit-2.0/), as the plugins
// released for it are. Prints `GASHO_APP_PROBE=<the component>` and `GASHO_APP_PROBE_2_0=<that of 2.0>`, for
// $GITHUB_ENV: the tests of crates/core/tests/app_part.rs run them, and fail without them in CI.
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

/** Copies `from`, the WIT of a plugin API, to `to`, with `deps` for its folder deps/. */
function copyWit(from: string, to: string, deps: string) {
  fs.rmSync(to, { recursive: true, force: true });
  // wit-2.0/deps is a link to wit/deps, which Windows may check out as a file.
  fs.cpSync(from, to, { recursive: true, filter: (file) => path.basename(file) !== "deps" });
  fs.cpSync(deps, path.join(to, "deps"), { recursive: true });
}

/** Builds the probe with `args`, in `target`: its component. */
function build(target: string, args: string[]): string {
  execFileSync(
    "cargo",
    [
      "build",
      "--release",
      "--locked",
      "--target",
      "wasm32-wasip3",
      "--manifest-path",
      path.join(probe, "Cargo.toml"),
      "--target-dir",
      target,
      ...args,
    ],
    { stdio: ["ignore", "inherit", "inherit"] },
  );
  const built = path.join(target, "wasm32-wasip3", "release", "gasho_app_probe.wasm");
  if (!fs.existsSync(built)) throw new Error(`${built} was not built`);
  return built;
}

if (import.meta.main) {
  const metadata = JSON.parse(
    execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--features", "canary"], {
      cwd: root,
      encoding: "utf8",
      maxBuffer: 256 << 20,
    }),
  );
  const wit = witOf(metadata);
  const deps = path.join(wit, "deps");
  copyWit(wit, path.join(probe, "wit"), deps);
  copyWit(path.join(wit, "..", "probe", "wit-2.0"), path.join(probe, "wit-2.0"), deps);
  const target = path.join(probe, "target");
  console.log(`GASHO_APP_PROBE=${build(target, [])}`);
  console.log(`GASHO_APP_PROBE_2_0=${build(path.join(target, "api-2-0"), ["--features", "api-2-0"])}`);
}
