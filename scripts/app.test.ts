// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Gasho.app and Gasho Canary.app, as app.ts puts them together and what check-release.ts refuses of them, on a stand-in of
// fake-app.ts: node --test scripts/*.test.ts. How a Mac signs and zips them is in sign.test.ts.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { appProblems, GASHO, GASHO_CANARY, macApp, type MacApp, plistString } from "./app.ts";
import { type FakeEntry, fakeApp } from "./fake-app.ts";
import { readIcns, writeIcns } from "./icns.ts";
import { ROOT } from "./native.ts";
import { LICENSES } from "./pack.ts";

const APP = GASHO_CANARY.bundle;
const PLIST = `${APP}/Contents/Info.plist`;
const PROGRAM = `${APP}/Contents/MacOS/gasho-gpui`;
const ICON = `${APP}/Contents/Resources/gasho.icns`;

const problems = (entries: FakeEntry[], version = "1.8.0", app: MacApp = GASHO_CANARY) => appProblems(app, entries, version, LICENSES);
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

test("each app has the name and the bundle id of crates/core/src/edition.rs", () => {
  const edition = fs.readFileSync(path.join(ROOT, "crates/core/src/edition.rs"), "utf8");
  for (const [app, cfg] of [[GASHO, 'not(feature = "canary")'], [GASHO_CANARY, 'feature = "canary"']] as const) {
    const start = edition.indexOf(`#[cfg(${cfg})]\nmod this {`);
    assert.notEqual(start, -1, cfg);
    const mod = edition.slice(start, edition.indexOf("\n}", start));
    assert.ok(mod.includes(`pub const NAME: &str = "${app.name}";`), app.name);
    assert.ok(mod.includes(`pub const BUNDLE_ID: &str = "${app.identifier}";`), app.identifier);
    assert.ok(mod.includes(`pub const APP_ID: &str = "${app.id}";`), app.id);
    assert.ok(mod.includes(`pub const PACKAGE: &str = "${app.package}";`), app.package);
    assert.ok(mod.includes(`include_bytes!("../../../${app.icons}/icon-256.png")`), app.icons);
    assert.ok(mod.includes(`include_bytes!("../../../${app.icons}/icon-mac-256.png")`), app.icons);
  }
  assert.equal(GASHO_CANARY.bundle, "Gasho Canary.app");
  // 4rtofl/Gasho.GPUI#776, 6.
  assert.equal(GASHO.bundle, "Gasho.app");
  assert.equal(GASHO.identifier, "org.4rtofl.gasho-gpui");
  assert.equal(macApp([]), GASHO);
  assert.equal(macApp(["canary"]), GASHO_CANARY);
});

