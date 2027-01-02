// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Builds Gasho Canary's installer for Windows x64 (4rtofl/Gasho.Epic#2169) from native/windows-x64/gasho-gpui.exe (native.ts)
// into native/windows-x64/packages/:
//
//   gasho-canary-windows-x64.msi
//
// It installs for the user alone, and asks for no administrator: the app goes into %LOCALAPPDATA%\Programs\Gasho Canary,
// with an entry in the Start menu, and all its keys are in HKEY_CURRENT_USER. What is in the folder is what the packages of
// Linux have (packages.ts): the program, its licenses, `installed-by`, which tells the app that Windows Installer replaces it
// (crates/core/src/self_update/place.rs), and the latest gasho-daemon (daemon.ts).
//
// The app itself puts the gasho-daemon that came with it into the user's folder, and has it start with the sign-in: as the
// app first opens, or at the next sign-in, which the MSI has it asked at. Taken away, it takes that one away first. Both are
// in crates/core/src/server_setup/msi.rs, asked for by MSI_ARGS, and so is why the MSI does not start the first. A newer MSI takes the place of an older one in one transaction, which Windows Installer takes back when it
// fails; gasho-daemon is not taken away then.
//
// It is made with WiX 3.14 (MS-RL), which GitHub's Windows runners have: only the tool is used, and nothing of it is in
// the MSI. Later WiX ask those who build with them for a fee. The MSI is not signed.
import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { GASHO_CANARY, type MacApp, packageFiles, PACKAGES } from "./app.ts";
import { DAEMON_FOLDER, daemonPrograms, fetchDaemon } from "./daemon.ts";
import { binaryName, featuresOf, NATIVE, ROOT } from "./native.ts";
import { gpuiVersion, LICENSES } from "./pack.ts";
import { INSTALLED_BY, layOut } from "./packages.ts";

const PLATFORM = "windows-x64";
const PROGRAM = binaryName(PLATFORM);
/** What INSTALLED_BY says. */
export const MSI_INSTALLED_BY = "msi";
/** What the app is asked by the MSI (crates/core/src/server_setup/msi.rs). */
export const MSI_ARGS = { put: "--msi-put", remove: "--msi-remove" };

/** What the app writes beside itself once its gasho-daemon is seen to (crates/core/src/server_setup/this_machine.rs). */
export const MSI_DONE = "put-gasho-daemon";

/** The UpgradeCode, by which Windows knows the next MSI as one of the same app: it never changes. */
const UPGRADE_CODE = uuid(`${GASHO_CANARY.identifier}/msi`);

const NOT_REMOVED = [
  "gasho-daemon could not be removed. If a session's terminal still runs, end the session in Gasho Canary, and try again.",
  "gasho-daemon を取り除けませんでした。セッションのターミナルが動いているときは、Gasho Canary でセッションを終えてから、もう一度お試しください。",
].join("&#13;&#10;&#13;&#10;");
const NEWER_IS_THERE = "A newer Gasho Canary is installed already.&#13;&#10;&#13;&#10;新しい版の Gasho Canary が、すでに入っています。";

/** The UUID of `name` (version 5, RFC 9562): the same name has the same. */
function uuid(name: string): string {
  const url = Buffer.from("6ba7b8119dad11d180b400c04fd430c8", "hex");
  const b = crypto.createHash("sha1").update(url).update(name).digest().subarray(0, 16);
  b[6] = (b[6] & 0x0f) | 0x50;
  b[8] = (b[8] & 0x3f) | 0x80;
  return b.toString("hex").replace(/^(.{8})(.{4})(.{4})(.{4})(.{12})$/, "$1-$2-$3-$4-$5").toUpperCase();
}

/**
 * The app's version as Windows Installer can compare it, which takes y up to 255 alone, and z up to 65535: 1.190.0 is
 * 1.0.19000, and 1.690.2 is 1.1.19002. Gasho Canary's z stays below 100 (docs/release.md). What Windows shows among what is
 * installed is the app's own (wxs).
 */
export function msiVersion(version: string): string {
  const m = /^(\d{1,3})\.(\d{1,6})\.(\d{1,2})$/.exec(version);
  const [x, y, z] = m ? m.slice(1).map(Number) : [];
  if (!m || x > 255 || y >= 256 * 500) throw new Error(`an MSI cannot have the version ${version}`);
  return `${x}.${Math.floor(y / 500)}.${(y % 500) * 100 + z}`;
}

/** Lays the folder the MSI installs out in `dir`. */
export function layOutMsi(dir: string, { program, daemon, root = ROOT }: { program: string; daemon: string; root?: string }): void {
  layOut(dir, { program, daemon, by: MSI_INSTALLED_BY, name: PROGRAM, root });
}

