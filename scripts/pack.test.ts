// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// How release.ts apply writes the version, and what pack.ts builds and check-release.ts accepts, in a copy of this
// repository's Cargo.toml and Cargo.lock with stand-ins for the programs: node --test scripts/*.test.ts
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, test } from "node:test";
import { APPIMAGE_PLATFORM, MSI_PLATFORM, packageFiles, PACKAGES, APP_ARCHIVE, APP_PLATFORM, APP_ZIP, appProblems, GASHO, GASHO_CANARY, macApp, type MacApp } from "./app.ts";
import { check } from "./check-release.ts";
import { fakeApp, type FakeEntry } from "./fake-app.ts";
import { fakeElf } from "./fake-elf.ts";
import { fakeExe } from "./fake-exe.ts";
import { binaryName, RELEASE_TARGETS, ROOT, SOURCE_FILE, sourceHash } from "./native.ts";
import { archiveName, gpuiVersion, LICENSES, MANIFEST, outDir, pack, readCargoVersion, readManifest, readZip, releaseFiles, sha256, writeCargoVersion, writeLockVersion, writeVersion, zip } from "./pack.ts";

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gpui-pack-"));
after(() => fs.rmSync(dir, { recursive: true, force: true }));

let roots = 0;

/** What the release of each app is checked with. Most of the tests are of Gasho Canary's. */
const CANARY = { GASHO_NATIVE_FEATURES: "canary" };
const STABLE = {};

/** A stand-in for the program of `platform` as `app` is built: it carries the app's own icon, as crates/core/src/app_icon.rs has it.
 * Linux's asks each library of `needs` for the versions beside it (fake-elf.ts). */
function programOf(platform: string, app: MacApp, needs?: Record<string, string[]>): Buffer {
  if (platform.startsWith("windows-")) {
    return fakeExe({ strings: { ProductName: app.name, FileVersion: "1.8.0", ProductVersion: "1.8.0" } });
  }
  const icon = platform.startsWith("darwin-") ? "icon-mac-256.png" : "icon-256.png";
  const program = platform.startsWith("linux-") ? fakeElf(needs) : Buffer.from(`the program for ${platform}\n`.repeat(100));
  return Buffer.concat([program, fs.readFileSync(path.join(ROOT, app.icons, icon))]);
}

/** Its app for macOS, with that program in it. */
const appOf = (app: MacApp, version = "1.8.0") => fakeApp(version, programOf("darwin-arm64", app), app);

/**
 * A copy of the sources (Cargo.toml and Cargo.lock as they are here), with a stand-in program of `edition` built for
 * `platforms`, and of its app for macOS's (`app`: another one, or none).
 */
function source(platforms = Object.keys(RELEASE_TARGETS), app?: FakeEntry[] | null, edition: MacApp = GASHO_CANARY): string {
  const root = path.join(dir, `root-${roots++}`);
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  for (const f of ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "build.rs"]) fs.copyFileSync(path.join(ROOT, f), path.join(root, f));
  fs.writeFileSync(path.join(root, "src/main.rs"), "fn main() {}\n");
  for (const d of ["crates", "locales"]) fs.cpSync(path.join(ROOT, d), path.join(root, d), { recursive: true });
  fs.mkdirSync(path.join(root, "vendor"));
  for (const l of LICENSES) fs.cpSync(path.join(ROOT, "assets", l), path.join(root, "assets", l));
  for (const { icons } of [GASHO, GASHO_CANARY]) fs.cpSync(path.join(ROOT, icons), path.join(root, icons), { recursive: true });
  writeVersion("1.8.0", root);
  for (const platform of platforms) {
    const native = path.join(root, "native", platform);
    fs.mkdirSync(native, { recursive: true });
    fs.writeFileSync(path.join(native, binaryName(platform)), programOf(platform, edition));
    if (platform === "darwin-arm64" && app !== null) fs.writeFileSync(path.join(native, APP_ZIP), zip(app ?? appOf(edition)));
    fs.writeFileSync(path.join(native, SOURCE_FILE), `${sourceHash(root)}\n`);
  }
  return root;
}

