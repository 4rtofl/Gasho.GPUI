// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Gasho.app and Gasho Canary.app, the macOS apps of gasho-gpui (4rtofl/Gasho.Epic#1441, 4rtofl/Gasho.GPUI#776): Finder
// opens a program that is in no app in Terminal, so that a window of the shell comes with the app's own. As
// Gasho.Installer's macos/scripts/bundle.sh:
//
//   Gasho.app/Contents/ (or Gasho Canary.app/Contents/)
//     Info.plist                    the name, the bundle id (crates/core/src/edition.rs's BUNDLE_ID), the version and the icon
//     MacOS/gasho-gpui              the program
//     Resources/gasho.icns          the icon of Finder and the Dock (assets/icon, or assets/icon-canary)
//     Resources/licenses/           the licenses of the fonts and the icon, as every archive has them (pack.ts)
//     Resources/gasho-daemon/       in Gasho Canary alone, the gasho-daemon that comes with it (daemon.ts), signed and
//                                   notarized by its own release. Among the resources, as not all of it is code: in the
//                                   folders for code, codesign asks every file for a signature
//     _CodeSignature/, CodeResources   the signature, and the ticket of the notarization stapled to it (sign.ts)
//
// native.ts puts it together, has it signed and zips it on a Mac; pack.ts puts that zip into the release as it is, and
// check-release.ts reads it with appProblems. Gasho Canary's goes into a .dmg too (dmg.ts).
//
// What the packages of each app are called is here too (packageFiles).
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { DAEMON_FOLDER, DAEMON_PROGRAMS } from "./daemon.ts";
import { readIcns } from "./icns.ts";

/** One of the two apps (docs/canary.md), as crates/core/src/edition.rs has it (app.test.ts). */
export interface MacApp {
  name: string;
  /** The app's folder. */
  bundle: string;
  /** Its bundle id, which never changes: the signature's designated requirement names it. */
  identifier: string;
  /** The name of its package, of the package's folder and of its command on Linux (edition.rs's PACKAGE). */
  package: string;
  /** The windows' app_id on Linux, and the name of the desktop entry and the icon (edition.rs's APP_ID). */
  id: string;
  /** Where its icons are. The program carries icon-256.png on Linux, and icon-mac-256.png on macOS. */
  icons: string;
}
export const GASHO: MacApp = { name: "Gasho", bundle: "Gasho.app", identifier: "org.4rtofl.gasho-gpui", package: "gasho", id: "gasho-gpui", icons: "assets/icon" };
export const GASHO_CANARY: MacApp = { name: "Gasho Canary", bundle: "Gasho Canary.app", identifier: "org.4rtofl.gasho-gpui-canary", package: "gasho-canary", id: "gasho-gpui-canary", icons: "assets/icon-canary" };

/** The app built with the cargo features `features` (native.ts, featuresOf). */
export function macApp(features: string[]): MacApp {
  return features.includes("canary") ? GASHO_CANARY : GASHO;
}

/** What the app is in manifest.json's platforms, and its file. Gasho.Installer reads both. */
export const APP_PLATFORM = "darwin-arm64-app";
export const APP_ARCHIVE = "gasho-gpui-darwin-arm64.zip";
/** The app's zip beside the program in native/darwin-arm64/. */
export const APP_ZIP = "app.zip";

/** The folder of a build's packages, beside its program in native/<platform>/. Only Gasho Canary has any. */
export const PACKAGES = "packages";
/** The AppImage in manifest.json's platforms: an app that is one updates itself by it. */
export const APPIMAGE_PLATFORM = "linux-x64-appimage";
/** The MSI there: an app that Windows Installer put in place has it replaced by this one. */
export const MSI_PLATFORM = "windows-x64-msi";

export interface PackageFiles {
  deb: string;
  rpm: string;
  archlinux: string;
  appimage: string;
  /** What Homebrew unpacks on Linux. */
  brew: string;
  dmg: string;
  msi: string;
}

