// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Checks the files of a release that pack.ts built (or that were downloaded from one), as what reads them will:
//
//   - manifest.json has the version in Cargo.toml; with GASHO_NATIVE_REQUIRED=1 (the release job), an archive for each
//     of RELEASE_TARGETS and the one of macOS's app
//   - each archive is there, with the name, size and SHA-256 manifest.json says
//   - each archive has the program of its machine (gasho-gpui, or gasho-gpui.exe on Windows) at its top and the licenses
//     of pack.ts's LICENSES, and nothing else, but darwin-arm64-app's, which has Gasho.app or Gasho Canary.app alone: its Info.plist,
//     its program (executable), its icon, the licenses and a signature (app.ts, appProblems); a .zip has each entry's
//     CRC-32 checked too
//   - every archive is of the one app the release is of: Gasho, or Gasho Canary with GASHO_NATIVE_FEATURES=canary
//     (docs/canary.md). macOS's and Linux's gasho-gpui is told by the icon it carries (crates/core/src/app_icon.rs), Windows's by its
//     ProductName, and macOS's app by its name and bundle id too
//   - gasho-gpui.exe, read as Windows reads it (its PE headers and resources), opens no console window, and has the
//     version and the icon build.rs links: ProductName Gasho or Gasho Canary and the version in Cargo.toml, and
//     an icon of ID 1
//   - linux-x64's gasho-gpui needs no glibc newer than 2.35, Ubuntu 22.04's (elf.ts)
//   - on macOS, darwin-arm64's gasho-gpui, unpacked, has its designated requirement (`codesign -d -r-`) and flags said;
//     with GASHO_SIGNING_REQUIRED, its signature must be as sign.ts signs it: trial (CI's: the identifier, a certificate
//     and the hardened runtime) or developer-id (the release's, with APPLE_TEAM_ID: Developer ID of that team, the
//     identifier, the hardened runtime and Apple's timestamp, the same in every version). So has the app, unpacked from
//     its zip, which must pass `codesign --verify --strict` too, and for developer-id have the notarization's ticket
//     stapled to it (`stapler validate`) and be let through by Gatekeeper (`spctl --assess`)
//   - with GASHO_NATIVE_REQUIRED=1, Gasho Canary's has each of its packages (app.ts, packageFiles), and the AppImage is in
//     manifest.json; Gasho's has none. What is in Linux's is checked as they are made (packages.ts)
//   - on macOS, Gasho Canary's .dmg, opened as Finder does, has the app the .zip has, checked in the same way, and the
//     link to the Applications folder; the gasho-daemon in the app is signed, and for developer-id notarized; and the .dmg
//     has a signature of its own, and for developer-id a ticket stapled to it, and is let through by Gatekeeper
//
//   node scripts/check-release.ts [dir]      dir: dist/release by default
import { execFileSync, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { APP_PLATFORM, APPIMAGE_PLATFORM, appProblems, GASHO, GASHO_CANARY, macApp, type MacApp, MSI_PLATFORM, packageFiles } from "./app.ts";
import { DAEMON_FOLDER, DAEMON_PROGRAMS } from "./daemon.ts";
import { dmgIdentifier, withDmg } from "./dmg.ts";
import { glibcProblems } from "./elf.ts";
import { binaryName, featuresOf, RELEASE_TARGETS, ROOT } from "./native.ts";
import { designated, details, dmgProblems, IDENTIFIER, type SignedCode, signedProblems, staplerArgs } from "./sign.ts";
import { archiveEntries, archiveName, gpuiVersion, LICENSES, MANIFEST, type Manifest, OUT, packagesIn, readManifest, readZip, sha256 } from "./pack.ts";

const WINDOWS_PROGRAM = binaryName("windows-x64");

const MAC = "darwin-arm64";
const LINUX = "linux-x64";

/** What is wrong with the release in `dir`, against the source in `root`, as `env` asks: nothing when it is empty. */
export function check(dir: string, root = ROOT, env: NodeJS.ProcessEnv = process.env): string[] {
  const problems: string[] = [];
  const required = env.GASHO_SIGNING_REQUIRED ?? "";
  if (required !== "" && required !== "trial" && required !== "developer-id") problems.push(`GASHO_SIGNING_REQUIRED is ${required}: it is trial, developer-id or not set`);
  if (required === "developer-id" && !env.APPLE_TEAM_ID?.trim()) problems.push("GASHO_SIGNING_REQUIRED=developer-id needs APPLE_TEAM_ID");
  if (required !== "" && process.platform !== "darwin") problems.push(`GASHO_SIGNING_REQUIRED is checked on macOS only, not on ${process.platform}`);
  let manifest: Manifest;
  try {
    manifest = readManifest(dir);
  } catch (e) {
    return [`${MANIFEST}: ${(e as Error).message}`];
  }
  const version = gpuiVersion(root);
  const app = macApp(featuresOf(env));
  if (manifest.version !== version) problems.push(`${MANIFEST} says ${manifest.version}, not ${version}`);
  const platforms = Object.keys(manifest.platforms ?? {}).sort();
  const missing = [...Object.keys(RELEASE_TARGETS), APP_PLATFORM].filter((p) => !platforms.includes(p));
  if (env.GASHO_NATIVE_REQUIRED === "1" && missing.length > 0) problems.push(`no archive for ${missing.join(", ")}`);

  const packages = packagesIn(dir, version);
  if (app === GASHO) {
    if (packages.length > 0) problems.push(`it has ${packages.join(", ")}, which only Gasho Canary has`);
  } else if (env.GASHO_NATIVE_REQUIRED === "1") {
    const lacks = Object.values(packageFiles(app, version)).filter((f) => !packages.includes(f));
    if (lacks.length > 0) problems.push(`no package ${lacks.join(", ")}`);
  }
  const inManifest = [APPIMAGE_PLATFORM, MSI_PLATFORM];
  for (const platform of inManifest) {
    if (packages.includes(archiveName(platform)) !== platforms.includes(platform)) problems.push(`${MANIFEST} and the release do not both have ${platform}`);
  }

  for (const platform of platforms) {
    const p = manifest.platforms[platform];
    if (p.file !== archiveName(platform)) problems.push(`${platform}: the file is ${p.file}, not ${archiveName(platform)}`);
    const file = path.join(dir, p.file);
    if (!fs.existsSync(file)) {
      problems.push(`${platform}: ${p.file} is not there`);
      continue;
    }
    const size = fs.statSync(file).size;
    const hash = sha256(file);
    if (size !== p.size) problems.push(`${platform}: ${p.file} is ${size} bytes, ${MANIFEST} says ${p.size}`);
    if (hash !== p.sha256) problems.push(`${platform}: ${p.file} has sha256 ${hash}, ${MANIFEST} says ${p.sha256}`);
    if (inManifest.includes(platform)) {
      console.log(`${platform}: ${p.file} ${size} bytes, sha256 ${hash}`);
      continue;
    }
    if (platform === APP_PLATFORM) {
      try {
        const entries = readZip(fs.readFileSync(file));
        const found = appProblems(app, entries, version, LICENSES);
        const program = entries.find((e) => e.name === `${app.bundle}/Contents/MacOS/${binaryName(MAC)}`)?.data;
        if (program?.length) found.push(...editionProblems(program, MAC, app, root).map((problem) => `${app.bundle}'s ${problem}`));
        problems.push(...found.map((problem) => `${platform}: ${problem}`));
      } catch (e) {
        problems.push(`${platform}: ${p.file} cannot be read: ${(e as Error).message.split("\n")[0]}`);
        continue;
      }
      console.log(`${platform}: ${p.file} ${size} bytes, sha256 ${hash}`);
      if (process.platform === "darwin") problems.push(...appSignatureProblems(app, file, required, env.APPLE_TEAM_ID?.trim()));
      continue;
    }
    let names: string[];
    let exe: Buffer | undefined;
    let program: Buffer | undefined;
    try {
      if (p.file.endsWith(".zip")) {
        const entries = readZip(fs.readFileSync(file));
        names = entries.map((e) => e.name);
        exe = entries.find((e) => e.name === WINDOWS_PROGRAM)?.data;
      } else {
        names = execFileSync("tar", ["-tzf", file], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).split("\n").filter(Boolean).map((e) => e.replace(/^\.\//, ""));
        const name = binaryName(platform);
        if (names.includes(name)) program = execFileSync("tar", ["-xOzf", file, name], { maxBuffer: Infinity, stdio: ["ignore", "pipe", "pipe"] });
      }
    } catch (e) {
      problems.push(`${platform}: ${p.file} cannot be read: ${(e as Error).message.split("\n")[0]}`);
      continue;
    }
    const want = archiveEntries(platform);
    if (names.join(" ") !== want.join(" ")) problems.push(`${platform}: ${p.file} has ${names.join(", ") || "nothing"}, not ${want.join(", ")}`);
    if (exe) for (const problem of windowsProgramProblems(exe, version, app.name)) problems.push(`${platform}: ${WINDOWS_PROGRAM}: ${problem}`);
    if (program) for (const problem of editionProblems(program, platform, app, root)) problems.push(`${platform}: ${problem}`);
    if (program && platform === LINUX) for (const problem of glibcProblems(program)) problems.push(`${platform}: ${binaryName(LINUX)}: ${problem}`);
    console.log(`${platform}: ${p.file} ${size} bytes, sha256 ${hash}`);
    if (platform === MAC && process.platform === "darwin") problems.push(...macSignatureProblems(file, required, env.APPLE_TEAM_ID?.trim()));
  }
  const { dmg } = packageFiles(app, version);
  if (process.platform === "darwin" && packages.includes(dmg)) problems.push(...dmgSignatureProblems(app, path.join(dir, dmg), required, env.APPLE_TEAM_ID?.trim()));
  if ((required === "trial" || required === "developer-id") && process.platform === "darwin") {
    if (app !== GASHO && !packages.includes(dmg)) problems.push(`GASHO_SIGNING_REQUIRED=${required}, but there is no ${dmg}`);
    for (const platform of [MAC, APP_PLATFORM]) if (!platforms.includes(platform)) problems.push(`GASHO_SIGNING_REQUIRED=${required}, but there is no archive for ${platform}`);
  }
  return problems;
}

/** Unpacks darwin's archive and says the signature of its gasho-gpui; with required, what is wrong with it. */
function macSignatureProblems(archive: string, required: string, team: string | undefined): string[] {
  const into = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-gpui-release-"));
  try {
    execFileSync("tar", ["-xzf", archive, "-C", into]);
    return codeProblems(MAC, { file: path.join(into, binaryName(MAC)), identifier: IDENTIFIER }, required, team);
  } finally {
    fs.rmSync(into, { recursive: true, force: true });
  }
}

/** Unpacks the zip of macOS's `mac` as Finder does, and says its signature; with required, what is wrong with it. */
export function appSignatureProblems(mac: MacApp, zip: string, required: string, team: string | undefined): string[] {
  const into = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-gpui-release-"));
  try {
    execFileSync("ditto", ["-x", "-k", zip, into]);
    return bundleProblems(APP_PLATFORM, mac, path.join(into, mac.bundle), required, team);
  } finally {
    fs.rmSync(into, { recursive: true, force: true });
  }
}

/** Opens the .dmg of macOS's `mac` as Finder does, and says its signature and its app's; with required, what is wrong. */
export function dmgSignatureProblems(mac: MacApp, dmg: string, required: string, team: string | undefined): string[] {
  const name = path.basename(dmg);
  const problems = withDmg(dmg, (volume) => {
    const has = fs.readdirSync(volume).filter((f) => !f.startsWith(".")).sort();
    const want = ["Applications", mac.bundle];
    if (has.join("/") !== want.join("/")) return [`${name} has ${has.join(", ") || "nothing"}, not ${want.join(", ")}`];
    const to = fs.readlinkSync(path.join(volume, "Applications"));
    return [...(to === "/Applications" ? [] : [`${name}'s Applications is a link to ${to}`]), ...bundleProblems(name, mac, path.join(volume, mac.bundle), required, team)];
  });
  if (required !== "trial" && required !== "developer-id") return problems;
  problems.push(...dmgProblems(dmg, dmgIdentifier(mac), required, team).map((p) => `${name} is not signed as ${required}: ${p}`));
  const checks: [string, string[]][] = [["codesign", ["--verify", "--strict", "--verbose=2", dmg]]];
  // As a browser's download is assessed when it is opened.
  if (required === "developer-id") checks.push(["xcrun", staplerArgs("validate", dmg)], ["spctl", ["--assess", "--type", "open", "--context", "context:primary-signature", "--verbose=4", dmg]]);
  return [...problems, ...refusals(name, checks)];
}

/** Says the signature of the app `bundle` of macOS's `mac`, which came in `from`; with required, what is wrong with it, and
 * with the gasho-daemon in it, which its own release signed. */
function bundleProblems(from: string, mac: MacApp, bundle: string, required: string, team: string | undefined): string[] {
  const problems = codeProblems(from, { file: bundle, identifier: mac.identifier }, required, team);
  if (required !== "trial" && required !== "developer-id") return problems;
  const checks: [string, string[]][] = [["codesign", ["--verify", "--strict", "--verbose=2", bundle]]];
  if (required === "developer-id") checks.push(["xcrun", staplerArgs("validate", bundle)], ["spctl", ["--assess", "--type", "execute", "--verbose=4", bundle]]);
  const daemon = path.join(bundle, "Contents/Resources", DAEMON_FOLDER);
  for (const program of fs.existsSync(daemon) ? DAEMON_PROGRAMS : []) {
    const file = path.join(daemon, program);
    checks.push(["codesign", ["--verify", "--strict", "--verbose=2", file]]);
    // Apple is asked: no ticket can be stapled to a lone program.
    if (required === "developer-id") checks.push(["codesign", ["--verify", "--verbose=2", "--check-notarization", "-R=notarized", file]]);
  }
  return [...problems, ...refusals(from, checks)];
}

/** Runs each of `checks`, whose last argument is the file it is about, and says what refuses it. */
function refusals(from: string, checks: [string, string[]][]): string[] {
  return checks.flatMap(([command, args]) => {
    const r = spawnSync(command, args, { encoding: "utf8" });
    const said = `${r.stdout ?? ""}${r.stderr ?? ""}`.trim().replaceAll("\n", "; ");
    const ran = [command, ...args.slice(0, -1)].join(" ");
    if (r.status === 0) {
      console.log(`${from}: ${ran}: ${said}`);
      return [];
    }
    return [`${from}: ${ran} refuses ${path.basename(args.at(-1)!)}: ${said || r.error?.message || `exit ${r.status}`}`];
  });
}

/** The icon the program of `platform` carries as `app` (crates/core/src/app_icon.rs), from the root of the source. */
function iconOf(app: MacApp, platform: string): string {
  return path.posix.join(app.icons, platform.startsWith("darwin-") ? "icon-mac-256.png" : "icon-256.png");
}

/** What is wrong with macOS's or Linux's program as that of `app`, told by the icon in it: nothing else in the program says
 * from outside which of the two apps it is. */
function editionProblems(program: Buffer, platform: string, app: MacApp, root: string): string[] {
  const has = (a: MacApp) => program.includes(fs.readFileSync(path.join(root, iconOf(a, platform))));
  const other = app === GASHO ? GASHO_CANARY : GASHO;
  const name = binaryName(platform);
  if (has(other)) return [`${name} has the icon of ${other.name} (${iconOf(other, platform)}): it is ${other.name}, not ${app.name}`];
  if (!has(app)) return [`${name} does not have the icon of ${app.name} (${iconOf(app, platform)})`];
  return [];
}

/** Says the signature of a program or an app of the archive of `platform`; with required, what is wrong with it. */
function codeProblems(platform: string, { file, identifier }: SignedCode, required: string, team: string | undefined): string[] {
  const name = path.basename(file);
  try {
    console.log(`${platform}: ${name} ${designated(file) ?? "has no designated requirement"}`);
    console.log(`${platform}: ${name} ${details(file).split("\n").filter((l) => /^(CodeDirectory|Authority|Timestamp|TeamIdentifier)/.test(l)).join("; ")}`);
  } catch (e) {
    const problem = `${platform}: ${name}'s signature cannot be read: ${(e as Error).message.split("\n")[0]}`;
    if (required !== "") return [problem];
    console.log(problem);
    return [];
  }
  if (required !== "trial" && required !== "developer-id") return [];
  return signedProblems(file, identifier, required, { team }).map((p) => `${platform}: ${name} is not signed as ${required}: ${p}`);
}

/** The subsystem of a Windows program that opens no console window (IMAGE_SUBSYSTEM_WINDOWS_GUI), and the one that does. */
const GUI = 2;
const CONSOLE = 3;
/** The resource types of the version (RT_VERSION) and of an icon as Explorer and LoadImageW find it (RT_GROUP_ICON). */
const RT_VERSION = 16;
const RT_GROUP_ICON = 14;

/** What is wrong with `exe` as the Windows program of the release of `version` and `product`, the name Explorer shows
 * (Gasho, or Gasho Canary): nothing when it is empty. */
export function windowsProgramProblems(exe: Buffer, version: string, product = "Gasho"): string[] {
  let pe: PortableExecutable;
  try {
    pe = readPortableExecutable(exe);
  } catch (e) {
    return [`cannot be read as a Windows program: ${(e as Error).message}`];
  }
  const problems: string[] = [];
  if (pe.subsystem !== GUI) {
    const name = pe.subsystem === CONSOLE ? " (console)" : "";
    problems.push(`its subsystem is ${pe.subsystem}${name}, not ${GUI} (GUI): it opens a console window`);
  }
  try {
    const info = pe.resource(RT_VERSION, 1);
    if (!info) {
      problems.push("it has no version information (VERSIONINFO)");
    } else {
      const { numbers, strings } = readVersionInfo(info);
      const plain = version.split(/[-+]/)[0].split(".").map(Number);
      const wantNumbers = [...plain, 0].join(".");
      if (numbers !== wantNumbers) problems.push(`its file version is ${numbers}, not ${wantNumbers}`);
      const want: Record<string, string> = { ProductName: product, ProductVersion: version, FileVersion: version };
      for (const [key, value] of Object.entries(want)) {
        if (strings[key] !== value) problems.push(`its ${key} is ${strings[key] === undefined ? "missing" : JSON.stringify(strings[key])}, not ${JSON.stringify(value)}`);
      }
    }
    if (!pe.resource(RT_GROUP_ICON, 1)) problems.push("it has no icon of ID 1, the one GPUI gives the window and the taskbar");
  } catch (e) {
    problems.push(`its resources cannot be read: ${(e as Error).message}`);
  }
  return problems;
}

interface PortableExecutable {
  subsystem: number;
  /** The data of the resource of `type` and `id`, in its first language. */
  resource(type: number, id: number): Buffer | undefined;
}

/** The headers and the resources of a Windows program (PE32 or PE32+), as the PE format lays them out. */
function readPortableExecutable(buf: Buffer): PortableExecutable {
  if (buf.length < 0x40 || buf.readUInt16LE(0) !== 0x5a4d) throw new Error("no MZ header");
  const pe = buf.readUInt32LE(0x3c);
  if (buf.readUInt32LE(pe) !== 0x00004550) throw new Error("no PE signature");
  const coff = pe + 4;
  const sectionCount = buf.readUInt16LE(coff + 2);
  const optional = coff + 20;
  const magic = buf.readUInt16LE(optional);
  if (magic !== 0x10b && magic !== 0x20b) throw new Error(`an optional header of magic 0x${magic.toString(16)}`);
  const wide = magic === 0x20b;
  const subsystem = buf.readUInt16LE(optional + 68);
  const directoryCount = buf.readUInt32LE(optional + (wide ? 108 : 92));
  const directories = optional + (wide ? 112 : 96);
  // The third directory: the resources.
  const resourceRva = directoryCount > 2 ? buf.readUInt32LE(directories + 2 * 8) : 0;
  const sections = optional + buf.readUInt16LE(coff + 16);
  const offset = (rva: number): number => {
    for (let i = 0; i < sectionCount; i++) {
      const s = sections + i * 40;
      const va = buf.readUInt32LE(s + 12);
      const size = Math.max(buf.readUInt32LE(s + 8), buf.readUInt32LE(s + 16));
      if (rva >= va && rva < va + size) return rva - va + buf.readUInt32LE(s + 20);
    }
    throw new Error(`no section has the address 0x${rva.toString(16)}`);
  };
  const root = resourceRva === 0 ? undefined : offset(resourceRva);
  /** The entry of `id` in the resource directory at `dir` (from the start of the resources), or with no id the first. */
  const entry = (dir: number, id?: number): number | undefined => {
    const at = root! + dir;
    const count = buf.readUInt16LE(at + 12) + buf.readUInt16LE(at + 14);
    for (let i = 0; i < count; i++) {
      const name = buf.readUInt32LE(at + 16 + i * 8);
      if (id === undefined || name === id) return buf.readUInt32LE(at + 20 + i * 8);
    }
    return undefined;
  };
  const SUBDIRECTORY = 0x80000000;
  return {
    subsystem,
    resource(type, id) {
      if (root === undefined) return undefined;
      const types = entry(0, type);
      if (types === undefined || !(types & SUBDIRECTORY)) return undefined;
      const ids = entry(types & ~SUBDIRECTORY, id);
      if (ids === undefined || !(ids & SUBDIRECTORY)) return undefined;
      const language = entry(ids & ~SUBDIRECTORY);
      if (language === undefined || language & SUBDIRECTORY) return undefined;
      const data = root + language;
      const start = offset(buf.readUInt32LE(data));
      const end = start + buf.readUInt32LE(data + 4);
      if (end > buf.length) throw new Error(`the resource ${type}/${id} runs past the end of the file`);
      return buf.subarray(start, end);
    },
  };
}

/** The file version (VS_FIXEDFILEINFO) and the strings (StringFileInfo, of its first table) of a VERSIONINFO resource. */
function readVersionInfo(info: Buffer): { numbers: string; strings: Record<string, string> } {
  const root = versionNode(info, 0);
  if (root.key !== "VS_VERSION_INFO") throw new Error(`the version information starts with ${JSON.stringify(root.key)}`);
  if (root.value.length < 16 || root.value.readUInt32LE(0) !== 0xfeef04bd) throw new Error("no fixed file information");
  const ms = root.value.readUInt32LE(8);
  const ls = root.value.readUInt32LE(12);
  const numbers = [ms >>> 16, ms & 0xffff, ls >>> 16, ls & 0xffff].join(".");
  const table = root.children.find((c) => c.key === "StringFileInfo")?.children[0];
  const strings = Object.fromEntries((table?.children ?? []).map((c) => [c.key, c.value.toString("utf16le").replace(/\0+$/, "")]));
  return { numbers, strings };
}

interface VersionNode {
  key: string;
  value: Buffer;
  children: VersionNode[];
}

/** The node of VERSIONINFO at `at`: its length, the length of its value (in characters when it is text), its type, its key, then its value and its children, each on 4 bytes. */
function versionNode(buf: Buffer, at: number): VersionNode {
  const align = (n: number) => (n + 3) & ~3;
  const end = at + buf.readUInt16LE(at);
  if (end > buf.length || end < at + 6) throw new Error(`a node of the version information at ${at} is ${end - at} bytes`);
  const text = buf.readUInt16LE(at + 4) === 1;
  let keyEnd = at + 6;
  while (keyEnd + 1 < end && buf.readUInt16LE(keyEnd) !== 0) keyEnd += 2;
  const key = buf.toString("utf16le", at + 6, keyEnd);
  const valueStart = align(keyEnd + 2);
  const valueEnd = Math.min(end, valueStart + buf.readUInt16LE(at + 2) * (text ? 2 : 1));
  const children: VersionNode[] = [];
  for (let child = align(valueEnd); child + 6 <= end; ) {
    const node = versionNode(buf, child);
    children.push(node);
    child = align(child + buf.readUInt16LE(child));
  }
  return { key, value: buf.subarray(valueStart, valueEnd), children };
}

if (import.meta.main) {
  const dir = path.resolve(process.argv[2] ?? OUT);
  const problems = check(dir);
  if (problems.length > 0) {
    for (const p of problems) console.error(`✗ ${p}`);
    process.exit(1);
  }
  console.log(`✓ gasho-gpui ${gpuiVersion()}: ${Object.keys(readManifest(dir).platforms).sort().join(", ")}`);
}