/** Puts a stand-in for each package of Gasho Canary beside the programs, as packages.ts and native.ts do. */
function withPackages(root: string): string {
  const { dmg, msi, ...linux } = packageFiles(GASHO_CANARY, gpuiVersion(root));
  for (const [platform, files] of [["darwin-arm64", [dmg]], ["windows-x64", [msi]], ["linux-x64", Object.values(linux)]] as const) {
    const dir = path.join(root, "native", platform, PACKAGES);
    fs.mkdirSync(dir, { recursive: true });
    for (const f of files) fs.writeFileSync(path.join(dir, f), `the package ${f}\n`);
  }
  return root;
}

test("apply writes the version of gasho-gpui, gasho-gpui-core, gasho-gpui-primitives, gasho-gpui-protocol and gasho-gpui-ui-kit only, in Cargo.toml and Cargo.lock", () => {
  const root = path.join(dir, "apply");
  fs.mkdirSync(root);
  for (const f of ["Cargo.toml", "Cargo.lock"]) fs.copyFileSync(path.join(ROOT, f), path.join(root, f));
  writeVersion("1.8.3", root);
  assert.equal(gpuiVersion(root), "1.8.3");
  for (const f of ["Cargo.toml", "Cargo.lock"]) {
    const before = fs.readFileSync(path.join(ROOT, f), "utf8").split("\n");
    const now = fs.readFileSync(path.join(root, f), "utf8").split("\n");
    assert.equal(now.length, before.length, f);
    const changed = before.flatMap((line, i) => (line === now[i] ? [] : [i]));
    assert.deepEqual(new Set(changed.map((i) => now[i])), new Set(['version = "1.8.3"']), f);
    if (f === "Cargo.lock") {
      assert.deepEqual(changed.map((i) => now[i - 1]), ['name = "gasho-gpui"', 'name = "gasho-gpui-core"', 'name = "gasho-gpui-primitives"', 'name = "gasho-gpui-protocol"', 'name = "gasho-gpui-ui-kit"']);
    } else {
      assert.equal(changed.length, 1);
      assert.equal(now.slice(0, changed[0]).findLast((line) => line.startsWith("[")), "[workspace.package]");
    }
  }
  const lock = fs.readFileSync(path.join(root, "Cargo.lock"), "utf8");
  // The versions Cargo.lock holds libc and mio at stay: libc 0.2.192, the least wasmtime 51 takes (^0.2.190), and
  // mio 1.2.4.
  assert.match(lock, /name = "libc"\nversion = "0\.2\.192"\n/);
  assert.match(lock, /name = "mio"\nversion = "1\.2\.4"\n/);
});

test("a Cargo.toml with no version in [workspace.package] is refused, read or written, and says so", () => {
  // The version of a package, before or after, is not taken for the workspace's.
  const root = '[package]\nname = "gasho-gpui"\nversion = "0.1.0"\n';
  const other = '\n[workspace.dependencies.serde]\nversion = "1"\n';
  for (const [toml, why] of [
    [root + other, /^Error: Cargo\.toml has no \[workspace\.package\]$/],
    [`${root}\n[workspace.package]\nedition = "2024"\n${other}`, /^Error: Cargo\.toml has no version in \[workspace\.package\]$/],
  ] as const) {
    assert.throws(() => readCargoVersion(toml), why);
    assert.throws(() => writeCargoVersion(toml, "1.8.3"), why);
  }
});

test("the version is read and written in a Cargo.toml and Cargo.lock with CRLF, which stay CRLF", () => {
  const crlf = (f: string) => fs.readFileSync(path.join(ROOT, f), "utf8").replace(/\r?\n/g, "\r\n");
  const toml = crlf("Cargo.toml");
  const lock = crlf("Cargo.lock");
  assert.equal(readCargoVersion(toml), gpuiVersion());
  const tomlNow = writeCargoVersion(toml, "1.8.3");
  assert.equal(readCargoVersion(tomlNow), "1.8.3");
  assert.equal(tomlNow, toml.replace(`version = "${gpuiVersion()}"\r\n`, 'version = "1.8.3"\r\n'));
  const lockNow = writeLockVersion(lock, "1.8.3");
  let want = lock;
  for (const name of ["gasho-gpui", "gasho-gpui-core", "gasho-gpui-primitives", "gasho-gpui-protocol", "gasho-gpui-ui-kit"]) {
    const before = want;
    want = want.replace(`name = "${name}"\r\nversion = "${gpuiVersion()}"\r\n`, `name = "${name}"\r\nversion = "1.8.3"\r\n`);
    assert.notEqual(want, before, name);
  }
  assert.equal(lockNow, want);
  assert.ok(!/[^\r]\n/.test(tomlNow) && !/[^\r]\n/.test(lockNow), "a line end lost its CR");
});