/** The file of each package of `app` in `version`. The last four are named without it, for a link that stays. */
export function packageFiles({ package: name }: MacApp, version: string): PackageFiles {
  return {
    deb: `${name}_${version}_amd64.deb`,
    rpm: `${name}-${version}-1.x86_64.rpm`,
    archlinux: `${name}-${version}-1-x86_64.pkg.tar.zst`,
    appimage: `${name}-linux-x64.AppImage`,
    brew: `${name}-linux-x64.tar.gz`,
    dmg: `${name}-darwin-arm64.dmg`,
    msi: `${name}-windows-x64.msi`,
  };
}

/** The name of the desktop entry and the icon that Homebrew puts on Linux, in the folders where the app puts its own by
 * `app.id` (crates/core/src/app_icon.rs, which knows this name too). */
export const homebrewId = (app: MacApp) => `${app.id}-homebrew`;

const EXECUTABLE = "gasho-gpui";
const ICON = "gasho.icns";

/** The values of Info.plist that check-release.ts asks for, in `app` of `version`. */
function plistValues(app: MacApp, version: string): Record<string, string> {
  return {
    CFBundlePackageType: "APPL",
    CFBundleExecutable: EXECUTABLE,
    CFBundleIdentifier: app.identifier,
    CFBundleShortVersionString: version,
    CFBundleVersion: version,
    CFBundleIconFile: ICON,
  };
}

