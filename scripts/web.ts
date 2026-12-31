// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Builds Gasho Canary for the web (wasm32-unknown-unknown): gasho-gpui.js and gasho-gpui_bg.wasm, which a page starts
// as docs/web-host.md says. Gasho.iOS's CI runs it too, for the app of the iPhone.
//
// It needs cargo and rustup (rust-toolchain.toml), tar and curl. wasm-bindgen, of the version Cargo.lock has, and
// wasm-opt are downloaded into target/web/tools and checked by their SHA-256.
//
// egpui 0.3.10 keeps std's Instant, which wasm32-unknown-unknown has none of, and compares it with GPUI's, which is
// web-time's there: it is built from a copy of its crate that uses web-time's (4rtofl/Gasho.iOS#13). A computer's build
// has none of this: Cargo.toml and Cargo.lock name egpui's own crate, and cargo runs here in a folder of its own
// (target/web/workspace) with links to the source, whose Cargo.toml has the copy in egpui's place. Every other crate is
// of the version in Cargo.lock, which is checked.
//
//   node scripts/web.ts [--out <folder>]   builds into dist/web, or into the folder
//   node scripts/web.ts clippy             lints what it builds, with no warning let through
import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { parseArgs } from "node:util";

const ROOT = path.resolve(import.meta.dirname, "..");
const WORK = path.join(ROOT, "target", "web");
const TARGET = "wasm32-unknown-unknown";
const EGPUI = "0.3.10";
/** What cargo is run on: links to the repository's, beside a Cargo.toml and a Cargo.lock of its own. */
export const LINKED = ["src", "crates", "vendor", "assets", "locales", "build.rs", "rust-toolchain.toml"];

/** What the tools are downloaded as, by the machine they run on. */
const WASM_BINDGEN: Record<string, [target: string, sha256: string]> = {
  "linux-x64": ["x86_64-unknown-linux-musl", "9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f"],
  "darwin-arm64": ["aarch64-apple-darwin", "b90ddb9357f584b1af897d58ad77e4cce2b48fc17e2a967bc249a87f72809444"],
};
const WASM_BINDGEN_VERSION = "0.2.130";
const BINARYEN_VERSION = "version_134.a";
const BINARYEN: Record<string, [target: string, sha256: string]> = {
  "linux-x64": ["x86_64-linux", "1d36402f83ccef82f7d53ed5cc4a1f55b73b4e9e141e469397cdcdc33d46f6dd"],
  "darwin-arm64": ["arm64-macos", "59b85a599916ea2956cf2cd83d7daf26911b3aa695c2102bb1daf39b818d732c"],
};

/** What of WebAssembly the program may use: what rustc and wasm-bindgen use for wasm32-unknown-unknown, and WebKit has.
 * wasm-opt would write with every feature it has, some of which no browser reads yet. */
const WASM_FEATURES = [
  "bulk-memory",
  "bulk-memory-opt",
  "call-indirect-overlong",
  "multivalue",
  "mutable-globals",
  "nontrapping-float-to-int",
  "reference-types",
  "sign-ext",
];

export interface Locked {
  name: string;
  version: string;
  /** None for a crate of this repository, and for one put in the place of another. */
  source?: string;
  checksum?: string;
}

/** The crates in a Cargo.lock. */
export function lockedCrates(lock: string): Locked[] {
  return lock
    .split("[[package]]")
    .slice(1)
    .map((text) => {
      const field = (name: string) => new RegExp(`^${name} = "(.*)"$`, "m").exec(text)?.[1];
      return { name: field("name")!, version: field("version")!, source: field("source"), checksum: field("checksum") };
    });
}

/** The crates `built` has that `lock` has not, as "name version". */
export function strayCrates(lock: string, built: string): string[] {
  const names = new Set(lockedCrates(lock).map((c) => `${c.name} ${c.version}`));
  return lockedCrates(built)
    .map((c) => `${c.name} ${c.version}`)
    .filter((c) => !names.has(c));
}

/** The items of a `use` group, split at the commas outside braces. */
function items(group: string): string[] {
  const found: string[] = [];
  let depth = 0;
  let item = "";
  for (const c of group) {
    if (c === "," && depth === 0) {
      found.push(item);
      item = "";
      continue;
    }
    if (c === "{") depth += 1;
    if (c === "}") depth -= 1;
    item += c;
  }
  return [...found, item].map((i) => i.trim()).filter((i) => i !== "");
}

/** Rust's `source` with web-time's Instant in place of std's. Duration stays std's, which web-time's is. */
export function withWebTime(source: string): string {
  return source
    .replace(/^([ \t]*)((?:pub(?:\([^)]*\))? )?)use std::(time::)?\{([^;]*)\};/gm, (whole, indent: string, vis: string, time: string | undefined, group: string) => {
      let took = false;
      const kept: string[] = [];
      for (const item of items(group)) {
        const inner = /^time::\{([^]*)\}$/.exec(item)?.[1];
        if (item === (time ? "Instant" : "time::Instant")) {
          took = true;
        } else if (!time && inner !== undefined && items(inner).includes("Instant")) {
          took = true;
          const rest = items(inner).filter((i) => i !== "Instant");
          if (rest.length > 0) kept.push(`time::{${rest.join(", ")}}`);
        } else {
          kept.push(item);
        }
      }
      if (!took) return whole;
      const std = kept.length > 0 ? `${indent}${vis}use std::${time ?? ""}{${kept.join(", ")}};\n` : "";
      return `${std}${indent}${vis}use web_time::Instant;`;
    })
    .replace(/\bstd::time::Instant\b/g, "web_time::Instant");
}