test("pack builds a .tar.gz for macOS and Linux, a .zip for Windows and of macOS's app, and manifest.json; check-release accepts them", () => {
  const root = source();
  const manifest = pack(root);
  const out = outDir(root);
  assert.equal(manifest.version, "1.8.0");
  assert.deepEqual(Object.keys(manifest.platforms).sort(), ["darwin-arm64", "darwin-arm64-app", "linux-x64", "windows-x64"]);
  assert.deepEqual(
    fs.readdirSync(out).sort(),
    ["gasho-gpui-darwin-arm64.tar.gz", "gasho-gpui-darwin-arm64.zip", "gasho-gpui-linux-x64.tar.gz", "gasho-gpui-windows-x64.zip", MANIFEST].sort(),
  );
  assert.deepEqual(readManifest(out), manifest);
  for (const [platform, p] of Object.entries(manifest.platforms)) {
    assert.equal(p.file, archiveName(platform));
    assert.equal(p.sha256, sha256(path.join(out, p.file)));
    assert.equal(p.size, fs.statSync(path.join(out, p.file)).size);
  }
  for (const platform of ["darwin-arm64", "linux-x64"]) {
    const listing = execFileSync("tar", ["-tvzf", path.join(out, archiveName(platform))], { encoding: "utf8" }).trim().split("\n");
    assert.equal(listing.length, 1 + LICENSES.length, listing.join("\n"));
    assert.match(listing[0], /^-rwxr-xr-x .* gasho-gpui$/);
    for (const [i, l] of LICENSES.entries()) {
      assert.match(listing[1 + i], /^-rw-r--r-- /);
      assert.ok(listing[1 + i].endsWith(` ${l}`), listing[1 + i]);
      const license = execFileSync("tar", ["-xOzf", path.join(out, archiveName(platform)), l]);
      assert.deepEqual(license, fs.readFileSync(path.join(ROOT, "assets", l)));
    }
  }
  const entries = readZip(fs.readFileSync(path.join(out, "gasho-gpui-windows-x64.zip")));
  assert.deepEqual(entries.map((e) => e.name), [
    "gasho-gpui.exe",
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
  ]);
  assert.deepEqual(entries[0].data, fs.readFileSync(path.join(root, "native/windows-x64/gasho-gpui.exe")));
  for (const [i, l] of LICENSES.entries()) assert.deepEqual(entries[1 + i].data, fs.readFileSync(path.join(ROOT, "assets", l)));
  assert.deepEqual(check(out, root, CANARY), []);

  // The same programs give the same archives.
  const again = pack(root);
  assert.deepEqual(again, manifest);
});

test("the .zip is one that unzip reads", (t) => {
  if (spawnSync("unzip", ["-v"]).status !== 0) return t.skip("no unzip here");
  const file = path.join(dir, "test.zip");
  const data = Buffer.from("hello, gasho\n".repeat(50));
  fs.writeFileSync(file, zip([{ name: "gasho-gpui.exe", data, mode: 0o755 }]));
  execFileSync("unzip", ["-tq", file]);
  assert.deepEqual(execFileSync("unzip", ["-p", file, "gasho-gpui.exe"]), data);
});

test("check-release refuses an archive changed by one byte", () => {
  const root = source();
  const manifest = pack(root);
  const out = outDir(root);
  for (const platform of Object.keys(RELEASE_TARGETS)) {
    const file = path.join(out, manifest.platforms[platform].file);
    const original = fs.readFileSync(file);
    const bytes = Buffer.from(original);
    bytes[Math.floor(bytes.length / 2)] ^= 0xff;
    fs.writeFileSync(file, bytes);
    const problems = check(out, root, CANARY);
    assert.ok(problems.some((p) => p.includes(`${platform}:`) && p.includes("sha256")), problems.join("\n"));
    fs.writeFileSync(file, original);
  }
  assert.deepEqual(check(out, root, CANARY), []);
});

