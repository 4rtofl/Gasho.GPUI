// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Gasho Canary's packages for Linux (4rtofl/Gasho.Epic#2168), beside the .tar.gz that stays as it is (pack.ts). Each has
// the program that native.ts built, the gasho-daemon that is the latest now (daemon.ts), and the licenses:
//
//   gasho-canary_<version>_amd64.deb            /usr/lib/gasho-canary/, its command /usr/bin/gasho-canary, the desktop
//   gasho-canary-<version>-1.x86_64.rpm         entry and the icon. Nothing else, and no script: what it puts goes away
//   gasho-canary-<version>-1-x86_64.pkg.tar.zst with it, and the person's settings are in their own folder
//   gasho-canary-linux-x64.AppImage             one file, which the app replaces as it updates itself
//                                               (crates/core/src/self_update/place.rs). Its runtime needs no libfuse2
//   gasho-canary-linux-x64.tar.gz               what Homebrew unpacks: the AppImage's files, which need no FUSE
//
// In the last two, the libraries that a desktop may not have go along, from the machine that builds (Ubuntu 22.04, whose
// glibc the program needs too), and the program looks for them beside itself (its RUNPATH). In the first three, the
// package manager gets them.
//
// The file `installed-by` beside the program says which of them it came in: the app then does not replace what a package
// manager keeps, and says its command instead.
//
// It runs on Linux after native.ts, and needs patchelf, squashfs-tools, rpm and zstd. They go to native/linux-x64/packages/, from where
// pack.ts takes them, and what is in each is read again here (packageProblems). Only Gasho Canary has them: Gasho's release
// stays as it is.
//
//   node scripts/packages.ts
import { execFile, execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { promisify } from "node:util";
import { GASHO_CANARY, homebrewId, type MacApp, packageFiles, PACKAGES } from "./app.ts";
import { DAEMON_FOLDER, DAEMON_PROGRAMS, download, fetchDaemon } from "./daemon.ts";
import { glibcProblems } from "./elf.ts";
import { featuresOf, NATIVE, ROOT } from "./native.ts";
import { gpuiVersion, LICENSES } from "./pack.ts";

/** The file beside the program that says what put it there (place.rs's INSTALLED_BY). */
export const INSTALLED_BY = "installed-by";
/** The kinds nFPM makes, and what each says in INSTALLED_BY. */
export const NFPM_KINDS = { deb: "apt", rpm: "dnf", archlinux: "pacman" } as const;
export type NfpmKind = keyof typeof NFPM_KINDS;

/** A tool or a part that is downloaded: one version, by its SHA-256. */
interface Pinned {
  url: string;
  sha256: string;
}
/** github.com/goreleaser/nfpm (MIT), which writes the .deb, the .rpm and pacman's package. */
const NFPM: Pinned = {
  url: "https://github.com/goreleaser/nfpm/releases/download/v2.49.2/nfpm_2.49.2_Linux_x86_64.tar.gz",
  sha256: "494554fc9105c0bcea5c5e8e6cb9b4ac155ff5b22f27501c9e9e8d8803ca1c15",
};
/** github.com/AppImage/type2-runtime (MIT), the start of an AppImage: a static program that mounts the rest of the file
 * with the machine's fusermount, and asks for no libfuse. */
const RUNTIME: Pinned = {
  url: "https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64",
  sha256: "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d",
};

async function pinned({ url, sha256 }: Pinned): Promise<Buffer> {
  const bytes = await download(url);
  const hash = crypto.createHash("sha256").update(bytes).digest("hex");
  if (hash !== sha256) throw new Error(`${url} has sha256 ${hash}, not ${sha256}`);
  return bytes;
}

/** The libraries that go along in the AppImage and Homebrew's archive, and the Debian package each is from. Those the
 * program needs beside them are on every desktop (libxcb, libwayland, the Vulkan loader and its driver). */
const LIBRARIES: Record<string, string> = {
  "libxkbcommon.so.0": "libxkbcommon0",
  "libxkbcommon-x11.so.0": "libxkbcommon-x11-0",
  "libxcb-xkb.so.1": "libxcb-xkb1",
};
const LIBRARY_DIR = "/usr/lib/x86_64-linux-gnu";

/** What each package manager gets beside the app: the libraries the program links (`readelf -d`) or opens as it runs. */
const DEPENDS: Record<NfpmKind, { depends: string[]; recommends: string[] }> = {
  deb: {
    depends: ["libc6 (>= 2.35)", "libgcc-s1", "libxcb1", "libxkbcommon0", "libxkbcommon-x11-0", "libvulkan1", "mesa-vulkan-drivers | vulkan-icd"],
    recommends: ["libasound2 | libasound2t64"],
  },
  rpm: {
    depends: ["glibc >= 2.35", "libgcc", "libxcb", "libxkbcommon", "libxkbcommon-x11", "vulkan-loader"],
    recommends: ["mesa-vulkan-drivers", "alsa-lib"],
  },
  archlinux: {
    depends: ["glibc", "gcc-libs", "libxcb", "libxkbcommon", "libxkbcommon-x11", "vulkan-icd-loader", "vulkan-driver", "alsa-lib"],
    recommends: [],
  },
};

/** The text `id` of app.ftl in each language of root's locales, with the app's name in it. */
function comments(root: string, id: string, name: string): [string, string][] {
  return fs
    .readdirSync(path.join(root, "locales"), { withFileTypes: true })
    .filter((e) => e.isDirectory())
    .flatMap((e): [string, string][] => {
      const file = path.join(root, "locales", e.name, "app.ftl");
      const text = fs.existsSync(file) ? new RegExp(`^${id} = (.*)$`, "m").exec(fs.readFileSync(file, "utf8"))?.[1] : undefined;
      return text ? [[e.name, text.replace(/\{ \$name \}/g, name)]] : [];
    })
    .sort(([a], [b]) => (a < b ? -1 : 1));
}

/** A language's tag as the desktop entry has it: `pt-BR` is `pt_BR`, and Chinese is told by the country. */
function desktopLocale(tag: string): string {
  return { "zh-Hans": "zh_CN", "zh-Hant": "zh_TW" }[tag] ?? tag.replace("-", "_");
}

/** The desktop entry that starts `exec`, as crates/core/src/app_icon.rs writes the person's own, in every language. */
export function desktopEntry(app: MacApp, exec: string, root = ROOT, icon = app.id): string {
  const { name } = app;
  const all = comments(root, "app-desktop-comment", name);
  const english = all.find(([tag]) => tag === "en")?.[1] ?? name;
  return [
    "[Desktop Entry]",
    "Type=Application",
    `Name=${name}`,
    `Comment=${english}`,
    ...all.filter(([tag]) => tag !== "en").map(([tag, text]) => `Comment[${desktopLocale(tag)}]=${text}`),
    `Exec=${exec}`,
    `Icon=${icon}`,
    `StartupWMClass=${app.id}`,
    "Terminal=false",
    "Categories=Development;",
    "",
  ].join("\n");
}

/** Where a package puts the app: its folder, its command, its desktop entry and its icon. Nothing else. */
export function places(app: MacApp): { folder: string; command: string; entry: string; icon: string } {
  return {
    folder: `/usr/lib/${app.package}`,
    command: `/usr/bin/${app.package}`,
    entry: `/usr/share/applications/${app.id}.desktop`,
    icon: `/usr/share/icons/hicolor/256x256/apps/${app.id}.png`,
  };
}

/** nFPM's configuration of the package `kind`, as JSON (which is YAML): `tree` has the app's folder, the entry and the icon. */
export function nfpmConfig(app: MacApp, kind: NfpmKind, version: string, tree: { folder: string; entry: string; icon: string }): Record<string, unknown> {
  const at = places(app);
  const homepage = "https://gasho.app";
  return {
    name: app.package,
    arch: "amd64",
    platform: "linux",
    version,
    release: "1",
    section: "devel",
    priority: "optional",
    maintainer: "4rtofl (https://github.com/4rtofl/Gasho.GPUI)",
    vendor: "4rtofl",
    homepage,
    license: "MPL-2.0",
    description: `${app.name}, an app to run AI coding agents side by side`,
    ...DEPENDS[kind],
    contents: [
      { src: tree.folder, dst: at.folder, type: "tree" },
      { src: `${at.folder}/gasho-gpui`, dst: at.command, type: "symlink" },
      { src: tree.entry, dst: at.entry, file_info: { mode: 0o644 } },
      { src: tree.icon, dst: at.icon, file_info: { mode: 0o644 } },
    ],
    deb: { compression: "zstd" },
    rpm: { compression: "zstd", packager: "4rtofl" },
    archlinux: { packager: "4rtofl" },
  };
}

/** The name of the section of the runtime that is for a digest of the AppImage, which nothing reads: the id goes there. */
const ID_SECTION = ".digest_md5";

/**
 * The runtime with `id` (16 bytes) in it. The app's INSTALLED_BY says the same, so that it knows the file it runs from: what
 * the environment variable APPIMAGE names could be another (place.rs).
 */
export function runtimeWithId(runtime: Buffer, id: Buffer): Buffer {
  const at = section(runtime, ID_SECTION);
  if (!at || at.size !== id.length) throw new Error(`the AppImage's runtime has no ${ID_SECTION} of ${id.length} bytes`);
  const out = Buffer.from(runtime);
  id.copy(out, at.offset);
  return out;
}

/** Where the section `name` of a 64-bit little-endian ELF program is in its file. */
export function section(elf: Buffer, name: string): { offset: number; size: number } | undefined {
  if (elf.toString("latin1", 0, 4) !== "\x7fELF" || elf[4] !== 2 || elf[5] !== 1) throw new Error("not a 64-bit ELF program");
  const table = Number(elf.readBigUInt64LE(40));
  const size = elf.readUInt16LE(58);
  const header = (i: number) => {
    const at = table + i * size;
    return { name: elf.readUInt32LE(at), offset: Number(elf.readBigUInt64LE(at + 24)), size: Number(elf.readBigUInt64LE(at + 32)) };
  };
  const names = header(elf.readUInt16LE(62));
  for (let i = 0; i < elf.readUInt16LE(60); i++) {
    const s = header(i);
    const start = names.offset + s.name;
    if (elf.toString("latin1", start, elf.indexOf(0, start)) === name) return { offset: s.offset, size: s.size };
  }
  return undefined;
}

/** Where the files of an AppImage start: where its runtime, an ELF program, ends. */
export function appImageOffset(file: Buffer): number {
  return Number(file.readBigUInt64LE(40)) + file.readUInt16LE(58) * file.readUInt16LE(60);
}

/** Where Homebrew on Linux puts commands, which a desktop may not look in. It has casks in this place alone. */
const HOMEBREW_BIN = "/home/linuxbrew/.linuxbrew/bin";

/** What starts the app in an AppImage. The variables of the runtime that are about how it was started are not for the
 * programs the app starts. */
const APP_RUN = `#!/bin/sh
unset ARGV0 OWD
exec "$APPDIR/gasho-gpui" "$@"
`;

/** Runs a program, while others run; what it says is in the error when it fails. */
const run = promisify(execFile);

function put(from: string, to: string, mode: number): void {
  fs.mkdirSync(path.dirname(to), { recursive: true });
  fs.copyFileSync(from, to);
  fs.chmodSync(to, mode);
}

/** Lays the app's folder out in `dir`: the program, as `name`, its gasho-daemon, the licenses and what it is installed by. */
export function layOut(dir: string, { program, daemon, by, name = "gasho-gpui", root = ROOT }: { program: string; daemon: string; by: string; name?: string; root?: string }): void {
  put(program, path.join(dir, name), 0o755);
  fs.cpSync(daemon, path.join(dir, DAEMON_FOLDER), { recursive: true });
  for (const l of LICENSES) put(path.join(root, "assets", l), path.join(dir, l), 0o644);
  put(path.join(root, "LICENSE"), path.join(dir, "licenses/gasho-gpui-MPL.txt"), 0o644);
  fs.writeFileSync(path.join(dir, INSTALLED_BY), `${by}\n`, { mode: 0o644 });
}

/** Puts LIBRARIES beside the program in `dir`, with their licenses, for it to find them there. */
function bundleLibraries(dir: string): void {
  for (const [library, from] of Object.entries(LIBRARIES)) {
    const to = path.join(dir, "lib", library);
    put(path.join(LIBRARY_DIR, library), to, 0o755);
    const problems = glibcProblems(fs.readFileSync(to));
    if (problems.length > 0) throw new Error(`${library}: ${problems.join("; ")}`);
    execFileSync("patchelf", ["--set-rpath", "$ORIGIN", to]);
    put(`/usr/share/doc/${from}/copyright`, path.join(dir, "licenses", `${from}.txt`), 0o644);
  }
  execFileSync("patchelf", ["--set-rpath", "$ORIGIN/lib", path.join(dir, "gasho-gpui")]);
}

/** Downloads nFPM into the folder `dir`, and gives its program. */
export async function nfpmProgram(dir: string): Promise<string> {
  fs.mkdirSync(dir);
  const archive = path.join(dir, "nfpm.tar.gz");
  fs.writeFileSync(archive, await pinned(NFPM));
  execFileSync("tar", ["-xzf", archive, "-C", dir, "nfpm"]);
  return path.join(dir, "nfpm");
}

/** Builds every package of Linux for `app` from native/linux-x64/gasho-gpui into native/linux-x64/packages/. */
export async function buildPackages(app: MacApp, root = ROOT): Promise<void> {
  const native = path.join(root, NATIVE, "linux-x64");
  const program = path.join(native, "gasho-gpui");
  if (!fs.existsSync(program)) throw new Error("no gasho-gpui built in native/linux-x64: build it first (scripts/native.ts)");
  const out = path.join(native, PACKAGES);
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(out, { recursive: true });
  const version = gpuiVersion(root);
  const files = packageFiles(app, version);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-packages-"));
  const at = (...p: string[]) => path.join(tmp, ...p);
  try {
    const daemon = at("daemon");
    const [daemonVersion, nfpm, runtime] = await Promise.all([fetchDaemon("linux-x64", daemon), nfpmProgram(at("nfpm")), pinned(RUNTIME)]);

    const icon = path.join(root, app.icons, "icon-256.png");
    const entry = at("entry.desktop");
    fs.writeFileSync(entry, desktopEntry(app, places(app).command, root));
    // At the same time, each with files of its own: the release waits for the slowest alone.
    const nfpms = (Object.entries(NFPM_KINDS) as [NfpmKind, string][]).map(([kind, by]) => {
      const folder = at(kind);
      layOut(folder, { program, daemon, by, root });
      const config = at(`${kind}.json`);
      fs.writeFileSync(config, JSON.stringify(nfpmConfig(app, kind, version, { folder, entry, icon })));
      return run(nfpm, ["package", "--config", config, "--packager", kind, "--target", path.join(out, files[kind])]);
    });

    // The same files for both, but what each is installed by, and the name of Homebrew's icon.
    const [brew, image] = ["brew", "image"].map((into) => {
      const tree = at(into, app.package);
      layOut(tree, { program, daemon, by: "brew", root });
      bundleLibraries(tree);
      put(icon, path.join(tree, `${app.id}.png`), 0o644);
      fs.writeFileSync(path.join(tree, `${app.id}.desktop`), desktopEntry(app, `${HOMEBREW_BIN}/${app.package}`, root, into === "brew" ? homebrewId(app) : app.id));
      return tree;
    });
    const tar = run("tar", ["--sort=name", "--owner=0", "--group=0", "--numeric-owner", "--mtime=@0", "--use-compress-program=gzip -n", "-cf", path.join(out, files.brew), "-C", path.dirname(brew), app.package]);

    const id = crypto.createHash("sha256").update(`${version}\0${daemonVersion}\0`).update(fs.readFileSync(program)).digest().subarray(0, 16);
    fs.writeFileSync(path.join(image, INSTALLED_BY), `appimage ${id.toString("hex")}\n`);
    fs.writeFileSync(path.join(image, "AppRun"), APP_RUN, { mode: 0o755 });
    fs.symlinkSync(`${app.id}.png`, path.join(image, ".DirIcon"));
    const squashfs = at("image.squashfs");
    await run("mksquashfs", [image, squashfs, "-root-owned", "-noappend", "-no-progress", "-quiet", "-comp", "zstd", "-Xcompression-level", "15", "-b", "256K", "-mkfs-time", "0", "-all-time", "0"]);
    fs.writeFileSync(path.join(out, files.appimage), Buffer.concat([runtimeWithId(runtime, id), fs.readFileSync(squashfs)]), { mode: 0o755 });
    await Promise.all([...nfpms, tar]);
    const problems = packageProblems(app, out, version);
    if (problems.length > 0) throw new Error(problems.join("\n"));
    for (const f of fs.readdirSync(out).sort()) console.log(`${f} ${fs.statSync(path.join(out, f)).size} bytes, with gasho-daemon ${daemonVersion}`);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

/** The paths a package has, each from the app's folder in it, as its own tools read it. */
function listed(app: MacApp, file: string): string[] {
  const read = (command: string, ...args: string[]) => execFileSync(command, args, { encoding: "utf8", maxBuffer: 64 << 20 }).split("\n").filter(Boolean);
  const folder = `${places(app).folder.slice(1)}/`;
  const inFolder = (paths: string[], from: string) => paths.map((p) => p.replace(/^\.?\//, "")).filter((p) => p.startsWith(from)).map((p) => p.slice(from.length));
  if (file.endsWith(".deb")) return inFolder(read("sh", "-c", 'dpkg-deb --fsys-tarfile "$0" | tar -t', file), folder);
  if (file.endsWith(".rpm")) return inFolder(read("rpm", "-qlp", file), folder);
  if (file.endsWith(".zst")) return inFolder(read("tar", "--zstd", "-tf", file), folder);
  if (file.endsWith(".tar.gz")) return inFolder(read("tar", "-tzf", file), `${app.package}/`);
  return inFolder(read("unsquashfs", "-l", "-o", String(appImageOffset(fs.readFileSync(file))), file), "squashfs-root/");
}

/** What is wrong with the packages of `app` in `dir`: one that is missing, or is without the app or its gasho-daemon. */
export function packageProblems(app: MacApp, dir: string, version: string): string[] {
  const { dmg: _, msi: _msi, ...files } = packageFiles(app, version);
  return Object.values(files).flatMap((file) => {
    if (!fs.existsSync(path.join(dir, file))) return [`${file} is not there`];
    const has = listed(app, path.join(dir, file));
    const want = ["gasho-gpui", INSTALLED_BY, ...LICENSES, ...DAEMON_PROGRAMS.map((p) => `${DAEMON_FOLDER}/${p}`)];
    return want.filter((p) => !has.includes(p)).map((p) => `${file} has no ${p}`);
  });
}

if (import.meta.main) {
  if (!featuresOf().includes("canary")) throw new Error("only Gasho Canary has packages (GASHO_NATIVE_FEATURES=canary)");
  await buildPackages(GASHO_CANARY);
}