const escaped = (text: string) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll('"', "&quot;");

/** WiX's source of the MSI of `app` in `version`, of the files in `dir` (layOutMsi). */
export function wxs(app: MacApp, version: string, dir: string, root = ROOT): string {
  const key = `Software\\4rtofl\\${app.name}`;
  const windows = "Software\\Microsoft\\Windows\\CurrentVersion";
  const value = (at: string, name: string, text: string | number) =>
    `<RegistryValue Root="HKCU" Key="${at}" Name="${name}" Type="${typeof text === "number" ? "integer" : "string"}" Value="${escaped(`${text}`)}"/>`;
  const bytes = fs.readdirSync(dir, { recursive: true, encoding: "utf8" }).reduce((sum, f) => sum + fs.statSync(path.join(dir, f)).size, 0);
  // What Windows shows among what is installed, in place of Windows Installer's own entry: that one has msiVersion, and may
  // be in HKEY_LOCAL_MACHINE, where the user cannot set it right.
  const shown = {
    DisplayName: app.name,
    DisplayVersion: version,
    DisplayIcon: "[#Program]",
    Publisher: "4rtofl",
    URLInfoAbout: "https://gasho.app",
    InstallLocation: "[AppFolder]",
    UninstallString: "MsiExec.exe /X[ProductCode]",
    QuietUninstallString: "MsiExec.exe /qn /X[ProductCode]",
    EstimatedSize: Math.ceil(bytes / 1024),
    NoModify: 1,
    NoRepair: 1,
  };
  const own = [
    value(`${windows}\\Run`, app.name, `"[#Program]" ${MSI_ARGS.put}`),
    ...Object.entries(shown).map(([name, text]) => value(`${windows}\\Uninstall\\${app.identifier}`, name, text)),
    `<RemoveFile Id="Done" Name="${MSI_DONE}" On="uninstall"/>`,
  ];
  let count = 0;
  const components: string[] = [];
  /** What is installed beside a folder's own files: each folder is a component, whose key is the user's, as all of it is. */
  const component = (folder: string, rel: string, inner: string[]) => {
    const id = `C${components.length}`;
    components.push(id);
    return [
      `<Component Id="${id}" Guid="${uuid(`${app.identifier}/msi/${version}/${rel}`)}">`,
      ...inner,
      `<RemoveFolder Id="R${id}" Directory="${folder}" On="uninstall"/>`,
      `<RegistryValue Root="HKCU" Key="${key}" Name="${id}" Type="integer" Value="1" KeyPath="yes"/>`,
      "</Component>",
    ];
  };
  const contents = (folder: string, rel: string): string[] => {
    const entries = fs.readdirSync(path.join(dir, rel), { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1));
    const files = entries.filter((e) => e.isFile()).map((e) => {
      const id = rel === "" && e.name === PROGRAM ? "Program" : `F${count++}`;
      return `<File Id="${id}" Name="${escaped(e.name)}" Source="${escaped(path.join(dir, rel, e.name))}"/>`;
    });
    if (rel === "") files.push(`<Shortcut Id="StartMenu" Directory="ProgramMenuFolder" Name="${app.name}" Target="[#Program]" WorkingDirectory="AppFolder" Icon="App.ico"/>`, ...own);
    const folders = entries.filter((e) => e.isDirectory()).flatMap((e) => {
      const id = `D${count++}`;
      return [`<Directory Id="${id}" Name="${escaped(e.name)}">`, ...contents(id, path.join(rel, e.name)), "</Directory>"];
    });
    return [...component(folder, rel || ".", files), ...folders];
  };
  const tree = contents("AppFolder", "");
  const above = component("ProgramsFolder", "..", []);
  return [
    '<?xml version="1.0" encoding="utf-8"?>',
    '<Wix xmlns="http://schemas.microsoft.com/wix/2006/wi">',
    `<Product Id="*" Name="${app.name}" Language="1033" Codepage="65001" Version="${msiVersion(version)}" Manufacturer="4rtofl" UpgradeCode="${UPGRADE_CODE}">`,
    `<Package InstallerVersion="500" Compressed="yes" InstallScope="perUser" Description="${app.name} ${version}"/>`,
    '<MediaTemplate EmbedCab="yes"/>',
    `<MajorUpgrade Schedule="afterInstallInitialize" DowngradeErrorMessage="${NEWER_IS_THERE}"/>`,
    `<Icon Id="App.ico" SourceFile="${escaped(path.join(root, app.icons, "gasho.ico"))}"/>`,
    '<Property Id="ARPSYSTEMCOMPONENT" Value="1"/>',
    // Its gasho-daemon is put in as it is, whatever the one before has of it.
    '<Property Id="REINSTALLMODE" Value="amus"/>',
    '<Directory Id="TARGETDIR" Name="SourceDir">',
    '<Directory Id="LocalAppDataFolder">',
    '<Directory Id="ProgramsFolder" Name="Programs">',
    `<Directory Id="AppFolder" Name="${app.name}">`,
    ...tree,
    "</Directory>",
    ...above,
    "</Directory>",
    "</Directory>",
    '<Directory Id="ProgramMenuFolder"/>',
    "</Directory>",
    `<Feature Id="App" Title="${app.name}" Level="1">`,
    ...components.map((id) => `<ComponentRef Id="${id}"/>`),
    "</Feature>",
    `<CustomAction Id="RemoveDaemon" FileKey="Program" ExeCommand="${MSI_ARGS.remove}" Return="check"/>`,
    "<InstallExecuteSequence>",
    '<Custom Action="RemoveDaemon" After="InstallValidate">REMOVE="ALL" AND NOT UPGRADINGPRODUCTCODE</Custom>',
    "</InstallExecuteSequence>",
    // What Windows Installer says when a program an MSI runs fails, which here is RemoveDaemon alone.
    `<UI><Error Id="1722">${NOT_REMOVED}</Error></UI>`,
    "</Product>",
    "</Wix>",
    "",
  ].join("\n");
}