test("check-release refuses a SHA-256 in manifest.json that does not match", () => {
  const root = source();
  const manifest = pack(root);
  const out = outDir(root);
  manifest.platforms["linux-x64"].sha256 = "0".repeat(64);
  fs.writeFileSync(path.join(out, MANIFEST), JSON.stringify(manifest));
  const problems = check(out, root, CANARY);
  assert.equal(problems.length, 1, problems.join("\n"));
  assert.match(problems[0], /^linux-x64: .* sha256 /);
});

test("check-release refuses an archive missing, another version, and an archive with another program", () => {
  const root = source();
  pack(root);
  const out = outDir(root);
  fs.rmSync(path.join(out, "gasho-gpui-darwin-arm64.tar.gz"));
  writeVersion("1.8.1", root);
  const manifest = readManifest(out);
  const wrong = zip([{ name: "gasho-gpui", data: Buffer.from("x"), mode: 0o755 }]);
  fs.writeFileSync(path.join(out, "gasho-gpui-windows-x64.zip"), wrong);
  manifest.platforms["windows-x64"] = { file: "gasho-gpui-windows-x64.zip", sha256: sha256(path.join(out, "gasho-gpui-windows-x64.zip")), size: wrong.length };
  fs.writeFileSync(path.join(out, MANIFEST), JSON.stringify(manifest));
  const problems = check(out, root, CANARY).join("\n");
  assert.match(problems, /darwin-arm64: .* is not there/);
  assert.match(problems, /says 1\.8\.0, not 1\.8\.1/);
  assert.match(problems, /windows-x64: .* has gasho-gpui, not gasho-gpui\.exe, licenses\/gen-interface-jp-OFL\.txt, licenses\/noto-emoji-OFL\.txt/);
});

test("with GASHO_NATIVE_REQUIRED=1 (the release job), check-release refuses a manifest.json without all three machines", () => {
  const root = source(["linux-x64"]);
  pack(root);
  assert.match(check(outDir(root), root, { ...CANARY, GASHO_NATIVE_REQUIRED: "1" }).join("\n"), /no archive for darwin-arm64, windows-x64/);
  // The archive of one machine alone, as the native job of darwin-arm64 checks what it signed, and CI's.
  assert.deepEqual(check(outDir(root), root, CANARY), []);
});

test("check-release checks the signature on macOS only, as trial or developer-id, and developer-id with the team", () => {
  const root = source();
  pack(root);
  const out = outDir(root);
  assert.ok(check(out, root, { ...CANARY, GASHO_SIGNING_REQUIRED: "adhoc" }).includes("GASHO_SIGNING_REQUIRED is adhoc: it is trial, developer-id or not set"));
  assert.ok(check(out, root, { ...CANARY, GASHO_SIGNING_REQUIRED: "developer-id" }).includes("GASHO_SIGNING_REQUIRED=developer-id needs APPLE_TEAM_ID"));
  if (process.platform !== "darwin") {
    for (const required of ["trial", "developer-id"]) {
      assert.deepEqual(check(out, root, { ...CANARY, GASHO_SIGNING_REQUIRED: required, APPLE_TEAM_ID: "ABCDE12345" }), [`GASHO_SIGNING_REQUIRED is checked on macOS only, not on ${process.platform}`]);
    }
    // Not asked for, nothing of the signature is checked off macOS.
    assert.deepEqual(check(out, root, CANARY), []);
  }
});

test("with GASHO_NATIVE_REQUIRED=1, pack fails when one machine has no program", () => {
  const root = source(["darwin-arm64", "linux-x64"]);
  process.env.GASHO_NATIVE_REQUIRED = "1";
  try {
    assert.throws(() => pack(root), /no gasho-gpui built for windows-x64/);
  } finally {
    delete process.env.GASHO_NATIVE_REQUIRED;
  }
  assert.deepEqual(Object.keys(pack(root).platforms), ["darwin-arm64", "darwin-arm64-app", "linux-x64"]);
});