/** The app's Info.plist, as XML: Gasho.Installer reads the bundle id and the version from its text. */
export function infoPlist(app: MacApp, version: string): string {
  const strings = {
    ...plistValues(app, version),
    CFBundleName: app.name,
    CFBundleDisplayName: app.name,
    CFBundleInfoDictionaryVersion: "6.0",
    NSHumanReadableCopyright: "© 2026 4rtofl (MPL-2.0)",
  };
  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
${Object.entries(strings).map(([key, value]) => `  <key>${key}</key>\n  <string>${value}</string>\n`).join("")}  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
`;
}

/** The value of `key` in the text of an XML Info.plist, when it is a string. */
export function plistString(text: string, key: string): string | undefined {
  return new RegExp(`<key>${key}</key>\\s*<string>([^<]*)</string>`).exec(text)?.[1];
}

/** Puts `app` of `program` together in `dir`, not signed yet, with the icon and the licenses of `root`'s assets, and with the
 * gasho-daemon unpacked in the folder `daemon`, if one comes with it. */
export function makeApp({ app, program, dir, version, root, daemon }: { app: MacApp; program: string; dir: string; version: string; root: string; daemon?: string }): string {
  const bundle = path.join(dir, app.bundle);
  const contents = path.join(bundle, "Contents");
  const resources = path.join(contents, "Resources");
  fs.rmSync(bundle, { recursive: true, force: true });
  fs.mkdirSync(path.join(contents, "MacOS"), { recursive: true });
  fs.mkdirSync(path.join(resources, "licenses"), { recursive: true });
  const put = (from: string, to: string, mode: number) => {
    fs.copyFileSync(from, to);
    fs.chmodSync(to, mode);
  };
  fs.writeFileSync(path.join(contents, "Info.plist"), infoPlist(app, version), { mode: 0o644 });
  put(program, path.join(contents, "MacOS", EXECUTABLE), 0o755);
  put(path.join(root, app.icons, ICON), path.join(resources, ICON), 0o644);
  // All of assets/licenses, which has the licenses of what the program carries: check-release.ts asks for pack.ts's
  // LICENSES by name.
  const licenses = path.join(root, "assets/licenses");
  for (const l of fs.readdirSync(licenses)) put(path.join(licenses, l), path.join(resources, "licenses", l), 0o644);
  if (daemon) fs.cpSync(daemon, path.join(resources, DAEMON_FOLDER), { recursive: true });
  return bundle;
}

/** Zips the app with macOS's ditto, only the files without their extended attributes (they would go to a __MACOSX folder
 * beside it): the signature and the stapled ticket are files of the app. */
export function zipApp(app: string, zip: string): void {
  fs.rmSync(zip, { force: true });
  execFileSync("ditto", ["-c", "-k", "--norsrc", "--noextattr", "--noqtn", "--noacl", "--keepParent", app, zip], { stdio: "inherit" });
}

/** What is wrong with the entries of the zip of `app` (pack.ts's readZip), of `version` and with `licenses`: nothing when it
 * is empty. Whether its signature holds is checked on a Mac alone (check-release.ts). */
export function appProblems(app: MacApp, entries: { name: string; data: Buffer; mode?: number }[], version: string, licenses: string[]): string[] {
  const problems: string[] = [];
  const { bundle } = app;
  const others = entries.filter((e) => !e.name.startsWith(`${bundle}/`)).map((e) => e.name);
  if (others.length > 0) problems.push(`it has ${others.slice(0, 5).join(", ")} beside ${bundle}`);
  const find = (rel: string) => entries.find((e) => e.name === `${bundle}/${rel}`);

  const plist = find("Contents/Info.plist");
  if (!plist) {
    problems.push(`${bundle} has no Contents/Info.plist`);
  } else if (!plist.data.toString("latin1", 0, 5).startsWith("<?xml")) {
    // Not a binary one: Gasho.Installer reads it as text.
    problems.push(`${bundle}'s Contents/Info.plist is not XML`);
  } else {
    const text = plist.data.toString("utf8");
    for (const [key, want] of Object.entries(plistValues(app, version))) {
      const value = plistString(text, key);
      if (value !== want) problems.push(`${bundle}'s ${key} is ${value === undefined ? "missing" : JSON.stringify(value)}, not ${JSON.stringify(want)}`);
    }
  }

  const program = `Contents/MacOS/${EXECUTABLE}`;
  const executable = find(program);
  // The zip says no mode when it was not made on Unix: the program would not be executable once it is unpacked.
  const mode = executable?.mode ?? 0;
  const type = mode & 0o170000;
  if (!executable) problems.push(`${bundle} has no ${program}`);
  else if (type !== 0 && type !== 0o100000) problems.push(`${bundle}'s ${program} is not a file`);
  else if (executable.data.length === 0) problems.push(`${bundle}'s ${program} is empty`);
  else if ((mode & 0o111) !== 0o111) problems.push(`${bundle}'s ${program} is not executable`);

  const icon = find(`Contents/Resources/${ICON}`);
  if (!icon) {
    problems.push(`${bundle} has no Contents/Resources/${ICON}, the icon its Info.plist names`);
  } else {
    try {
      readIcns(icon.data);
    } catch (e) {
      problems.push(`${bundle}'s Contents/Resources/${ICON} cannot be read: ${(e as Error).message}`);
    }
  }
  for (const l of licenses) if (!find(`Contents/Resources/${l}`)) problems.push(`${bundle} has no Contents/Resources/${l}`);
  const daemon = entries.filter((e) => e.name.startsWith(`${bundle}/Contents/Resources/${DAEMON_FOLDER}/`));
  if (app === GASHO && daemon.length > 0) problems.push(`${bundle} has a gasho-daemon, which comes with Gasho Canary alone`);
  for (const name of app === GASHO ? [] : DAEMON_PROGRAMS) {
    const entry = find(`Contents/Resources/${DAEMON_FOLDER}/${name}`);
    if (!entry) problems.push(`${bundle} has no Contents/Resources/${DAEMON_FOLDER}/${name}`);
    else if (((entry.mode ?? 0) & 0o111) !== 0o111) problems.push(`${bundle}'s ${name} is not executable`);
  }
  // An app updating itself refuses the whole zip for one link in it (self_update/unpack.rs).
  const links = entries.filter((e) => e !== executable && ![0, 0o100000, 0o040000].includes((e.mode ?? 0) & 0o170000));
  if (links.length > 0) problems.push(`${bundle} has ${links[0].name}, neither a file nor a folder: no app could update itself to it`);
  if (!find("Contents/_CodeSignature/CodeResources")) problems.push(`${bundle} is not signed: it has no Contents/_CodeSignature/CodeResources`);
  return problems;
}