/** WiX's `tool`, where its installer says it is, or on the PATH. */
function wix(tool: string, args: string[], cwd: string): void {
  const program = process.env.WIX ? path.join(process.env.WIX, "bin", `${tool}.exe`) : `${tool}.exe`;
  execFileSync(program, ["-nologo", ...args], { stdio: "inherit", cwd });
}

/** The files in the MSI `file`, each from the folder it installs: as Windows Installer itself reads them. */
function filesIn(file: string): string[] {
  const into = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-msi-"));
  try {
    execFileSync("msiexec.exe", ["/a", `"${file}"`, "/qn", `TARGETDIR="${into}"`], { windowsVerbatimArguments: true });
    return fs
      .readdirSync(into, { recursive: true, withFileTypes: true })
      .filter((e) => e.isFile())
      .map((e) => path.relative(path.join(into, "Programs", GASHO_CANARY.name), path.join(e.parentPath, e.name)));
  } finally {
    fs.rmSync(into, { recursive: true, force: true });
  }
}

/** Builds the MSI `out` of `program` and of the gasho-daemon in the folder `daemon`, on Windows. `quick` is for the
 * checks: packed less, in less time. */
export function buildMsi(app: MacApp, { program, daemon, version, out, root = ROOT, quick = false }: { program: string; daemon: string; version: string; out: string; root?: string; quick?: boolean }): void {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-msi-"));
  try {
    const dir = path.join(tmp, "app");
    layOutMsi(dir, { program, daemon, root });
    fs.writeFileSync(path.join(tmp, "app.wxs"), wxs(app, version, dir, root));
    wix("candle", ["-arch", "x64", "-out", "app.wixobj", "app.wxs"], tmp);
    fs.mkdirSync(path.dirname(out), { recursive: true });
    // ICE91 tells of each file that it is for one person alone, as all of it is to be.
    wix("light", ["-spdb", "-sice:ICE91", `-dcl:${quick ? "low" : "high"}`, "-out", out, "app.wixobj"], tmp);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
  const has = filesIn(out);
  const want = [PROGRAM, INSTALLED_BY, ...LICENSES, ...daemonPrograms(PLATFORM).map((p) => `${DAEMON_FOLDER}/${p}`)];
  const lacks = want.filter((f) => !has.includes(path.normalize(f)));
  if (lacks.length > 0) throw new Error(`${path.basename(out)} has no ${lacks.join(", ")}`);
  console.log(`${path.basename(out)} ${fs.statSync(out).size} bytes, ${version}`);
}

if (import.meta.main) {
  if (!featuresOf().includes("canary")) throw new Error("only Gasho Canary has an MSI (GASHO_NATIVE_FEATURES=canary)");
  const native = path.join(ROOT, NATIVE, PLATFORM);
  const program = path.join(native, PROGRAM);
  if (!fs.existsSync(program)) throw new Error(`no gasho-gpui built in native/${PLATFORM}: build it first (scripts/native.ts)`);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-msi-"));
  try {
    await fetchDaemon(PLATFORM, path.join(tmp, "daemon"));
    const version = gpuiVersion();
    const out = path.join(native, PACKAGES, packageFiles(GASHO_CANARY, version).msi);
    buildMsi(GASHO_CANARY, { program, daemon: path.join(tmp, "daemon"), version, out });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}