// 4rtofl/Gasho.GPUI#766, 1: the app in a zip of its own, as the Mac that signed it zipped it.
test("pack puts macOS's app in gasho-gpui-darwin-arm64.zip as it was zipped, and in manifest.json as darwin-arm64-app", () => {
  const root = source();
  const manifest = pack(root);
  const file = path.join(outDir(root), "gasho-gpui-darwin-arm64.zip");
  assert.deepEqual(fs.readFileSync(file), fs.readFileSync(path.join(root, "native/darwin-arm64", APP_ZIP)));
  assert.equal(APP_PLATFORM, "darwin-arm64-app");
  assert.equal(archiveName(APP_PLATFORM), "gasho-gpui-darwin-arm64.zip");
  assert.equal(APP_ARCHIVE, "gasho-gpui-darwin-arm64.zip");
  assert.deepEqual(manifest.platforms["darwin-arm64-app"], { file: "gasho-gpui-darwin-arm64.zip", sha256: sha256(file), size: fs.statSync(file).size });
  assert.ok(releaseFiles(manifest).includes("gasho-gpui-darwin-arm64.zip"), "release.ts puts it on the release");
  const entries = readZip(fs.readFileSync(file));
  assert.deepEqual([...new Set(entries.map((e) => e.name.split("/")[0]))], ["Gasho Canary.app"]);
  assert.deepEqual(appProblems(GASHO_CANARY, entries, "1.8.0", LICENSES), []);
  assert.equal(entries.find((e) => e.name.endsWith("/MacOS/gasho-gpui"))!.mode! & 0o777, 0o755);
});

// 4rtofl/Gasho.GPUI#1270, 1 and 2, and #1275, 1 and 7: the packages come beside what there was, which stays as the apps
// already out read it, the zip of Windows among it.
test("the packages go on Gasho Canary's release, and of manifest.json only linux-x64-appimage and windows-x64-msi are new", () => {
  const before = pack(source());
  const root = withPackages(source());
  const manifest = pack(root);
  const out = outDir(root);
  const { [APPIMAGE_PLATFORM]: appimage, [MSI_PLATFORM]: msi, ...others } = manifest.platforms;
  assert.deepEqual(others, before.platforms);
  assert.equal(others["windows-x64"].file, "gasho-gpui-windows-x64.zip");
  assert.deepEqual(Object.keys(manifest), ["version", "platforms"]);
  const file = path.join(out, "gasho-canary-linux-x64.AppImage");
  assert.deepEqual(appimage, { file: path.basename(file), sha256: sha256(file), size: fs.statSync(file).size });
  const installer = path.join(out, "gasho-canary-windows-x64.msi");
  assert.deepEqual(msi, { file: path.basename(installer), sha256: sha256(installer), size: fs.statSync(installer).size });
  const packages = ["gasho-canary_1.8.0_amd64.deb", "gasho-canary-1.8.0-1.x86_64.rpm", "gasho-canary-1.8.0-1-x86_64.pkg.tar.zst", "gasho-canary-linux-x64.AppImage", "gasho-canary-linux-x64.tar.gz", "gasho-canary-darwin-arm64.dmg", "gasho-canary-windows-x64.msi"];
  const files = releaseFiles(manifest, out);
  assert.deepEqual([...files].sort(), [...releaseFiles(before, out).filter((f) => !packages.includes(f)), ...packages].sort());
  assert.equal(files.at(-1), MANIFEST);
  assert.deepEqual(fs.readdirSync(out).sort(), [...files].sort());
  assert.deepEqual(check(out, root, { ...CANARY, GASHO_NATIVE_REQUIRED: "1" }), []);
  fs.rmSync(path.join(out, packages[0]));
  assert.deepEqual(check(out, root, { ...CANARY, GASHO_NATIVE_REQUIRED: "1" }), [`no package ${packages[0]}`]);
});

// 4rtofl/Gasho.GPUI#1270: Gasho's release stays as it is.
test("check-release refuses a package of Gasho Canary's in Gasho's release", () => {
  const root = withPackages(source(undefined, undefined, GASHO));
  pack(root);
  assert.match(check(outDir(root), root, STABLE).join("\n"), /^it has gasho-canary_1\.8\.0_amd64\.deb, .*, which only Gasho Canary has$/);
});

// 4rtofl/Gasho.GPUI#766, 2: the installers already out look for gasho-gpui at the top of darwin-arm64's archive.
test("darwin-arm64's .tar.gz and its entry in manifest.json are the same with the app or without it", () => {
  const with_ = pack(source());
  const root = source(undefined, null);
  const without = pack(root);
  assert.deepEqual(Object.keys(without.platforms), ["darwin-arm64", "linux-x64", "windows-x64"]);
  const { "darwin-arm64-app": app, ...others } = with_.platforms;
  assert.ok(app);
  assert.deepEqual(others, without.platforms);
  assert.deepEqual(Object.keys(others["darwin-arm64"]), ["file", "sha256", "size"]);
  assert.equal(others["darwin-arm64"].file, "gasho-gpui-darwin-arm64.tar.gz");
  // Without GASHO_NATIVE_REQUIRED, it is checked without one.
  assert.deepEqual(check(outDir(root), root, CANARY), []);
});

