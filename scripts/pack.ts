// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Builds the files of a release of gasho-gpui (GitHub Releases of 4rtofl/Gasho.GPUI) in dist/release:
//
//   gasho-gpui-darwin-arm64.tar.gz   for each machine built in native/<platform>/ (native.ts): the program at the top
//   gasho-gpui-linux-x64.tar.gz      of the archive (no folder above it), gasho-gpui on macOS and Linux,
//   gasho-gpui-windows-x64.zip       gasho-gpui.exe on Windows, and beside it the licenses of the fonts and the icon
//                                    it carries (LICENSES)
//   gasho-gpui-darwin-arm64.zip      Gasho Canary.app or Gasho.app, signed and zipped on a Mac (native.ts, app.ts): put here as it is,
//                                    so that nothing touches the app. darwin-arm64-app in manifest.json, beside
//                                    darwin-arm64's .tar.gz, whose form stays: the installers already out look for
//                                    gasho-gpui at its top
//   manifest.json                    the version, and the file, SHA-256 and size of each archive
//
// and in Gasho Canary's, the packages a person installs (4rtofl/Gasho.Epic#2168), as they are in native/<platform>/packages/:
//
//   gasho-canary-darwin-arm64.dmg    Gasho Canary.app (native.ts, dmg.ts)
//   gasho-canary-linux-x64.AppImage, .tar.gz, and the .deb, .rpm and .pkg.tar.zst with the version in their names
//                                    (packages.ts). The AppImage is in manifest.json too, as linux-x64-appimage: the app
//                                    that runs from one updates itself by it
//   gasho-canary-windows-x64.msi     for Windows (msi.ts), and in manifest.json as windows-x64-msi, for the apps it installed
//
// The version is that of [workspace.package] in Cargo.toml (release.ts writes it there and in Cargo.lock). With
// GASHO_NATIVE_REQUIRED=1 (the release), the program missing for one of RELEASE_TARGETS, or the app, fails the build.
//
// The .zip is written here, with zlib, rather than by a zip command: the release job and the tests have no need of one,
// and the same files give the same bytes.
import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import { APP_ARCHIVE, APP_PLATFORM, APP_ZIP, APPIMAGE_PLATFORM, GASHO_CANARY, MSI_PLATFORM, packageFiles, PACKAGES } from "./app.ts";
import { binaryName, NATIVE, RELEASE_TARGETS, ROOT, SOURCE_FILE, sourceHash } from "./native.ts";

export const PACKAGE = "gasho-gpui";
/** The packages with the version of [workspace.package], which Cargo.lock has once for each. */
const VERSIONED = [PACKAGE, "gasho-gpui-core", "gasho-gpui-primitives", "gasho-gpui-protocol", "gasho-gpui-ui-kit"];
export const CARGO_TOML = "Cargo.toml";
export const CARGO_LOCK = "Cargo.lock";
export const MANIFEST = "manifest.json";
/**
 * The licenses of what the program carries (the fonts of crates/ui-kit/src/fonts.rs, Noto Emoji's 🙏 of assets/icon, the Windows
 * exe's icon, and what Gasho Canary draws PDFs with, the fonts and the CMaps, writes an Office file's pictures with, and
 * draws a PowerPoint file's text in on a machine without its font), from assets/ to the same path in each archive.
 */
export const LICENSES = [
  "licenses/gen-interface-jp-OFL.txt",
  "licenses/noto-emoji-OFL.txt",
  "licenses/foxit-fonts-BSD.txt",
  "licenses/adobe-cmaps-BSD.txt",
  "licenses/jpeg-encoder-IJG.txt",
  "licenses/carlito-OFL.txt",
  "licenses/caladea-Apache.txt",
  "licenses/gelasio-OFL.txt",
  "licenses/liberation-OFL.txt",
  "licenses/selawik-OFL.txt",
  "licenses/noto-OFL.txt",
];

/** What the archive of `platform` has, in its order. */
export function archiveEntries(platform: string): string[] {
  return [binaryName(platform), ...LICENSES];
}

export interface Manifest {
  version: string;
  platforms: Record<string, { file: string; sha256: string; size: number }>;
}

export function outDir(root = ROOT): string {
  return path.join(root, "dist/release");
}

export const OUT = outDir();

