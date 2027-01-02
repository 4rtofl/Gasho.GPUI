// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Gasho Canary's installer for Windows (msi.ts): what it is made of, without making it: node --test scripts/*.test.ts. It is
// made, installed, updated and taken away again in the workflow msi.yml (check-msi.ts). The numbers are of the completion
// conditions of 4rtofl/Gasho.GPUI#1275.
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { GASHO, GASHO_CANARY, packageFiles } from "./app.ts";
import { daemonPrograms } from "./daemon.ts";
import { fakeDaemon } from "./fake-app.ts";
import { layOutMsi, MSI_ARGS, MSI_DONE, MSI_INSTALLED_BY, msiVersion, wxs } from "./msi.ts";
import { ROOT } from "./native.ts";
import { LICENSES } from "./pack.ts";

const read = (file: string) => fs.readFileSync(path.join(ROOT, file), "utf8");

/** The source of an installer of `version`, of files laid out as the release's, and their names. */
function source(version = "1.8.0"): { text: string; files: string[] } {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-msi-"));
  try {
    const program = path.join(dir, "program.exe");
    fs.writeFileSync(program, "the program\n");
    const app = path.join(dir, "app");
    layOutMsi(app, { program, daemon: fakeDaemon(path.join(dir, "daemon"), "windows-x64") });
    const files = fs.readdirSync(app, { recursive: true, withFileTypes: true }).filter((e) => e.isFile());
    return { text: wxs(GASHO_CANARY, version, app), files: files.map((e) => path.relative(app, path.join(e.parentPath, e.name))) };
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

/** The attributes of each element `name` of `text`, and the text in it. */
function elements(text: string, name: string): { of: Record<string, string>; inner: string }[] {
  return [...text.matchAll(new RegExp(`<${name}((?:\\s+[\\w:]+="[^"]*")*)\\s*(?:/>|>([^<]*))`, "g"))].map(([, attributes, inner]) => ({
    of: Object.fromEntries([...attributes.matchAll(/([\w:]+)="([^"]*)"/g)].map(([, k, v]) => [k, v])),
    inner: inner ?? "",
  }));
}

// 1
test("the MSI has the program, its gasho-daemon, the licenses and what installed it", () => {
  const { text, files } = source();
  const want = ["gasho-gpui.exe", "installed-by", ...LICENSES, ...daemonPrograms("windows-x64").map((p) => `gasho-daemon/${p}`)];
  assert.deepEqual(daemonPrograms("windows-x64"), ["gasho-daemon.exe", "gasho-terminal-host.exe", "gasho-daemon-service.exe"]);
  for (const f of want) assert.ok(files.includes(path.normalize(f)), f);
  const sources = elements(text, "File").map((f) => f.of.Source);
  assert.equal(sources.length, files.length);
  for (const f of files) assert.ok(sources.some((s) => s.endsWith(f)), f);
  assert.ok(read("crates/core/src/self_update/place.rs").includes(`"${MSI_INSTALLED_BY}"`));
});

// 1: all of it is the user's own.
test("the MSI asks for no administrator, and puts files and keys in the user's own places alone", () => {
  const { text } = source();
  assert.equal(elements(text, "Package")[0].of.InstallScope, "perUser");
  assert.doesNotMatch(text, /perMachine|ProgramFiles|ALLUSERS|HKLM|HKMU|CommonAppData|Impersonate="no"|Execute="deferred"/);
  const roots = new Set(elements(text, "RegistryValue").map((r) => r.of.Root));
  assert.deepEqual([...roots], ["HKCU"]);
  const top = /<Directory Id="TARGETDIR" Name="SourceDir">\s*<Directory Id="LocalAppDataFolder">\s*<Directory Id="\w+" Name="Programs">\s*<Directory Id="AppFolder" Name="Gasho Canary">/;
  assert.match(text, top);
  assert.match(elements(text, "Shortcut")[0].of.Directory, /^ProgramMenuFolder$/);
});

// 3, 4 and 5. Windows Installer keeps what it starts, and all that starts in turn, from following the links a user made,
// which gasho-daemon's `current` and many a folder of a session are: no gasho-daemon may come from it.
test("the sign-in has the app put gasho-daemon in, and Windows Installer runs the app only to take it away", () => {
  const { text } = source();
  const core = read("crates/core/src/server_setup/msi.rs");
  for (const arg of Object.values(MSI_ARGS)) assert.ok(core.includes(`"${arg}"`), arg);
  const run = elements(text, "RegistryValue").map((r) => r.of).filter((r) => r.Key === "Software\\Microsoft\\Windows\\CurrentVersion\\Run");
  assert.deepEqual(run.map((r) => [r.Root, r.Name, r.Value]), [["HKCU", "Gasho Canary", `&quot;[#Program]&quot; ${MSI_ARGS.put}`]]);
  const actions = elements(text, "CustomAction").map((a) => a.of);
  assert.deepEqual(actions.map((a) => [a.ExeCommand, a.Return]), [[MSI_ARGS.remove, "check"]]);
  const when = elements(text, "Custom").map(({ of, inner }) => [of.Action, of.After, inner]);
  assert.deepEqual(when, [[actions[0].Id, "InstallValidate", 'REMOVE="ALL" AND NOT UPGRADINGPRODUCTCODE']]);
});

// 1, 4 and 6: Windows Installer's own entry has another version (msiVersion), and may be where a user cannot write.
test("Windows shows the app among what is installed once, in the app's own version", () => {
  const { text } = source("1.190.2");
  assert.ok(elements(text, "Property").some((p) => p.of.Id === "ARPSYSTEMCOMPONENT" && p.of.Value === "1"));
  const key = `Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\${GASHO_CANARY.identifier}`;
  const shown = Object.fromEntries(elements(text, "RegistryValue").filter((r) => r.of.Key === key).map((r) => [r.of.Name, r.of.Value]));
  assert.equal(shown.DisplayName, "Gasho Canary");
  assert.equal(shown.DisplayVersion, "1.190.2");
  assert.equal(shown.UninstallString, "MsiExec.exe /X[ProductCode]");
  assert.ok(Number(shown.EstimatedSize) > 0);
});

// 4: one installer replaces the other, whole or not at all.
test("a newer MSI takes the place of an older one, and an older one is refused", () => {
  const { text } = source();
  const { of } = elements(text, "MajorUpgrade")[0];
  assert.equal(of.Schedule, "afterInstallInitialize");
  assert.ok(of.DowngradeErrorMessage);
  const code = (t: string) => elements(t, "Product")[0].of;
  const next = code(source("1.9.0").text);
  assert.equal(code(text).UpgradeCode, next.UpgradeCode);
  assert.equal(code(text).Id, "*");
  const guids = (t: string) => elements(t, "Component").map((c) => c.of.Guid);
  assert.ok(guids(text).every((g) => /^[0-9A-F]{8}-[0-9A-F]{4}-5[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$/.test(g)));
  assert.ok(guids(text).every((g) => !guids(source("1.9.0").text).includes(g)));
  assert.equal(new Set(guids(text)).size, guids(text).length);
});

// 4: Windows Installer compares x and y up to 255, and z up to 65535.
test("the versions of the MSI rise as the app's do", () => {
  assert.equal(msiVersion("1.190.0"), "1.0.19000");
  const rising = ["1.8.0", "1.8.1", "1.8.99", "1.9.0", "1.190.0", "1.255.0", "1.256.0", "1.499.99", "1.500.0", "1.5000.2", "1.127999.99", "2.0.0"];
  const numbers = rising.map((v) => msiVersion(v).split(".").map(Number));
  for (const [x, y, z] of numbers) assert.ok(x <= 255 && y <= 255 && z <= 65535, `${x}.${y}.${z}`);
  const key = ([x, y, z]: number[]) => x * 2 ** 24 + y * 2 ** 16 + z;
  for (let i = 1; i < numbers.length; i++) assert.ok(key(numbers[i - 1]) < key(numbers[i]), `${rising[i - 1]} < ${rising[i]}`);
  // z from 100 on is Gasho's (Stable), which has no MSI.
  for (const wrong of ["1.8", "256.0.0", "1.8.0-rc.1", "1.128000.0", "1.8.100"]) assert.throws(() => msiVersion(wrong), wrong);
});

// 6: a folder is taken away only when it is empty.
test("the MSI names every folder it makes to be taken away, and no folder whole", () => {
  const { text } = source();
  const made = [...text.matchAll(/<Directory Id="(\w+)" Name="[^"]*"/g)].map((m) => m[1]).filter((id) => id !== "TARGETDIR");
  const removed = elements(text, "RemoveFolder");
  assert.deepEqual(removed.map((r) => r.of.Directory).sort(), made.sort());
  assert.ok(removed.every((r) => r.of.On === "uninstall"));
  assert.doesNotMatch(text, /RemoveFolderEx/);
  // What the app wrote beside itself (this_machine.rs), for the next version's to do its own.
  const files = elements(text, "RemoveFile").map((r) => r.of);
  assert.deepEqual(files.map((f) => [f.Name, f.On]), [[MSI_DONE, "uninstall"]]);
  assert.ok(read("crates/core/src/server_setup/this_machine.rs").includes(`"${MSI_DONE}"`));
});

// 1 and 7
test("the release makes the MSI of Gasho Canary alone, where the commit it builds can, and attests it", () => {
  const build = read(".github/workflows/release-build.yml").replace(/^\s*#.*\n/gm, "");
  const step = build.split(/\n(?= {6}- )/).find((s) => s.includes("scripts/msi.ts")) ?? "";
  assert.match(step, /if: matrix\.platform == 'windows-x64' && inputs\.features == 'canary' && hashFiles\('scripts\/msi\.ts'\) != ''/);
  assert.match(step, /GASHO_NATIVE_FEATURES: \$\{\{ inputs\.features \}\}/);
  assert.ok(build.indexOf("node scripts/native.ts ${{ matrix.platform }}") < build.indexOf("scripts/msi.ts"));
  assert.ok(build.indexOf("scripts/msi.ts") < build.indexOf("actions/upload-artifact"));
  assert.ok(build.includes("\n            dist/release/*.msi\n"));
  assert.equal(packageFiles(GASHO_CANARY, "1.8.0").msi, "gasho-canary-windows-x64.msi");
  assert.notEqual(packageFiles(GASHO, "1.8.0").msi, packageFiles(GASHO_CANARY, "1.8.0").msi);
});

// 1 to 6, on a Windows that is used for nothing else.
test("the MSI is installed, updated and taken away by a user who is no administrator", () => {
  const text = read(".github/workflows/msi.yml");
  assert.match(text, /runs-on: windows-latest/);
  assert.match(text, /check-msi-as\.ps1/);
  assert.doesNotMatch(text, /secrets\./);
  assert.match(read("scripts/check-msi-as.ps1"), /S-1-5-32-544/);
});