// 4rtofl/Gasho.GPUI#766, 4.
test("check-release refuses an app without its Info.plist, its program or its icon, with another value, or that cannot be run", () => {
  const without = (name: string) => appOf(GASHO_CANARY).filter((e) => !e.name.endsWith(name));
  for (const [app, want] of [
    [without("/Info.plist"), /has no Contents\/Info\.plist/],
    [without("/MacOS/gasho-gpui"), /has no Contents\/MacOS\/gasho-gpui/],
    [without("/gasho.icns"), /has no Contents\/Resources\/gasho\.icns/],
    [appOf(GASHO_CANARY, "1.7.9"), /CFBundleShortVersionString is "1\.7\.9", not "1\.8\.0"/],
    [appOf(GASHO_CANARY).map((e) => ({ ...e, mode: 0o644 })), /gasho-gpui is not executable/],
  ] as const) {
    const root = source(undefined, [...app]);
    pack(root);
    const problems = check(outDir(root), root, CANARY);
    assert.match(problems.join("\n"), want);
    assert.ok(problems.every((p) => p.startsWith("darwin-arm64-app: ")), problems.join("\n"));
  }
});

// 4rtofl/Gasho.GPUI#766, 5.
test("with GASHO_NATIVE_REQUIRED=1 (the release), pack and check-release refuse a release without the app", () => {
  const root = source(undefined, null);
  pack(root);
  assert.deepEqual(check(outDir(root), root, { ...CANARY, GASHO_NATIVE_REQUIRED: "1" }), ["no archive for darwin-arm64-app", `no package ${Object.values(packageFiles(GASHO_CANARY, "1.8.0")).join(", ")}`]);
  process.env.GASHO_NATIVE_REQUIRED = "1";
  try {
    assert.throws(() => pack(root), /no app built for darwin-arm64/);
    const whole = withPackages(source());
    pack(whole);
    assert.deepEqual(check(outDir(whole), whole, { ...CANARY, GASHO_NATIVE_REQUIRED: "1" }), []);
  } finally {
    delete process.env.GASHO_NATIVE_REQUIRED;
  }
});

test("a Cargo.lock without one of the app's crates is refused, and says which", () => {
  const lock = fs.readFileSync(path.join(ROOT, "Cargo.lock"), "utf8");
  for (const name of ["gasho-gpui", "gasho-gpui-core", "gasho-gpui-primitives", "gasho-gpui-protocol", "gasho-gpui-ui-kit"]) {
    const without = lock.replace(`name = "${name}"\n`, 'name = "another"\n');
    assert.throws(() => writeLockVersion(without, "1.8.3"), new RegExp(`^Error: Cargo\\.lock has no package ${name}$`));
  }
});

test("pack refuses a program built before a crate of crates/ changed", () => {
  const root = source();
  const before = sourceHash(root);
  fs.appendFileSync(path.join(root, "crates/core/src/lib.rs"), "// changed\n");
  assert.notEqual(sourceHash(root), before);
  assert.throws(() => pack(root), /built from another source/);
});

test("pack takes a program built before the tests alone changed", () => {
  const root = source();
  const before = sourceHash(root);
  for (const file of ["crates/core/tests/suite/slash.rs", "crates/primitives/tests/text_edit.rs", "crates/test-support/src/lib.rs"]) {
    fs.appendFileSync(path.join(root, file), "// changed\n");
    assert.equal(sourceHash(root), before, file);
  }
});

test("a program built before apply wrote the version is refused; built after it, as both jobs of the release do, it is taken", () => {
  // The source of the tag says an older version than the tag (the version is written only to build it).
  const root = source(["linux-x64"]);
  writeVersion("0.1.0", root);
  const stamp = path.join(root, "native", "linux-x64", SOURCE_FILE);
  fs.writeFileSync(stamp, `${sourceHash(root)}\n`);
  writeVersion("1.8.1", root);
  assert.throws(() => pack(root), /another source/);
  fs.writeFileSync(stamp, `${sourceHash(root)}\n`);
  assert.equal(pack(root).version, "1.8.1");
});