export function archiveName(platform: string): string {
  if (platform === APP_PLATFORM) return APP_ARCHIVE;
  if (platform === APPIMAGE_PLATFORM) return packageFiles(GASHO_CANARY, "").appimage;
  if (platform === MSI_PLATFORM) return packageFiles(GASHO_CANARY, "").msi;
  return `${PACKAGE}-${platform}${platform.startsWith("windows-") ? ".zip" : ".tar.gz"}`;
}

/** Where the [workspace.package] table of Cargo.toml starts and ends. */
function workspacePackageTable(text: string): [number, number] {
  const head = /^\[workspace\.package\][ \t]*(?=\r?$)/m.exec(text);
  if (!head) throw new Error(`${CARGO_TOML} has no [workspace.package]`);
  const start = head.index + head[0].length;
  const next = /^\[/m.exec(text.slice(start));
  return [start, next ? start + next.index : text.length];
}

// LF or CRLF (a checkout on Windows): the line ends are matched, and kept as they are.
const TOML_VERSION_RE = /^version = "([^"]*)"(?=\r?$)/m;
const lockVersionRe = (name: string) => new RegExp(`^(\\[\\[package\\]\\]\\r?\\nname = "${name}"\\r?\\nversion = ")([^"]*)(?="\\r?$)`, "m");

/** The version in the [workspace.package] table of the text of Cargo.toml. */
export function readCargoVersion(text: string): string {
  const [start, end] = workspacePackageTable(text);
  const version = TOML_VERSION_RE.exec(text.slice(start, end))?.[1];
  if (!version) throw new Error(`${CARGO_TOML} has no version in [workspace.package]`);
  return version;
}

/** Cargo.toml with `version` in its [workspace.package] table, and nothing else changed. */
export function writeCargoVersion(text: string, version: string): string {
  const [start, end] = workspacePackageTable(text);
  const table = text.slice(start, end);
  if (!TOML_VERSION_RE.test(table)) throw new Error(`${CARGO_TOML} has no version in [workspace.package]`);
  return text.slice(0, start) + table.replace(TOML_VERSION_RE, `version = "${version}"`) + text.slice(end);
}

/** Cargo.lock with `version` for the packages of VERSIONED, and nothing else changed (no other crate). */
export function writeLockVersion(text: string, version: string): string {
  return VERSIONED.reduce((lock, name) => {
    const re = lockVersionRe(name);
    if (!re.test(lock)) throw new Error(`${CARGO_LOCK} has no package ${name}`);
    return lock.replace(re, (_, head: string) => head + version);
  }, text);
}

export function gpuiVersion(root = ROOT): string {
  return readCargoVersion(fs.readFileSync(path.join(root, CARGO_TOML), "utf8"));
}

/** Writes `version` into Cargo.toml and Cargo.lock, so that `cargo build --locked` builds it. */
export function writeVersion(version: string, root = ROOT): void {
  const toml = path.join(root, CARGO_TOML);
  const lock = path.join(root, CARGO_LOCK);
  const tomlText = writeCargoVersion(fs.readFileSync(toml, "utf8"), version);
  const lockText = writeLockVersion(fs.readFileSync(lock, "utf8"), version);
  fs.writeFileSync(toml, tomlText);
  fs.writeFileSync(lock, lockText);
}

export function sha256(file: string): string {
  return crypto.createHash("sha256").update(fs.readFileSync(file)).digest("hex");
}

/** What manifest.json says of the archive `file`. */
function entry(file: string): Manifest["platforms"][string] {
  return { file: path.basename(file), sha256: sha256(file), size: fs.statSync(file).size };
}

/** The packages of Gasho Canary of `version` that are in `dir`. */
export function packagesIn(dir: string, version: string): string[] {
  return Object.values(packageFiles(GASHO_CANARY, version)).filter((f) => fs.existsSync(path.join(dir, f)));
}

/** The files of the release in `dir`, the manifest last: what release.ts puts on the release. */
export function releaseFiles(manifest: Manifest, dir = OUT): string[] {
  const archives = Object.values(manifest.platforms).map((p) => p.file);
  return [...new Set([...archives, ...packagesIn(dir, manifest.version)]), MANIFEST];
}

export function readManifest(dir = OUT): Manifest {
  return JSON.parse(fs.readFileSync(path.join(dir, MANIFEST), "utf8")) as Manifest;
}

// 1980-01-01 00:00, the earliest time a zip can say: no time of the build gets into the archive.
const DOS_TIME = 0;
const DOS_DATE = (0 << 9) | (1 << 5) | 1;

