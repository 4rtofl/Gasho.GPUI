// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Gasho Canary.app, as app.ts puts it together and what check-release.ts refuses of it, on a stand-in of fake-app.ts:
// node --test scripts/*.test.ts. How a Mac signs and zips it is in sign.test.ts.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { APP, APP_IDENTIFIER, APP_NAME, appProblems, plistString } from "./app.ts";
import { type FakeEntry, fakeApp } from "./fake-app.ts";
import { readIcns, writeIcns } from "./icns.ts";
import { makesApp, ROOT } from "./native.ts";
import { LICENSES } from "./pack.ts";

const PLIST = `${APP}/Contents/Info.plist`;
const PROGRAM = `${APP}/Contents/MacOS/gasho-gpui`;
const ICON = `${APP}/Contents/Resources/gasho.icns`;

const problems = (entries: FakeEntry[], version = "1.8.0") => appProblems(entries, version, LICENSES);
/** The app with the entry `name` changed by `change`, or without it. */
const changed = (name: string, change?: (e: FakeEntry) => Partial<FakeEntry>) =>
  fakeApp().flatMap((e) => (e.name !== name ? [e] : change ? [{ ...e, ...change(e) }] : []));
const plistWith = (from: string, to: string) => {
  const app = changed(PLIST, (e) => {
    const text = e.data.toString("utf8");
    assert.ok(text.includes(from), `Info.plist has ${from}`);
    return { data: Buffer.from(text.replace(from, to)) };
  });
  return problems(app);
};

test("the app is Gasho Canary's: the name and the bundle id of src/edition.rs", () => {
  const edition = fs.readFileSync(path.join(ROOT, "src/edition.rs"), "utf8");
  const canary = /#\[cfg\(feature = "canary"\)\]\nmod this \{([\s\S]*?)\n\}/.exec(edition)?.[1] ?? "";
  assert.ok(canary.includes(`pub const NAME: &str = "${APP_NAME}";`));
  assert.ok(canary.includes(`pub const BUNDLE_ID: &str = "${APP_IDENTIFIER}";`));
  assert.equal(APP, "Gasho Canary.app");
});

test("only the Gasho Canary of macOS is made an app, until each app is released apart", () => {
  assert.equal(makesApp("darwin-arm64", ["canary"]), true);
  assert.equal(makesApp("darwin-arm64", []), false);
  assert.equal(makesApp("linux-x64", ["canary"]), false);
  assert.equal(makesApp("windows-x64", ["canary"]), false);
});

test("Info.plist says an app, its program, the bundle id, the version of the release and an icon that is in it", () => {
  const app = fakeApp("1.8.3");
  const find = (name: string) => app.find((e) => e.name === name);
  const plist = find(PLIST)!.data.toString("utf8");
  for (const [key, value] of Object.entries({
    CFBundlePackageType: "APPL",
    CFBundleExecutable: "gasho-gpui",
    CFBundleIdentifier: "org.4rtofl.gasho-gpui-canary",
    CFBundleName: "Gasho Canary",
    CFBundleDisplayName: "Gasho Canary",
    CFBundleShortVersionString: "1.8.3",
    CFBundleVersion: "1.8.3",
    CFBundleIconFile: "gasho.icns",
  })) {
    assert.equal(plistString(plist, key), value, key);
  }
  assert.equal(find(PROGRAM)!.mode, 0o755);
  assert.equal(find(PROGRAM)!.data.toString(), "the program for darwin-arm64\n");
  assert.deepEqual(find(ICON)!.data, fs.readFileSync(path.join(ROOT, "assets/icon-canary/gasho.icns")));
  // The licenses of the fonts and the icon, which every archive has.
  for (const l of LICENSES) {
    assert.deepEqual(find(`${APP}/Contents/Resources/${l}`)?.data, fs.readFileSync(path.join(ROOT, "assets", l)), l);
  }
  assert.deepEqual(problems(app, "1.8.3"), []);
});

test("the icon has Gasho Canary's picture from 32 to 512 px, the Dock's among them", () => {
  const images = readIcns(fs.readFileSync(path.join(ROOT, "assets/icon-canary/gasho.icns")));
  // Each is a PNG of the size its type says (icns.ts): 16 to 256 points at 2x, and 128 to 512 at 1x.
  assert.deepEqual(images.map((i) => [i.type, i.size]), [["ic11", 32], ["ic12", 64], ["ic07", 128], ["ic13", 256], ["ic08", 256], ["ic14", 512], ["ic09", 512]]);
  const dock = fs.readFileSync(path.join(ROOT, "assets/icon-canary/icon-mac-256.png"));
  assert.deepEqual(images.find((i) => i.type === "ic08")!.png, dock);
  assert.deepEqual(readIcns(writeIcns([dock])).map((i) => i.type), ["ic13", "ic08"]);
  assert.throws(() => writeIcns([Buffer.from("no png")]), /not a PNG/);
  assert.throws(() => readIcns(dock), /not an icns/);
});