/** Whether std's Instant is still named in `source`, in any spelling withWebTime() does not take. */
export function namesStdInstant(source: string): boolean {
  return /\bstd::time::Instant\b/.test(source) || /\buse std::[^;]*\btime::(?:Instant\b|\{[^}]*\bInstant\b)/.test(source);
}

function filesIn(dir: string): string[] {
  return fs.readdirSync(dir, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => path.join(e.parentPath, e.name));
}

/** Downloads `url`, a .tar.gz of this SHA-256, and unpacks it into `dir`, unless it is there. */
function unpacked(url: string, sha256: string, dir: string): string {
  if (fs.existsSync(dir)) return dir;
  const part = `${dir}.part`;
  fs.rmSync(part, { recursive: true, force: true });
  fs.mkdirSync(part, { recursive: true });
  const file = path.join(part, "download.tar.gz");
  execFileSync("curl", ["-fsSL", "--retry", "3", "-o", file, url], { stdio: "inherit" });
  const got = crypto.createHash("sha256").update(fs.readFileSync(file)).digest("hex");
  if (got !== sha256) throw new Error(`${url} has the SHA-256 ${got}, not ${sha256}`);
  execFileSync("tar", ["xzf", file, "-C", part], { stdio: "inherit" });
  fs.rmSync(file);
  fs.renameSync(part, dir);
  return dir;
}

/** The copy of egpui's crate with web-time's Instant, of the crate Cargo.lock names. */
function patchedEgpui(lock: string): string {
  const crates = lockedCrates(lock);
  const egpui = crates.find((c) => c.name === "egpui");
  const webTime = crates.filter((c) => c.name === "web-time");
  if (egpui?.version !== EGPUI || !egpui.checksum) {
    throw new Error(`Cargo.lock has egpui ${egpui?.version}: see whether it still needs web-time's Instant (scripts/web.ts, written for ${EGPUI})`);
  }
  if (webTime.length !== 1) throw new Error("Cargo.lock has more than one web-time: egpui's Instant would not be GPUI's");
  // Made whole under another name first, so that a run cut short leaves none half done.
  const done = path.join(WORK, `egpui-${EGPUI}-${egpui.checksum.slice(0, 12)}`);
  const crate = path.join(done, `egpui-${EGPUI}`);
  if (fs.existsSync(path.join(done, "patched"))) return crate;
  fs.rmSync(done, { recursive: true, force: true });
  unpacked(`https://static.crates.io/crates/egpui/egpui-${EGPUI}.crate`, egpui.checksum, done);
  for (const file of filesIn(path.join(crate, "src")).filter((f) => f.endsWith(".rs"))) {
    const source = fs.readFileSync(file, "utf8");
    const patched = withWebTime(source);
    if (namesStdInstant(patched)) throw new Error(`${file} still names std::time::Instant`);
    if (patched !== source) fs.writeFileSync(file, patched);
  }
  fs.appendFileSync(path.join(crate, "Cargo.toml"), `\n[dependencies.web-time]\nversion = "${webTime[0].version}"\n`);
  fs.writeFileSync(path.join(done, "patched"), "");
  return crate;
}

/** The lints of the web's build alone: what std has none of there compiles, and panics once it runs. */
const CLIPPY = `disallowed-types = [
  { path = "std::time::Instant", reason = "it panics on the web: web_time::Instant" },
  { path = "std::time::SystemTime", reason = "it panics on the web: web_time::SystemTime" },
]
disallowed-methods = [
  { path = "std::thread::spawn", reason = "it panics on the web, which has one thread" },
  { path = "std::thread::sleep", reason = "it panics on the web" },
  { path = "std::process::id", reason = "it panics on the web" },
]
`;

/** The folder cargo is run in. */
export function workspace(): string {
  const lock = fs.readFileSync(path.join(ROOT, "Cargo.lock"), "utf8");
  const egpui = patchedEgpui(lock);
  const dir = path.join(WORK, "workspace");
  fs.mkdirSync(dir, { recursive: true });
  for (const name of LINKED) {
    const link = path.join(dir, name);
    if (!fs.lstatSync(link, { throwIfNoEntry: false })) fs.symlinkSync(path.join(ROOT, name), link);
  }
  const manifest = fs.readFileSync(path.join(ROOT, "Cargo.toml"), "utf8");
  fs.writeFileSync(path.join(dir, "Cargo.toml"), `${manifest}\n[patch.crates-io]\negpui = { path = ${JSON.stringify(egpui)} }\n`);
  fs.writeFileSync(path.join(dir, "clippy.toml"), CLIPPY);
  fs.writeFileSync(path.join(dir, "Cargo.lock"), lock);
  // Takes the copy into Cargo.lock: what else cargo would change is told before anything is built.
  execFileSync("cargo", ["metadata", "--format-version", "1", "--features", "canary"], { cwd: dir, stdio: ["ignore", "ignore", "inherit"] });
  const stray = strayCrates(lock, fs.readFileSync(path.join(dir, "Cargo.lock"), "utf8"));
  if (stray.length > 0) throw new Error(`the web would be built with crates Cargo.lock has not: ${stray.join(", ")}`);
  return dir;
}