// 4rtofl/Gasho.GPUI#776, 6: Gasho.app is made as Gasho Canary.app is, with its own name, id and icon.
test("Gasho.app has Gasho's name, bundle id and icon, and is taken as Gasho's alone", () => {
  const app = fakeApp("1.122.100", undefined, GASHO);
  const find = (name: string) => app.find((e) => e.name === `Gasho.app/Contents/${name}`)!.data;
  const plist = find("Info.plist").toString("utf8");
  for (const [key, value] of Object.entries({
    CFBundlePackageType: "APPL",
    CFBundleExecutable: "gasho-gpui",
    CFBundleIdentifier: "org.4rtofl.gasho-gpui",
    CFBundleName: "Gasho",
    CFBundleDisplayName: "Gasho",
    CFBundleShortVersionString: "1.122.100",
    CFBundleVersion: "1.122.100",
    CFBundleIconFile: "gasho.icns",
  })) {
    assert.equal(plistString(plist, key), value, key);
  }
  assert.deepEqual(find("Resources/gasho.icns"), fs.readFileSync(path.join(ROOT, "assets/icon/gasho.icns")));
  assert.deepEqual(problems(app, "1.122.100", GASHO), []);
  assert.match(problems(app, "1.122.100").join("\n"), /Gasho Canary\.app has no Contents\/Info\.plist/);
  assert.match(problems(fakeApp("1.122.100"), "1.122.100", GASHO).join("\n"), /beside Gasho\.app/);
  // Gasho Canary's bundle id under Gasho's name.
  const mixed = app.map((e) => (e.name.endsWith("/Info.plist") ? { ...e, data: Buffer.from(plist.replace("org.4rtofl.gasho-gpui", "org.4rtofl.gasho-gpui-canary")) } : e));
  assert.deepEqual(problems(mixed, "1.122.100", GASHO), ['Gasho.app\'s CFBundleIdentifier is "org.4rtofl.gasho-gpui-canary", not "org.4rtofl.gasho-gpui"']);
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

test("each icon has its app's picture from 32 to 512 px, the Dock's among them", () => {
  let dock = Buffer.alloc(0);
  for (const { icons } of [GASHO, GASHO_CANARY]) {
    const images = readIcns(fs.readFileSync(path.join(ROOT, icons, "gasho.icns")));
    // Each is a PNG of the size its type says (icns.ts): 16 to 256 points at 2x, and 128 to 512 at 1x.
    assert.deepEqual(images.map((i) => [i.type, i.size]), [["ic11", 32], ["ic12", 64], ["ic07", 128], ["ic13", 256], ["ic08", 256], ["ic14", 512], ["ic09", 512]]);
    dock = fs.readFileSync(path.join(ROOT, icons, "icon-mac-256.png"));
    assert.deepEqual(images.find((i) => i.type === "ic08")!.png, dock);
  }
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

// 4rtofl/Gasho.GPUI#1270, 1 and 9.
test("Gasho Canary.app has the gasho-daemon that comes with it among its resources, and Gasho.app has none", () => {
  const daemon = `${APP}/Contents/Resources/gasho-daemon`;
  const names = fakeApp().map((e) => e.name);
  for (const name of ["gasho-daemon", "gasho-terminal-host", "claude-plugin/plugin.json"]) assert.ok(names.includes(`${daemon}/${name}`), name);
  assert.deepEqual(problems(changed(`${daemon}/gasho-terminal-host`)), [`${APP} has no Contents/Resources/gasho-daemon/gasho-terminal-host`]);
  assert.deepEqual(problems(changed(`${daemon}/gasho-daemon`, () => ({ mode: 0o644 }))), [`${APP}'s gasho-daemon is not executable`]);
  // A link, as gasho-daemon's own release could have one: the apps there are refuse a zip with it.
  const link = `${daemon}/gasho-terminal-host`;
  assert.deepEqual(problems(changed(link, () => ({ mode: 0o120755 }))), [`${APP} has ${link}, neither a file nor a folder: no app could update itself to it`]);
  const stable = fakeApp("1.8.0", undefined, GASHO);
  assert.ok(stable.every((e) => !e.name.includes("gasho-daemon")));
  const more = { name: "Gasho.app/Contents/Resources/gasho-daemon/gasho-daemon", data: Buffer.from("x"), mode: 0o755 };
  assert.deepEqual(problems([...stable, more], "1.8.0", GASHO), ["Gasho.app has a gasho-daemon, which comes with Gasho Canary alone"]);
});

test("anything beside the app is refused, such as the __MACOSX folder ditto puts attributes in", () => {
  const more = { name: `__MACOSX/${APP}/._Contents`, data: Buffer.from("x"), mode: 0o644 };
  assert.deepEqual(problems([...fakeApp(), more]), [`it has ${more.name} beside ${APP}`]);
  assert.match(problems([]).join("\n"), /has no Contents\/Info\.plist/);
  // The folders, which ditto writes as entries of their own, are the app's.
  assert.deepEqual(problems([{ name: `${APP}/`, data: Buffer.alloc(0), mode: 0o40755 }, ...fakeApp()]), []);
});
