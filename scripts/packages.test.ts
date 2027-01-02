// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Gasho Canary's packages for Linux (packages.ts) and the gasho-daemon in them (daemon.ts): what they are made of, without
// making them: node --test scripts/*.test.ts. They are made, installed, opened and taken away again in the workflow
// packages.yml (check-install.ts). The conditions are those of 4rtofl/Gasho.GPUI#1270.
import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { GASHO, GASHO_CANARY, packageFiles } from "./app.ts";
import { strays } from "./check-install.ts";
import { daemonProblem, daemonRelease } from "./daemon.ts";
import { fakeDaemon } from "./fake-app.ts";
import { MSI_INSTALLED_BY } from "./msi.ts";
import { ROOT } from "./native.ts";
import { LICENSES } from "./pack.ts";
import { desktopEntry, INSTALLED_BY, layOut, NFPM_KINDS, nfpmConfig, type NfpmKind, places, runtimeWithId, section } from "./packages.ts";

const workflow = (name: string) => fs.readFileSync(path.join(ROOT, ".github/workflows", `${name}.yml`), "utf8").replace(/^\s*#.*\n/gm, "");
const KINDS = Object.keys(NFPM_KINDS) as NfpmKind[];
const TREE = { folder: "/t/app", entry: "/t/entry.desktop", icon: "/t/icon.png" };

interface Content {
  src: string;
  dst: string;
  type?: string;
}
const contents = (app: typeof GASHO, kind: NfpmKind) => nfpmConfig(app, kind, "1.8.0", TREE).contents as Content[];

/** An ELF file with the sections `named`, of the bytes beside each. */
function elfWith(named: Record<string, Buffer>): Buffer {
  const names = ["", ".shstrtab", ...Object.keys(named)];
  const table = Buffer.from(names.map((n) => `${n}\0`).join(""), "latin1");
  const bodies = [Buffer.alloc(0), table, ...Object.values(named)];
  const header = Buffer.alloc(64);
  header.write("\x7fELF", 0, "latin1");
  header[4] = 2;
  header[5] = 1;
  let at = 64;
  const sections = bodies.map((body, i) => {
    const s = Buffer.alloc(64);
    s.writeUInt32LE(table.indexOf(`${names[i]}\0`, 0, "latin1"), 0);
    s.writeBigUInt64LE(BigInt(at), 24);
    s.writeBigUInt64LE(BigInt(body.length), 32);
    at += body.length;
    return s;
  });
  header.writeBigUInt64LE(BigInt(at), 40);
  header.writeUInt16LE(64, 58);
  header.writeUInt16LE(sections.length, 60);
  header.writeUInt16LE(1, 62);
  return Buffer.concat([header, ...bodies, ...sections]);
}

// 1
test("what is installed has the program, the gasho-daemon that came with it, the licenses, and what installed it", () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-packages-"));
  try {
    const program = path.join(dir, "program");
    fs.writeFileSync(program, "the program\n");
    const app = path.join(dir, "app");
    layOut(app, { program, daemon: fakeDaemon(path.join(dir, "daemon")), by: "apt" });
    const mode = (f: string) => fs.statSync(path.join(app, f)).mode & 0o777;
    for (const f of ["gasho-gpui", "gasho-daemon/gasho-daemon", "gasho-daemon/gasho-terminal-host"]) assert.equal(mode(f), 0o755, f);
    assert.ok(fs.existsSync(path.join(app, "gasho-daemon/claude-plugin/plugin.json")));
    for (const l of LICENSES) assert.equal(mode(l), 0o644, l);
    assert.equal(fs.readFileSync(path.join(app, INSTALLED_BY), "utf8"), "apt\n");
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

// 8: the app says the command of what INSTALLED_BY names.
test("what each package says it is installed by is known to the app", () => {
  const place = fs.readFileSync(path.join(ROOT, "crates/core/src/self_update/place.rs"), "utf8");
  assert.ok(place.includes(`pub const INSTALLED_BY: &str = "${INSTALLED_BY}";`));
  for (const by of [...Object.values(NFPM_KINDS), "brew", "appimage ", MSI_INSTALLED_BY]) assert.ok(place.includes(`"${by}"`), by);
});

// 1: what a release is made with, by its SHA-256.
test("gasho-daemon is taken only as its release's manifest.json says it", () => {
  const bytes = Buffer.from("the tarball");
  const sha256 = crypto.createHash("sha256").update(bytes).digest("hex");
  const told = { file: "gasho-daemon-linux-x64.tar.gz", sha256, size: bytes.length };
  const manifest = (platform: unknown, version: unknown = "1.187.0") => JSON.stringify({ version, platforms: { "linux-x64": platform } });
  const release = daemonRelease(manifest(told), "linux-x64");
  assert.deepEqual(release, { version: "1.187.0", ...told });
  assert.equal(daemonProblem(bytes, release), undefined);
  assert.match(daemonProblem(Buffer.from("the tarbalL"), release) ?? "", /has sha256/);
  assert.match(daemonProblem(Buffer.from("cut"), release) ?? "", /is 3 bytes/);
  assert.throws(() => daemonRelease(manifest(told), "windows-x64"), /no release for windows-x64/);
  assert.throws(() => daemonRelease(manifest(told, "latest"), "linux-x64"), /no version/);
  for (const wrong of [{ file: "../x.tar.gz" }, { sha256: "abc" }, { size: "1" }]) assert.throws(() => daemonRelease(manifest({ ...told, ...wrong }), "linux-x64"), /not its form/);
});

// 11
test("Gasho's packages and Gasho Canary's have no name and no file in common", () => {
  const files = (app: typeof GASHO) => Object.values(packageFiles(app, "1.8.0"));
  assert.ok(files(GASHO).every((f) => !files(GASHO_CANARY).includes(f)));
  assert.notEqual(GASHO.package, GASHO_CANARY.package);
  for (const kind of KINDS) {
    const of = (app: typeof GASHO) => contents(app, kind).map((c) => c.dst);
    assert.ok(of(GASHO).every((f) => !of(GASHO_CANARY).includes(f)), kind);
    const { name, conflicts, replaces, provides } = nfpmConfig(GASHO_CANARY, kind, "1.8.0", TREE);
    assert.equal(name, "gasho-canary");
    assert.deepEqual([conflicts, replaces, provides], [undefined, undefined, undefined]);
  }
});

// 12: a package manager takes away what it put, when nothing else is put by a script.
test("a package puts files in its own places alone, and runs no script", () => {
  const at = places(GASHO_CANARY);
  for (const kind of KINDS) {
    const config = nfpmConfig(GASHO_CANARY, kind, "1.8.0", TREE);
    assert.equal(config.scripts, undefined);
    assert.deepEqual(contents(GASHO_CANARY, kind).map((c) => c.dst), [at.folder, at.command, at.entry, at.icon]);
  }
  assert.deepEqual(strays(["/usr", "/usr/lib", at.folder, `${at.folder}/gasho-gpui`, at.command, at.entry, at.icon]), []);
  assert.deepEqual(strays(["/etc", "/usr/lib/gasho", "/usr/bin/gasho"]), ["/etc", "/usr/lib/gasho", "/usr/bin/gasho"]);
});

// 7
test("the desktop entry starts the command, with the app's id, and says what the app is in every language", () => {
  const entry = desktopEntry(GASHO_CANARY, "/usr/bin/gasho-canary");
  const lines = entry.split("\n");
  for (const line of ["[Desktop Entry]", "Type=Application", "Name=Gasho Canary", "Exec=/usr/bin/gasho-canary", "Icon=gasho-gpui-canary", "StartupWMClass=gasho-gpui-canary", "Comment[ja]=Gasho Canary のネイティブアプリ"]) assert.ok(lines.includes(line), line);
  const languages = fs.readdirSync(path.join(ROOT, "locales"), { withFileTypes: true }).filter((e) => e.isDirectory()).length;
  assert.equal(lines.filter((l) => l.startsWith("Comment")).length, languages);
  assert.ok(lines.some((l) => l.startsWith("Comment[zh_CN]=")) && lines.some((l) => l.startsWith("Comment[pt_BR]=")));
  assert.doesNotMatch(entry, /\{|\$/, "nothing is left to be filled in");
  const homebrews = desktopEntry(GASHO_CANARY, "/usr/bin/gasho-canary", ROOT, "another-icon");
  assert.equal(homebrews, entry.replace("Icon=gasho-gpui-canary\n", "Icon=another-icon\n"), "its windows are the same app's");
});

// 5: the app tells the AppImage it runs from by the id in it.
test("the id of an AppImage goes into its runtime, which stays the same otherwise", () => {
  const id = Buffer.from("0123456789abcdef");
  const runtime = elfWith({ ".text": Buffer.from("the program"), ".digest_md5": Buffer.alloc(16) });
  const out = runtimeWithId(runtime, id);
  const at = section(runtime, ".digest_md5")!;
  assert.equal(at.size, 16);
  assert.deepEqual(out.subarray(at.offset, at.offset + 16), id);
  assert.equal(out.length, runtime.length);
  out.fill(0, at.offset, at.offset + 16);
  assert.deepEqual(out, runtime);
  assert.throws(() => runtimeWithId(elfWith({ ".text": id }), id), /has no \.digest_md5/);
  assert.throws(() => section(Buffer.from("not a program"), ".text"), /not a 64-bit ELF/);
});

// 1, 3 and 7.
test("the release makes the packages of Gasho Canary alone, where the commit it builds can, and attests them", () => {
  const build = workflow("release-build");
  const step = build.split(/\n(?= {6}- )/).find((s) => s.includes("scripts/packages.ts")) ?? "";
  assert.match(step, /if: matrix\.platform == 'linux-x64' && inputs\.features == 'canary' && hashFiles\('scripts\/packages\.ts'\) != ''/);
  assert.match(step, /GASHO_NATIVE_FEATURES: \$\{\{ inputs\.features \}\}/);
  assert.ok(build.indexOf("node scripts/native.ts ${{ matrix.platform }}") < build.indexOf("scripts/packages.ts"));
  assert.ok(build.indexOf("scripts/packages.ts") < build.indexOf("actions/upload-artifact"));
  for (const ending of ["tar.gz", "zip", "dmg", "AppImage", "deb", "rpm", "pkg.tar.zst"]) assert.ok(build.includes(`\n            dist/release/*.${ending}\n`), ending);
});

// 4, 7, 9 and 12: on the systems of the conditions, each in a container of its own.
test("the packages are installed, opened and taken away on Ubuntu 22.04 and 24.04, Fedora and Arch Linux", () => {
  const text = workflow("packages");
  for (const image of ["ubuntu:22.04", "ubuntu:24.04", "fedora:latest", "archlinux:latest"]) assert.ok(text.includes(image), image);
  for (const file of ["*.deb", "*.rpm", "*.pkg.tar.zst", "*.AppImage", "*.tar.gz"]) assert.ok(text.includes(`gasho-canary${file === "*.deb" ? "_" : "-"}${file}`), file);
  assert.match(text, /node scripts\/check-install\.ts/);
  assert.match(text, /--device \/dev\/fuse/);
  assert.doesNotMatch(text, /secrets\./);
});
