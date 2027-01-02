// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Installs one of Gasho Canary's packages for Linux (packages.ts) as a person does, opens the app it has, and takes it
// away again (4rtofl/Gasho.GPUI#1270's completion conditions 4, 7, 9, 10, 11 and 12). It changes the machine: it runs in a
// container made for it alone (.github/workflows/packages.yml), as root, with Xvfb, a Vulkan driver, and for the AppImage
// /dev/fuse and fusermount3.
//
//   - the package manager gets what the package needs, and puts files only where packages.ts says (places)
//   - the app connects, opens its window and goes on (check-launch.ts), with a home that has nothing in it
//   - the gasho-daemon that came with it is beside the running program, and installs itself into the person's folder,
//     from where it runs; one that is newer there is not replaced (gasho-daemon install, as the app asks it)
//   - the app writes a desktop entry only for the AppImage, which starts the AppImage
//   - once it is taken away, none of its files is left, and the person's settings and gasho-daemon are
//
//   xvfb-run node scripts/check-install.ts <package>
import { execFileSync, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { GASHO_CANARY, packageFiles } from "./app.ts";
import { launch } from "./check-launch.ts";
import { DAEMON_FOLDER } from "./daemon.ts";
import { places } from "./packages.ts";

const app = GASHO_CANARY;
const at = places(app);

interface Manager {
  install(file: string): void;
  /** The files and folders of the installed package. */
  list(): string[];
  remove(): void;
}

const run = (command: string, ...args: string[]) => execFileSync(command, args, { stdio: ["ignore", "ignore", "inherit"], env: { ...process.env, DEBIAN_FRONTEND: "noninteractive" } });
const lines = (command: string, ...args: string[]) => execFileSync(command, args, { encoding: "utf8" }).split("\n").filter(Boolean);

/** The package manager of a kind of package, told by the file's name. */
function managerOf(file: string): Manager | undefined {
  const name = app.package;
  if (file.endsWith(".deb")) {
    return {
      install: (f) => {
        run("apt-get", "update", "-qq");
        run("apt-get", "install", "-y", "-qq", "--no-install-recommends", f);
      },
      list: () => lines("dpkg", "-L", name).filter((f) => f !== "/."),
      remove: () => run("apt-get", "purge", "-y", "-qq", name),
    };
  }
  if (file.endsWith(".rpm")) {
    return {
      install: (f) => run("dnf", "install", "-y", "-q", "--setopt=install_weak_deps=False", f),
      list: () => lines("rpm", "-ql", name),
      remove: () => run("dnf", "remove", "-y", "-q", name),
    };
  }
  if (file.endsWith(".pkg.tar.zst")) {
    return {
      install: (f) => run("pacman", "-U", "--noconfirm", f),
      list: () => lines("pacman", "-Qlq", name).map((f) => f.replace(/\/$/, "")),
      remove: () => run("pacman", "-Rns", "--noconfirm", name),
    };
  }
  return undefined;
}

/** The files a package may have: those of its folder, its command, its entry and its icon, and the folders above them. */
export function strays(files: string[]): string[] {
  const own = [at.command, at.entry, at.icon];
  return files.filter((f) => !own.includes(f) && f !== at.folder && !f.startsWith(`${at.folder}/`) && ![at.folder, ...own].some((o) => o.startsWith(`${f}/`)));
}

/** What is wrong with the package `file`, installed on this machine, used and taken away again. */
async function checkInstall(file: string): Promise<string[]> {
  const problems: string[] = [];
  const say = (ok: boolean, what: string) => (ok ? console.log(`✓ ${what}`) : problems.push(what));
  const home = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-home-"));
  // The person's: nothing of the machine's is said to the app.
  for (const name of Object.keys(process.env)) if (/^(XDG_|GASHO_)/.test(name)) delete process.env[name];
  process.env.HOME = home;
  const settings = path.join(home, ".config/gasho/gpui-canary.json");
  fs.mkdirSync(path.dirname(settings), { recursive: true });
  fs.writeFileSync(settings, "{}\n");

  const manager = managerOf(file);
  let program: string;
  let files: string[];
  if (manager) {
    manager.install(file);
    files = manager.list();
    say(strays(files).length === 0, `it puts files only in its own places: ${strays(files).slice(0, 5).join(", ") || "none elsewhere"}`);
    say([at.command, at.entry, at.icon].every((f) => files.includes(f)), "it has its command, its desktop entry and its icon");
    program = at.command;
  } else {
    const folder = path.join(home, "Applications");
    fs.mkdirSync(folder);
    if (file.endsWith(".AppImage")) {
      say(!execFileSync("ldconfig", ["-p"], { encoding: "utf8" }).includes("libfuse.so.2"), "this machine has no libfuse2");
      program = path.join(folder, path.basename(file));
      fs.copyFileSync(file, program);
      fs.chmodSync(program, 0o755);
      files = [program];
    } else {
      // As Homebrew does: unpacked into a folder of its own, with a link to the program as the command.
      run("tar", "-xzf", file, "-C", folder);
      program = path.join(folder, app.package, "gasho-gpui");
      files = [path.join(folder, app.package)];
    }
  }

  const daemonHome = path.join(home, ".local/share/gasho/daemon");
  const installed = path.join(daemonHome, "current/gasho-daemon");
  const result = await launch(program, {
    during: (pid) => {
      // Beside the program that runs, as the app looks for it (crates/core/src/server_setup/this_machine.rs).
      const bundled = path.join(path.dirname(fs.readlinkSync(`/proc/${pid}/exe`)), DAEMON_FOLDER, "gasho-daemon");
      const version = execFileSync(bundled, ["version"], { encoding: "utf8" }).trim();
      const r = spawnSync(bundled, ["install"], { encoding: "utf8" });
      // A container has no systemd of the person to keep it running: the files are put all the same.
      if (r.status !== 0) console.log(`gasho-daemon install: ${`${r.stdout}${r.stderr}`.trim()}`);
      const there = spawnSync(installed, ["version"], { encoding: "utf8" }).stdout?.trim();
      say(there === version, `the gasho-daemon ${version} that came with it is in the person's folder, and runs there (${there || "not there"})`);
      say(fs.realpathSync(installed).startsWith(fs.realpathSync(home)), "what runs there is a copy, not the app's");
    },
  });
  for (const p of result.problems) problems.push(p);
  say(result.problems.length === 0, `it connected to the hub, opened its window and kept running (${result.routes.join(", ")})`);

  const own = path.join(home, `.local/share/applications/${app.id}.desktop`);
  const exec = fs.existsSync(own) ? /^Exec=(.*)$/m.exec(fs.readFileSync(own, "utf8"))?.[1] : undefined;
  if (file.endsWith(".AppImage")) say(exec === program, `the desktop entry starts the AppImage (${exec})`);
  else say(exec === undefined, `the app leaves the desktop entry to what installed it (${exec ?? "none of its own"})`);

  if (manager) manager.remove();
  else for (const f of files) fs.rmSync(f, { recursive: true });
  // The folders that were there before it are others' too.
  const left = files.filter((f) => fs.existsSync(f) && !fs.statSync(f).isDirectory());
  say(left.length === 0 && !fs.existsSync(at.folder), `nothing of it is left once it is taken away: ${left.slice(0, 5).join(", ") || "none"}`);
  say(fs.readFileSync(settings, "utf8") === "{}\n", "the person's settings are left");
  say(fs.existsSync(installed), "so is their gasho-daemon");
  return problems;
}

if (import.meta.main) {
  const file = process.argv[2] && path.resolve(process.argv[2]);
  if (!file || !Object.entries(packageFiles(app, "0")).some(([, f]) => file.endsWith(path.extname(f)))) {
    console.error("usage: node scripts/check-install.ts <package>");
    process.exit(2);
  }
  const problems = await checkInstall(file);
  for (const p of problems) console.error(`✗ ${p}`);
  process.exit(problems.length > 0 ? 1 : 0);
}