test("an app without its Info.plist, its program, its icon, its licenses or its signature is refused", () => {
  assert.deepEqual(problems(fakeApp()), []);
  assert.deepEqual(problems(changed(PLIST)), [`${APP} has no Contents/Info.plist`]);
  assert.deepEqual(problems(changed(PROGRAM)), [`${APP} has no Contents/MacOS/gasho-gpui`]);
  assert.deepEqual(problems(changed(ICON)), [`${APP} has no Contents/Resources/gasho.icns, the icon its Info.plist names`]);
  assert.deepEqual(problems(changed(`${APP}/Contents/Resources/${LICENSES[0]}`)), [`${APP} has no Contents/Resources/${LICENSES[0]}`]);
  assert.deepEqual(problems(changed(`${APP}/Contents/_CodeSignature/CodeResources`)), [`${APP} is not signed: it has no Contents/_CodeSignature/CodeResources`]);
});

test("an Info.plist with another value, or without one, is refused", () => {
  assert.deepEqual(plistWith("<string>APPL</string>", "<string>BNDL</string>"), [`${APP}'s CFBundlePackageType is "BNDL", not "APPL"`]);
  assert.deepEqual(plistWith("<string>gasho-gpui</string>", "<string>gasho</string>"), [`${APP}'s CFBundleExecutable is "gasho", not "gasho-gpui"`]);
  assert.deepEqual(plistWith("org.4rtofl.gasho-gpui-canary", "org.4rtofl.gasho-gpui"), [`${APP}'s CFBundleIdentifier is "org.4rtofl.gasho-gpui", not "org.4rtofl.gasho-gpui-canary"`]);
  assert.deepEqual(plistWith("CFBundleIconFile", "CFBundleIcon"), [`${APP}'s CFBundleIconFile is missing, not "gasho.icns"`]);
  assert.deepEqual(problems(fakeApp("1.8.0"), "1.8.1"), [
    `${APP}'s CFBundleShortVersionString is "1.8.0", not "1.8.1"`,
    `${APP}'s CFBundleVersion is "1.8.0", not "1.8.1"`,
  ]);
});

// Gasho.Installer reads the bundle id and the version from the text, as the <string> after the <key>.
test("an Info.plist that is not XML is refused", () => {
  const plist = fakeApp().find((e) => e.name === PLIST)!.data.toString("utf8");
  assert.match(plist, /<key>CFBundleIdentifier<\/key>\s*<string>org\.4rtofl\.gasho-gpui-canary<\/string>/);
  assert.match(plist, /<key>CFBundleShortVersionString<\/key>\s*<string>1\.8\.0<\/string>/);
  assert.deepEqual(problems(changed(PLIST, () => ({ data: Buffer.from("bplist00\xd1\x01\x02", "latin1") }))), [`${APP}'s Contents/Info.plist is not XML`]);
});

test("a program that cannot be run, or an icon that is not one, is refused", () => {
  assert.deepEqual(problems(changed(PROGRAM, () => ({ mode: 0o644 }))), [`${APP}'s Contents/MacOS/gasho-gpui is not executable`]);
  assert.deepEqual(problems(changed(PROGRAM, () => ({ data: Buffer.alloc(0) }))), [`${APP}'s Contents/MacOS/gasho-gpui is empty`]);
  // A symbolic link, which a zip says in the mode.
  assert.deepEqual(problems(changed(PROGRAM, () => ({ mode: 0o120755 }))), [`${APP}'s Contents/MacOS/gasho-gpui is not a file`]);
  assert.match(problems(changed(ICON, () => ({ data: Buffer.from("a picture") }))).join("\n"), /^Gasho Canary\.app's Contents\/Resources\/gasho\.icns cannot be read: not an icns/);
});

test("anything beside the app is refused, such as the __MACOSX folder ditto puts attributes in", () => {
  const more = { name: `__MACOSX/${APP}/._Contents`, data: Buffer.from("x"), mode: 0o644 };
  assert.deepEqual(problems([...fakeApp(), more]), [`it has ${more.name} beside ${APP}`]);
  assert.match(problems([]).join("\n"), /has no Contents\/Info\.plist/);
  // The folders, which ditto writes as entries of their own, are the app's.
  assert.deepEqual(problems([{ name: `${APP}/`, data: Buffer.alloc(0), mode: 0o40755 }, ...fakeApp()]), []);
});