/**
 * How clippy is run in the folder `dir`: on the crates of the app, with the clippy.toml there. A crate in a folder of its
 * own (in crates/) is linked to the repository's, whose clippy.toml clippy would find first.
 */
export function clippy(dir: string): { args: string[]; env: Record<string, string> } {
  return { args: ["clippy", "--no-deps", "-p", "gasho-gpui", "-p", "gasho-gpui-core", "-p", "gasho-gpui-primitives", "-p", "gasho-gpui-protocol", "-p", "gasho-gpui-ui-kit", "--lib"], env: { CLIPPY_CONF_DIR: dir } };
}

function cargo(dir: string, command: string[], after: string[] = [], env: Record<string, string> = {}): void {
  execFileSync("rustup", ["target", "add", TARGET], { cwd: ROOT, stdio: "inherit" });
  const args = [...command, "--locked", "--target", TARGET, "--features", "canary", "--bin", "gasho-gpui", ...after];
  execFileSync("cargo", args, { cwd: dir, stdio: "inherit", env: { ...process.env, ...env, CARGO_TARGET_DIR: path.join(ROOT, "target") } });
}

function build(out: string): void {
  const machine = `${process.platform}-${process.arch}`;
  const [bindgenTarget, bindgenSha] = WASM_BINDGEN[machine] ?? [];
  const [binaryenTarget, binaryenSha] = BINARYEN[machine] ?? [];
  if (!bindgenTarget || !bindgenSha || !binaryenTarget || !binaryenSha) {
    throw new Error(`the web is built on ${Object.keys(WASM_BINDGEN).join(" or ")}, not on ${machine}`);
  }
  const locked = lockedCrates(fs.readFileSync(path.join(ROOT, "Cargo.lock"), "utf8")).find((c) => c.name === "wasm-bindgen")?.version;
  if (locked !== WASM_BINDGEN_VERSION) {
    throw new Error(`Cargo.lock has wasm-bindgen ${locked}: scripts/web.ts is to download that version's program, not ${WASM_BINDGEN_VERSION}'s`);
  }
  cargo(workspace(), ["build", "--profile", "web"]);

  const tools = path.join(WORK, "tools");
  const bindgen = `wasm-bindgen-${WASM_BINDGEN_VERSION}-${bindgenTarget}`;
  unpacked(`https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${WASM_BINDGEN_VERSION}/${bindgen}.tar.gz`, bindgenSha, path.join(tools, bindgen));
  const binaryen = `binaryen-${BINARYEN_VERSION}-${binaryenTarget}`;
  unpacked(`https://github.com/WebAssembly/binaryen/releases/download/${BINARYEN_VERSION}/${binaryen}.tar.gz`, binaryenSha, path.join(tools, binaryen));

  fs.mkdirSync(out, { recursive: true });
  const built = path.join(ROOT, "target", TARGET, "web", "gasho-gpui.wasm");
  execFileSync(path.join(tools, bindgen, bindgen, "wasm-bindgen"), ["--target", "web", "--no-typescript", "--out-name", "gasho-gpui", "--out-dir", out, built], { stdio: "inherit" });
  const wasm = path.join(out, "gasho-gpui_bg.wasm");
  const before = fs.statSync(wasm).size;
  execFileSync(path.join(tools, binaryen, `binaryen-${BINARYEN_VERSION}`, "bin", "wasm-opt"), ["-Os", "--mvp-features", ...WASM_FEATURES.map((f) => `--enable-${f}`), "-o", wasm, wasm], { stdio: "inherit" });
  const mib = (bytes: number) => `${(bytes / (1 << 20)).toFixed(1)} MiB`;
  console.log(`built ${path.relative(process.cwd(), out)}/gasho-gpui.js and gasho-gpui_bg.wasm (${mib(fs.statSync(wasm).size)}, ${mib(before)} before wasm-opt)`);
}

if (import.meta.main) {
  const { values, positionals } = parseArgs({ options: { out: { type: "string" } }, allowPositionals: true });
  if (positionals.length === 0) {
    build(path.resolve(values.out ?? path.join(ROOT, "dist", "web")));
  } else if (positionals.length === 1 && positionals[0] === "clippy" && values.out === undefined) {
    const dir = workspace();
    const { args, env } = clippy(dir);
    cargo(dir, args, ["--", "-D", "warnings"], env);
  } else {
    console.error("usage: node scripts/web.ts [--out <folder>] | node scripts/web.ts clippy");
    process.exit(2);
  }
}