/** A zip of `entries`, deflated, each a regular file with the Unix mode `mode`: the same entries give the same bytes. */
export function zip(entries: { name: string; data: Buffer; mode: number }[]): Buffer {
  const locals: Buffer[] = [];
  const centrals: Buffer[] = [];
  let offset = 0;
  for (const { name, data, mode } of entries) {
    const nameBytes = Buffer.from(name, "utf8");
    const deflated = zlib.deflateRawSync(data, { level: 9 });
    const crc = zlib.crc32(data);
    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt16LE(20, 4); // version needed: 2.0 (deflate)
    local.writeUInt16LE(0x0800, 6); // the name is UTF-8
    local.writeUInt16LE(8, 8); // deflate
    local.writeUInt16LE(DOS_TIME, 10);
    local.writeUInt16LE(DOS_DATE, 12);
    local.writeUInt32LE(crc, 14);
    local.writeUInt32LE(deflated.length, 18);
    local.writeUInt32LE(data.length, 22);
    local.writeUInt16LE(nameBytes.length, 26);
    local.writeUInt16LE(0, 28);
    const central = Buffer.alloc(46);
    central.writeUInt32LE(0x02014b50, 0);
    central.writeUInt16LE((3 << 8) | 20, 4); // made by Unix, 2.0: the external attributes carry the mode
    local.copy(central, 6, 4, 30); // version needed … name length, the same as the local header
    central.writeUInt16LE(0, 30); // extra
    central.writeUInt16LE(0, 32); // comment
    central.writeUInt16LE(0, 34); // disk
    central.writeUInt16LE(0, 36); // internal attributes
    central.writeUInt32LE(((0o100000 | mode) << 16) >>> 0, 38);
    central.writeUInt32LE(offset, 42);
    locals.push(local, nameBytes, deflated);
    centrals.push(central, nameBytes);
    offset += local.length + nameBytes.length + deflated.length;
  }
  const directory = Buffer.concat(centrals);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(entries.length, 8);
  end.writeUInt16LE(entries.length, 10);
  end.writeUInt32LE(directory.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...locals, directory, end]);
}

export interface ZipEntry {
  name: string;
  data: Buffer;
  /** The Unix mode when the zip was made on Unix (zip above, and macOS's ditto), else undefined. */
  mode?: number;
}

/** The entries of a zip (stored or deflated), each checked against its size and CRC-32. Anything else throws. */
export function readZip(buf: Buffer): ZipEntry[] {
  let end = -1;
  for (let i = buf.length - 22; i >= Math.max(0, buf.length - 22 - 0xffff); i--) {
    if (buf.readUInt32LE(i) === 0x06054b50) {
      end = i;
      break;
    }
  }
  if (end < 0) throw new Error("not a zip: no end of central directory");
  const count = buf.readUInt16LE(end + 10);
  let at = buf.readUInt32LE(end + 16);
  const entries: ZipEntry[] = [];
  for (let i = 0; i < count; i++) {
    if (buf.readUInt32LE(at) !== 0x02014b50) throw new Error("not a zip: a broken central directory");
    const unix = buf.readUInt16LE(at + 4) >> 8 === 3;
    const method = buf.readUInt16LE(at + 10);
    const crc = buf.readUInt32LE(at + 16);
    const compressed = buf.readUInt32LE(at + 20);
    const size = buf.readUInt32LE(at + 24);
    const nameLength = buf.readUInt16LE(at + 28);
    const external = buf.readUInt32LE(at + 38);
    const next = at + 46 + nameLength + buf.readUInt16LE(at + 30) + buf.readUInt16LE(at + 32);
    const name = buf.toString("utf8", at + 46, at + 46 + nameLength);
    const local = buf.readUInt32LE(at + 42);
    if (buf.readUInt32LE(local) !== 0x04034b50) throw new Error(`${name}: no local header`);
    const start = local + 30 + buf.readUInt16LE(local + 26) + buf.readUInt16LE(local + 28);
    const raw = buf.subarray(start, start + compressed);
    let data: Buffer;
    if (method === 8) data = compressed === 0 ? Buffer.alloc(0) : zlib.inflateRawSync(raw);
    else if (method === 0) data = Buffer.from(raw);
    else throw new Error(`${name}: compression method ${method}`);
    if (data.length !== size) throw new Error(`${name}: ${data.length} bytes, the zip says ${size}`);
    if (zlib.crc32(data) !== crc) throw new Error(`${name}: the CRC-32 does not match`);
    entries.push({ name, data, ...(unix ? { mode: external >>> 16 } : {}) });
    at = next;
  }
  return entries;
}

