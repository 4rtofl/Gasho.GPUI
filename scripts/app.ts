// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Gasho Canary.app, the macOS app of gasho-gpui (4rtofl/Gasho.Epic#1441): Finder opens a program that is in no app in
// Terminal, so that a window of the shell comes with the app's own. As Gasho.Installer's macos/scripts/bundle.sh:
//
//   Gasho Canary.app/Contents/
//     Info.plist                    the name, the bundle id (src/edition.rs's BUNDLE_ID), the version and the icon
//     MacOS/gasho-gpui              the program
//     Resources/gasho.icns          the icon of Finder and the Dock (assets/icon-canary)
//     Resources/licenses/           the licenses of the fonts and the icon, as every archive has them (pack.ts)
//     _CodeSignature/, CodeResources   the signature, and the ticket of the notarization stapled to it (sign.ts)
//
// native.ts puts it together, has it signed and zips it on a Mac; pack.ts puts that zip into the release as it is, and
// check-release.ts reads it with appProblems. Only Gasho Canary has an app: Gasho's comes with 4rtofl/Gasho.Epic#1017.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { readIcns } from "./icns.ts";

/** The app's name and its bundle id, src/edition.rs's of Gasho Canary (app.test.ts). The id never changes: the
 * signature's designated requirement names it. */
export const APP_NAME = "Gasho Canary";
export const APP_IDENTIFIER = "org.4rtofl.gasho-gpui-canary";
export const APP = `${APP_NAME}.app`;
/** What the app is in manifest.json's platforms, and its file. Gasho.Installer reads both. */
export const APP_PLATFORM = "darwin-arm64-app";
export const APP_ARCHIVE = "gasho-gpui-darwin-arm64.zip";
/** The app's zip beside the program in native/darwin-arm64/. */
export const APP_ZIP = "app.zip";

const EXECUTABLE = "gasho-gpui";
const ICON = "gasho.icns";

/** The values of Info.plist that check-release.ts asks for, in the app of `version`. */
function plistValues(version: string): Record<string, string> {
  return {
    CFBundlePackageType: "APPL",
    CFBundleExecutable: EXECUTABLE,
    CFBundleIdentifier: APP_IDENTIFIER,
    CFBundleShortVersionString: version,
    CFBundleVersion: version,
    CFBundleIconFile: ICON,
  };
}

/** The app's Info.plist, as XML: Gasho.Installer reads the bundle id and the version from its text. */
export function infoPlist(version: string): string {
  const strings = {
    ...plistValues(version),
    CFBundleName: APP_NAME,
    CFBundleDisplayName: APP_NAME,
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

/** Puts the app of `program` together in `dir`, not signed yet, with the icon and the licenses of `root`'s assets. */
export function makeApp({ program, dir, version, root }: { program: string; dir: string; version: string; root: string }): string {
  const app = path.join(dir, APP);
  const contents = path.join(app, "Contents");
  const resources = path.join(contents, "Resources");
  fs.rmSync(app, { recursive: true, force: true });
  fs.mkdirSync(path.join(contents, "MacOS"), { recursive: true });
  fs.mkdirSync(path.join(resources, "licenses"), { recursive: true });
  const put = (from: string, to: string, mode: number) => {
    fs.copyFileSync(from, to);
    fs.chmodSync(to, mode);
  };
  fs.writeFileSync(path.join(contents, "Info.plist"), infoPlist(version), { mode: 0o644 });
  put(program, path.join(contents, "MacOS", EXECUTABLE), 0o755);
  put(path.join(root, "assets/icon-canary", ICON), path.join(resources, ICON), 0o644);
  // All of assets/licenses, which has the licenses of what the program carries: check-release.ts asks for pack.ts's
  // LICENSES by name.
  const licenses = path.join(root, "assets/licenses");
  for (const l of fs.readdirSync(licenses)) put(path.join(licenses, l), path.join(resources, "licenses", l), 0o644);
  return app;
}

/** Zips the app with macOS's ditto, only the files without their extended attributes (they would go to a __MACOSX folder
 * beside it): the signature and the stapled ticket are files of the app. */
export function zipApp(app: string, zip: string): void {
  fs.rmSync(zip, { force: true });
  execFileSync("ditto", ["-c", "-k", "--norsrc", "--noextattr", "--noqtn", "--noacl", "--keepParent", app, zip], { stdio: "inherit" });
}

/** What is wrong with the entries of the app's zip (pack.ts's readZip), of `version` and with `licenses`: nothing when it
 * is empty. Whether its signature holds is checked on a Mac alone (check-release.ts). */
export function appProblems(entries: { name: string; data: Buffer; mode?: number }[], version: string, licenses: string[]): string[] {
  const problems: string[] = [];
  const others = entries.filter((e) => !e.name.startsWith(`${APP}/`)).map((e) => e.name);
  if (others.length > 0) problems.push(`it has ${others.slice(0, 5).join(", ")} beside ${APP}`);
  const find = (rel: string) => entries.find((e) => e.name === `${APP}/${rel}`);

  const plist = find("Contents/Info.plist");
  if (!plist) {
    problems.push(`${APP} has no Contents/Info.plist`);
  } else if (!plist.data.toString("latin1", 0, 5).startsWith("<?xml")) {
    // Not a binary one: Gasho.Installer reads it as text.
    problems.push(`${APP}'s Contents/Info.plist is not XML`);
  } else {
    const text = plist.data.toString("utf8");
    for (const [key, want] of Object.entries(plistValues(version))) {
      const value = plistString(text, key);
      if (value !== want) problems.push(`${APP}'s ${key} is ${value === undefined ? "missing" : JSON.stringify(value)}, not ${JSON.stringify(want)}`);
    }
  }

  const program = `Contents/MacOS/${EXECUTABLE}`;
  const executable = find(program);
  // The zip says no mode when it was not made on Unix: the program would not be executable once it is unpacked.
  const mode = executable?.mode ?? 0;
  const type = mode & 0o170000;
  if (!executable) problems.push(`${APP} has no ${program}`);
  else if (type !== 0 && type !== 0o100000) problems.push(`${APP}'s ${program} is not a file`);
  else if (executable.data.length === 0) problems.push(`${APP}'s ${program} is empty`);
  else if ((mode & 0o111) !== 0o111) problems.push(`${APP}'s ${program} is not executable`);

  const icon = find(`Contents/Resources/${ICON}`);
  if (!icon) {
    problems.push(`${APP} has no Contents/Resources/${ICON}, the icon its Info.plist names`);
  } else {
    try {
      readIcns(icon.data);
    } catch (e) {
      problems.push(`${APP}'s Contents/Resources/${ICON} cannot be read: ${(e as Error).message}`);
    }
  }
  for (const l of licenses) if (!find(`Contents/Resources/${l}`)) problems.push(`${APP} has no Contents/Resources/${l}`);
  if (!find("Contents/_CodeSignature/CodeResources")) problems.push(`${APP} is not signed: it has no Contents/_CodeSignature/CodeResources`);
  return problems;
}