test("check-release refuses a gasho-gpui.exe that opens a console window or has no version", () => {
  const root = source();
  const exe = path.join(root, "native/windows-x64/gasho-gpui.exe");
  fs.writeFileSync(exe, fakeExe({ subsystem: 3, version: null }));
  pack(root);
  assert.deepEqual(check(outDir(root), root, CANARY), [
    "windows-x64: gasho-gpui.exe: its subsystem is 3 (console), not 2 (GUI): it opens a console window",
    "windows-x64: gasho-gpui.exe: it has no version information (VERSIONINFO)",
  ]);
});

// 4rtofl/Gasho.GPUI#776, 5.
test("the files of Gasho's release have the names of Gasho Canary's, with Gasho in them", () => {
  const root = source(undefined, undefined, GASHO);
  const manifest = pack(root);
  assert.deepEqual(check(outDir(root), root, { ...STABLE, GASHO_NATIVE_REQUIRED: "1" }), []);
  assert.deepEqual(releaseFiles(manifest), releaseFiles(pack(source())));
  const entries = readZip(fs.readFileSync(path.join(outDir(root), APP_ARCHIVE)));
  assert.deepEqual([...new Set(entries.map((e) => e.name.split("/")[0]))], ["Gasho.app"]);
});

test("check-release refuses a release of Gasho with any archive of Gasho Canary's in it, and the other way round", () => {
  for (const [edition, other, env] of [[GASHO, GASHO_CANARY, STABLE], [GASHO_CANARY, GASHO, CANARY]] as const) {
    assert.equal(macApp(env === CANARY ? ["canary"] : []), edition);
    // The program of one machine alone is the other's.
    for (const platform of Object.keys(RELEASE_TARGETS)) {
      const root = source(undefined, undefined, edition);
      fs.writeFileSync(path.join(root, "native", platform, binaryName(platform)), programOf(platform, other));
      pack(root);
      const problems = check(outDir(root), root, env);
      assert.notEqual(problems.length, 0, `${edition.name}, ${platform}`);
      assert.ok(problems.every((p) => p.startsWith(`${platform}: `)), problems.join("\n"));
      assert.match(problems.join("\n"), platform === "windows-x64" ? new RegExp(`ProductName is "${other.name}", not "${edition.name}"`) : new RegExp(`it is ${other.name}, not ${edition.name}`));
    }
    // The app is the other's, or has the other's program under its own name.
    for (const app of [appOf(other), fakeApp("1.8.0", programOf("darwin-arm64", other), edition)]) {
      const root = source(undefined, app, edition);
      pack(root);
      const problems = check(outDir(root), root, env);
      assert.notEqual(problems.length, 0, edition.name);
      assert.ok(problems.every((p) => p.startsWith("darwin-arm64-app: ")), problems.join("\n"));
    }
  }
});

test("a program with neither app's icon is refused: which app it is cannot be told", () => {
  const root = source(["linux-x64"]);
  fs.writeFileSync(path.join(root, "native/linux-x64/gasho-gpui"), "another program\n");
  pack(root);
  assert.match(check(outDir(root), root, CANARY).join("\n"), /^linux-x64: gasho-gpui does not have the icon of Gasho Canary/);
});

// 4rtofl/Gasho.GPUI#775, 2.
test("check-release refuses a linux-x64 program that needs a glibc newer than 2.35, Ubuntu 22.04's", () => {
  const root = source();
  const program = path.join(root, "native/linux-x64/gasho-gpui");
  // What 1.122.0 asked for, built on Ubuntu 26.04.
  fs.writeFileSync(program, programOf("linux-x64", GASHO_CANARY, { "libm.so.6": ["GLIBC_2.35", "GLIBC_2.38"], "libc.so.6": ["GLIBC_2.2.5", "GLIBC_2.39", "GLIBC_2.43"] }));
  pack(root);
  assert.deepEqual(check(outDir(root), root, CANARY), ["linux-x64: gasho-gpui: it asks glibc for GLIBC_2.38, GLIBC_2.39, GLIBC_2.43, newer than 2.35: it does not start on Ubuntu 22.04"]);
  fs.writeFileSync(program, "not a program\n");
  pack(root);
  assert.match(check(outDir(root), root, CANARY).join("\n"), /^linux-x64: gasho-gpui: it cannot be read as a Linux program/m);
});