/** The same bytes from the same files where GNU tar is there (the release and CI): no owner, no time, in their order. */
function tar(out: string, dir: string, names: string[]): void {
  const gnu = /GNU tar/.test(execFileSync("tar", ["--version"], { encoding: "utf8" }));
  const args = gnu ? ["--sort=name", "--owner=0", "--group=0", "--numeric-owner", "--mtime=@0", "--use-compress-program=gzip -n"] : ["-z"];
  execFileSync("tar", [...args, "-cf", out, "-C", dir, ...names], { stdio: "inherit" });
}

export function pack(root = ROOT): Manifest {
  const version = gpuiVersion(root);
  const out = outDir(root);
  const native = path.join(root, NATIVE);
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(out, { recursive: true });

  const platforms = Object.keys(RELEASE_TARGETS).filter((p) => fs.existsSync(path.join(native, p, binaryName(p))));
  if (platforms.length === 0) throw new Error("no gasho-gpui built in native/: build it first (scripts/native.ts)");
  const missing = Object.keys(RELEASE_TARGETS).filter((p) => !platforms.includes(p));
  if (process.env.GASHO_NATIVE_REQUIRED === "1" && missing.length > 0) throw new Error(`no gasho-gpui built for ${missing.join(", ")} in native/`);
  const app = path.join(native, "darwin-arm64", APP_ZIP);
  const hasApp = platforms.includes("darwin-arm64") && fs.existsSync(app);
  if (process.env.GASHO_NATIVE_REQUIRED === "1" && !hasApp) throw new Error("no app built for darwin-arm64 in native/");

  // Only the programs built from this source.
  const source = sourceHash(root);
  const manifest: Manifest = { version, platforms: {} };
  const stage = path.join(out, ".stage");
  for (const platform of platforms) {
    const name = binaryName(platform);
    const stamp = path.join(native, platform, SOURCE_FILE);
    const built = fs.existsSync(stamp) ? fs.readFileSync(stamp, "utf8").trim() : undefined;
    if (built !== source) throw new Error(`native/${platform} was built from another source: build it again (scripts/native.ts)`);

    const file = archiveName(platform);
    if (file.endsWith(".zip")) {
      const licenses = LICENSES.map((l) => ({ name: l, data: fs.readFileSync(path.join(root, "assets", l)), mode: 0o644 }));
      fs.writeFileSync(path.join(out, file), zip([{ name, data: fs.readFileSync(path.join(native, platform, name)), mode: 0o755 }, ...licenses]));
    } else {
      const dir = path.join(stage, platform);
      fs.mkdirSync(dir, { recursive: true });
      fs.copyFileSync(path.join(native, platform, name), path.join(dir, name));
      // An artifact of GitHub Actions does not keep the mode.
      fs.chmodSync(path.join(dir, name), 0o755);
      for (const l of LICENSES) {
        fs.mkdirSync(path.dirname(path.join(dir, l)), { recursive: true });
        fs.copyFileSync(path.join(root, "assets", l), path.join(dir, l));
        fs.chmodSync(path.join(dir, l), 0o644);
      }
      tar(path.join(out, file), dir, archiveEntries(platform));
    }
    manifest.platforms[platform] = entry(path.join(out, file));
    if (platform === "darwin-arm64" && hasApp) {
      fs.copyFileSync(app, path.join(out, APP_ARCHIVE));
      manifest.platforms[APP_PLATFORM] = entry(path.join(out, APP_ARCHIVE));
    }
  }
  for (const platform of platforms) {
    const packages = path.join(native, platform, PACKAGES);
    for (const f of packagesIn(packages, version)) fs.copyFileSync(path.join(packages, f), path.join(out, f));
  }
  for (const platform of [APPIMAGE_PLATFORM, MSI_PLATFORM]) {
    const file = path.join(out, archiveName(platform));
    if (fs.existsSync(file)) manifest.platforms[platform] = entry(file);
  }
  fs.rmSync(stage, { recursive: true, force: true });
  fs.writeFileSync(path.join(out, MANIFEST), `${JSON.stringify(manifest, null, 2)}\n`);
  for (const [platform, p] of Object.entries(manifest.platforms)) console.log(`${platform}: ${p.file} ${p.size} bytes, sha256 ${p.sha256}`);
  console.log(`built gasho-gpui ${version} in ${path.relative(process.cwd(), out) || "."} (machines: ${platforms.join(", ")})`);
  return manifest;
}

if (import.meta.main) pack();
