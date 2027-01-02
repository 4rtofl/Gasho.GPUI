// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Runs README.md's commands for apt, dnf, pacman and Homebrew against repositories made as the published ones are, and
// then what updates the app (4rtofl/Gasho.GPUI#1271's completion conditions 1 to 6). The repositories are signed with a key
// made for the run, and answered by the Worker of infra/install, with this machine in GitHub's place.
//
//   node scripts/check-repository.ts make <dir>         makes two versions of the packages, and the repositories of each.
//                                                       The app in them is a stand-in that says its version: packages.yml
//                                                       checks the app's own
//   node scripts/check-repository.ts use <dir> <kind>   in a container made for it alone, as root (Homebrew: as its user):
//                                                       installs the first version, updates to the second, and has files
//                                                       that were changed refused. <kind> is apt, dnf, pacman or brew
//   node scripts/check-repository.ts mac <.dmg>         on a Mac of CI: installs the app of the .dmg by Homebrew
import { execFile, execFileSync, spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { handle } from "../infra/install/src/install.ts";
import { GASHO_CANARY, homebrewId, packageFiles } from "./app.ts";
import { BASE, cask } from "./cask.ts";
import { DAEMON_PROGRAMS } from "./daemon.ts";
import { ROOT } from "./native.ts";
import { desktopEntry, layOut, NFPM_KINDS, nfpmConfig, type NfpmKind, nfpmProgram, places } from "./packages.ts";
import { KEY_FINGERPRINT, releaseTag, type Repository, REPOSITORY_FILE, signAll, signedTag, withKey } from "./repository.ts";

const app = GASHO_CANARY;
const [OLD, NEW] = ["1.0.9", "1.0.10"];
/** As a passphrase may be: the one of the key made here. */
const PASSPHRASE = "a pass phrase, 'of' \"the\" $run";

/** The commands README.md has under the heading that starts with `heading`. */
export function commands(readme: string, heading: string): string {
  const at = readme.indexOf(`\n#### ${heading}`);
  const code = /\n```sh\n([\s\S]*?)\n```\n/.exec(readme.slice(at));
  if (at < 0 || !code) throw new Error(`README.md has no commands for ${heading}`);
  return code[1];
}

/** Makes a key like the one of the repositories: gives the secret key and its fingerprint. */
export function throwawayKey(passphrase: string): { key: string; fingerprint: string } {
  const home = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-made-"));
  const gpg = (...args: string[]) => execFileSync("gpg", ["--homedir", home, "--batch", "--quiet", "--pinentry-mode", "loopback", "--passphrase", passphrase, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
  try {
    gpg("--quick-gen-key", "A key of a check", "rsa4096", "sign", "never");
    const fingerprint = /^fpr:+([0-9A-F]+):/m.exec(gpg("--list-keys", "--with-colons"))![1];
    return { key: gpg("--armor", "--export-secret-keys", fingerprint), fingerprint };
  } finally {
    spawnSync("gpgconf", ["--homedir", home, "--kill", "all"]);
    fs.rmSync(home, { recursive: true, force: true });
  }
}

/** Puts a stand-in for each package of `version` into `dir`, made by nFPM as the real ones are. */
async function standIns(dir: string, version: string): Promise<void> {
  const files = packageFiles(app, version);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-stand-in-"));
  const at = (...p: string[]) => path.join(tmp, ...p);
  try {
    fs.mkdirSync(dir, { recursive: true });
    const program = at("program");
    fs.writeFileSync(program, `#!/bin/sh\necho ${version}\n`, { mode: 0o755 });
    fs.mkdirSync(at("daemon"));
    for (const p of DAEMON_PROGRAMS) fs.writeFileSync(at("daemon", p), "#!/bin/sh\n", { mode: 0o755 });
    fs.writeFileSync(at("entry"), desktopEntry(app, places(app).command));
    const icon = path.join(ROOT, app.icons, "icon-256.png");
    const nfpm = await nfpmProgram(at("nfpm"));
    for (const [kind, by] of Object.entries(NFPM_KINDS) as [NfpmKind, string][]) {
      layOut(at(kind), { program, daemon: at("daemon"), by });
      fs.writeFileSync(at(`${kind}.json`), JSON.stringify(nfpmConfig(app, kind, version, { folder: at(kind), entry: at("entry"), icon })));
      execFileSync(nfpm, ["package", "--config", at(`${kind}.json`), "--packager", kind, "--target", path.join(dir, files[kind])], { stdio: ["ignore", "ignore", "inherit"] });
    }
    const brew = at("brew", app.package);
    layOut(brew, { program, daemon: at("daemon"), by: "brew" });
    fs.copyFileSync(icon, path.join(brew, `${app.id}.png`));
    fs.writeFileSync(path.join(brew, `${app.id}.desktop`), desktopEntry(app, app.package, ROOT, homebrewId(app)));
    execFileSync("tar", ["-czf", path.join(dir, files.brew), "-C", at("brew"), app.package]);
    fs.writeFileSync(path.join(dir, files.dmg), "no .dmg\n");
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

/** Makes in `dir` what GitHub has after each version: releases/<tag>/<file>, and <version>.json for the branch. */
async function make(dir: string): Promise<void> {
  const { key, fingerprint } = throwawayKey(PASSPHRASE);
  for (const version of [OLD, NEW]) {
    const release = path.join(dir, "releases", releaseTag(version));
    await standIns(release, version);
    const out = path.join(dir, "out");
    signAll(release, out, { [app.package]: version }, key, PASSPHRASE, fingerprint);
    fs.renameSync(path.join(out, "signed", version), path.join(dir, "releases", signedTag(version)));
    fs.renameSync(path.join(out, REPOSITORY_FILE), path.join(dir, `${version}.json`));
  }
  fs.rmSync(path.join(dir, "out"), { recursive: true });
  fs.writeFileSync(path.join(dir, "fingerprint"), fingerprint);
  // Another key's signature is a right one, but not of the key people trust.
  const other = throwawayKey(PASSPHRASE);
  withKey(other.key, PASSPHRASE, other.fingerprint, (signer) => {
    const { archlinux } = packageFiles(app, NEW);
    fs.writeFileSync(path.join(dir, "other.sig"), signer.sign(fs.readFileSync(path.join(dir, "releases", releaseTag(NEW), archlinux)), "--detach-sign"));
  });
}

/** What is changed on the way, in a check: the bytes answered for a path that ends so. */
type Change = (pathname: string, bytes: Buffer) => Buffer;

/** Answers as https://gasho.4rtofl.org does by the Worker, with the releases of `dir` as GitHub's. */
async function serve(dir: string) {
  const state = { version: OLD as string | undefined, change: ((_, b) => b) as Change };
  const listen = (on: http.RequestListener) =>
    new Promise<[http.Server, string]>((done) => {
      const server = http.createServer(on).listen(0, "127.0.0.1", () => done([server, `http://127.0.0.1:${(server.address() as { port: number }).port}`]));
    });
  // As GitHub's storage: the path has not the file's name, and there is a query.
  const [github, releases] = await listen((req, res) => {
    const url = new URL(req.url!, "http://x");
    const file = url.pathname.startsWith("/asset/") ? Buffer.from(url.pathname.slice(7), "hex").toString() : undefined;
    if (!file) return void res.writeHead(302, { Location: `/asset/${Buffer.from(url.pathname.replace("/download/", "/")).toString("hex")}?sp=r&sig=a%2Bb` }).end();
    const from = path.join(dir, "releases", file);
    if (!fs.existsSync(from)) return void res.writeHead(404).end();
    const bytes = state.change(file, fs.readFileSync(from));
    res.writeHead(200, { "Content-Length": bytes.length, "Content-Disposition": `attachment; filename=${path.basename(file)}` }).end(req.method === "HEAD" ? undefined : bytes);
  });
  const branch = (async () => (state.version ? new Response(fs.readFileSync(path.join(dir, `${state.version}.json`))) : new Response("", { status: 404 }))) as typeof fetch;
  const [worker, base] = await listen(async (req, res) => {
    const answer = await handle(new Request(`https://gasho.4rtofl.org${req.url}`, { method: req.method }), { RELEASES: releases, STABLE: "", PACKAGES: "https://branch" }, { fetcher: branch }, () => undefined);
    const { pathname } = new URL(req.url!, "http://x");
    const said = Buffer.from(await answer.arrayBuffer());
    // dnf reads from it where the repository is: here.
    const bytes = state.change(pathname, pathname.endsWith("/gasho.repo") ? Buffer.from(said.toString().replaceAll(BASE, `http://${req.headers.host}/gpui`)) : said);
    res.writeHead(answer.status, { ...Object.fromEntries(answer.headers), ...(answer.status === 200 ? { "Content-Length": String(bytes.length) } : {}) }).end(bytes);
  });
  return { state, url: `${base}/gpui`, close: () => [github, worker].forEach((s) => (s.closeAllConnections(), s.close())) };
}

interface Kind {
  heading: string;
  /** What is done before the commands, so that nothing is asked whose default is no. */
  ready: string;
  update: string;
  /** Takes the app away, and what was downloaded, for it to be got again. */
  again: string;
  remove: string;
  /** What is changed, and has to be refused, by a name for it. */
  changes: Record<string, Change>;
}

const flip: (ending: RegExp) => Change = (ending) => (pathname, bytes) => {
  if (!ending.test(pathname)) return bytes;
  const out = Buffer.from(bytes);
  // Near the end: of a package, that is in its files. Same size.
  out[out.length - 40] ^= 1;
  return out;
};

function kinds(dir: string): Record<string, Kind> {
  return {
    apt: {
      heading: "Ubuntu・Debian（apt）",
      ready: `echo 'APT::Get::Assume-Yes "true"; APT::Install-Recommends "false";' > /etc/apt/apt.conf.d/99check`,
      update: "sudo apt update && sudo apt upgrade",
      again: `apt-get remove -y -qq ${app.package} >/dev/null; rm -rf /var/lib/apt/lists/*gpui* /var/cache/apt/archives/*.deb; apt-get update && apt-get install -y ${app.package}`,
      remove: `sudo apt remove ${app.package}`,
      changes: { "a changed package": flip(/\.deb$/), "a changed index": flip(/\/InRelease$|\/Release$/), "a changed list of packages": flip(/\/Packages(\.gz)?$/) },
    },
    dnf: {
      heading: "Fedora（dnf）",
      ready: "echo assumeyes=1 >> /etc/dnf/dnf.conf; echo install_weak_deps=0 >> /etc/dnf/dnf.conf",
      update: "sudo dnf upgrade --refresh gasho-canary",
      again: `dnf remove -q -y ${app.package} >/dev/null; rm -rf /var/cache/libdnf5/gasho-* /var/lib/dnf/gasho*; dnf install -y ${app.package}`,
      remove: `sudo dnf remove ${app.package}`,
      changes: { "a changed package": flip(/\.rpm$/), "a changed index": flip(/\/repomd\.xml$/), "a changed list of packages": flip(/-primary\.xml\.gz$/) },
    },
    pacman: {
      heading: "Arch Linux（pacman）",
      ready: "pacman-key --init 2>/dev/null; pacman-key --populate 2>/dev/null",
      update: "sudo pacman -Syu",
      again: `pacman -R --noconfirm ${app.package} >/dev/null; rm -f /var/cache/pacman/pkg/gasho* /var/lib/pacman/sync/gasho*; pacman -Sy --noconfirm ${app.package}`,
      remove: `sudo pacman -R ${app.package}`,
      changes: {
        "a changed package": flip(/\.zst$/),
        "a changed index": flip(/\/gasho\.db$/),
        "a package signed by another key": (pathname, bytes) => (pathname.endsWith(".zst.sig") ? fs.readFileSync(path.join(dir, "other.sig")) : bytes),
      },
    },
    brew: {
      heading: "Homebrew（Mac・Linux）",
      ready: "export HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ANALYTICS=1",
      update: `brew upgrade --cask ${app.package}`,
      again: `brew uninstall --cask ${app.package} >/dev/null; rm -rf "$(brew --cache)/Cask" "$(brew --cache)/downloads"; brew install --cask 4rtofl/tap/${app.package}`,
      remove: `brew uninstall --cask ${app.package}`,
      changes: { "a changed archive": flip(/\.tar\.gz$/) },
    },
  };
}

/** Gives Homebrew the tap as a folder, with the cask that repositories.yml would push. */
function putInTap(text: string): void {
  const casks = path.join(execFileSync("brew", ["--repository"], { encoding: "utf8" }).trim(), "Library/Taps/4rtofl/homebrew-tap/Casks");
  fs.mkdirSync(casks, { recursive: true });
  fs.writeFileSync(path.join(casks, `${app.package}.rb`), text);
}

/** On macOS: what is wrong when a person gets the app of the .dmg by README.md's command of Homebrew. */
async function useOnMac(dmg: string): Promise<string[]> {
  const installed = path.join("/Applications", app.bundle);
  if (fs.existsSync(installed)) throw new Error(`${installed} is there already`);
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-cask-"));
  const release = path.join(dir, "releases", releaseTag(OLD));
  fs.mkdirSync(release, { recursive: true });
  fs.copyFileSync(dmg, path.join(release, packageFiles(app, OLD).dmg));
  const { url, close } = await serve(dir);
  const sha256 = crypto.createHash("sha256").update(fs.readFileSync(dmg)).digest("hex");
  const run = (script: string) => new Promise<{ ok: boolean; output: string }>((done) => execFileAll(["bash", "-c", `export HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ANALYTICS=1; ${script} 2>&1`], done));
  const problems: string[] = [];
  const say = (ok: boolean, what: string, output = "") => {
    console.log(ok ? `✓ ${what}` : `✗ ${what}:\n${output.slice(-3000)}`);
    if (!ok) problems.push(what);
  };
  try {
    putInTap(cask(app, OLD, { dmg: sha256, brew: "0".repeat(64) }).replaceAll(BASE, url));
    const readme = fs.readFileSync(path.join(ROOT, "README.md"), "utf8");
    const put = await run(commands(readme, "Homebrew"));
    const whole = spawnSync("codesign", ["--verify", "--strict", installed], { encoding: "utf8" });
    say(put.ok && whole.status === 0, `README's command installs ${installed}`, put.output + whole.stderr);
    const kept = path.join(dir, app.bundle);
    if (put.ok) execFileSync("ditto", [installed, kept]);
    const gone = await run(`brew uninstall --cask ${app.package}`);
    say(gone.ok && !fs.existsSync(installed), "`brew uninstall` takes it away", gone.output);

    // A person who has the app from the .dmg already: Homebrew leaves it be, and takes it on by README.md's command.
    execFileSync("ditto", [kept, installed]);
    const there = await run(commands(readme, "Homebrew"));
    say(!there.ok && /already an App/.test(there.output) && fs.existsSync(installed), "an app that is there already is not replaced", there.output);
    const adopt = /`(brew install --cask --adopt [^`]+)`/.exec(readme)?.[1];
    const taken = adopt ? await run(adopt) : { ok: false, output: "README.md has no command for it" };
    say(taken.ok && fs.existsSync(installed), "README's command takes on the app that is there", taken.output);
    const again = await run(`brew uninstall --cask ${app.package}`);
    say(again.ok && !fs.existsSync(installed), "`brew uninstall` takes that away, too", again.output);
  } finally {
    close();
    fs.rmSync(dir, { recursive: true, force: true });
  }
  return problems;
}

/** The desktop entry and the icon that the app of an archive or an AppImage writes (crates/core/src/app_icon.rs), which a
 * person who has used it has already: gives what has become of them. */
function usedBefore(): () => string {
  const share = path.join(os.homedir(), ".local/share");
  const program = path.join(os.homedir(), "Apps/gasho-gpui");
  const files = {
    [program]: "#!/bin/sh\n",
    [path.join(share, `applications/${app.id}.desktop`)]: `[Desktop Entry]\nType=Application\nName=${app.name}\nExec=${program}\nTryExec=${program}\nIcon=${app.id}\nStartupWMClass=${app.id}\n`,
    [path.join(share, `icons/hicolor/256x256/apps/${app.id}.png`)]: "the icon the app wrote",
  };
  for (const [file, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, text, { mode: 0o755 });
  }
  return () => Object.entries(files).filter(([file, text]) => !fs.existsSync(file) || fs.readFileSync(file, "utf8") !== text).map(([file]) => `${file} is not as it was`).join("\n");
}

/** The entries of the person's menu that start the command of Homebrew, each with whether its icon is there. */
function brewEntries(): string[] {
  const share = path.join(os.homedir(), ".local/share");
  const folder = path.join(share, "applications");
  return fs.readdirSync(folder).flatMap((name) => {
    const text = fs.readFileSync(path.join(folder, name), "utf8");
    if (!new RegExp(`^Exec=(.*/)?${app.package}$`, "m").test(text)) return [];
    const icon = /^Icon=(.*)$/m.exec(text)?.[1];
    return [`${name} ${fs.existsSync(path.join(share, `icons/hicolor/256x256/apps/${icon}.png`)) ? "with" : "without"} its icon`];
  });
}

/** What is wrong when a person gets the app by `name`, from the repositories in `dir`. */
async function use(dir: string, name: string): Promise<string[]> {
  const kind = kinds(dir)[name];
  if (!kind) throw new Error(`no ${name}`);
  const problems: string[] = [];
  const say = (ok: boolean, what: string, output = "") => {
    console.log(ok ? `✓ ${what}` : `✗ ${what}${output && `:\n${output.slice(-3000)}`}`);
    if (!ok) problems.push(what);
  };
  const { state, url, close } = await serve(dir);
  const here = (text: string) => text.replaceAll(BASE, url).replaceAll(KEY_FINGERPRINT, fs.readFileSync(path.join(dir, "fingerprint"), "utf8"));
  /** In bash, as the README's reader: every question gets what it has by default, and there is no sudo in a container. */
  const run = (script: string) =>
    new Promise<{ ok: boolean; output: string }>((done) => {
      const file = path.join(os.tmpdir(), "check-repository.sh");
      fs.writeFileSync(file, `set -eo pipefail\nsudo() { "$@"; }\n${kind.ready.startsWith("export") ? kind.ready : ""}\n${here(script)}\n`);
      execFileAll(["bash", "-c", `yes '' 2>/dev/null | bash ${file} 2>&1`], done);
    });
  const program = () => spawnSync("bash", ["-c", app.package], { encoding: "utf8" }).stdout?.trim();
  const tap = () => name === "brew" && putInTap(here((JSON.parse(fs.readFileSync(path.join(dir, `${state.version}.json`), "utf8")) as Repository).casks[app.package]));
  try {
    if (!kind.ready.startsWith("export")) execFileSync("bash", ["-c", kind.ready]);
    tap();
    const changed = name === "brew" ? usedBefore() : () => "";
    /** Homebrew has one entry of its own in the menu, or none, and the one of the app used before is left as it was. */
    const menu = (entries: number, after: string) => {
      if (name !== "brew") return;
      const own = brewEntries();
      say(own.length === entries && own.every((e) => e.endsWith("with its icon")), `${entries} of Homebrew's in the menu after ${after}`, own.join("\n"));
      say(changed() === "", `the entry of the app used before is as it was after ${after}`, changed());
    };
    const first = await run(commands(fs.readFileSync(path.join(ROOT, "README.md"), "utf8"), kind.heading));
    say(first.ok && program() === OLD, `README's commands install ${OLD}`, first.output);
    menu(1, "installing");
    // The next version's release is there, but the commit on the branch is not yet: as after a run that failed.
    const early = await run(kind.update);
    say(program() === OLD, "nothing changes before the repository is published", early.output);
    state.version = NEW;
    tap();
    const next = await run(kind.update);
    say(next.ok && program() === NEW, `\`${kind.update}\` gets ${NEW}`, next.output);
    menu(1, "upgrading");
    for (const [what, change] of Object.entries(kind.changes)) {
      state.change = change;
      const refused = await run(kind.again);
      say(program() !== NEW, `${what} is refused`, refused.output);
      console.log(refused.output.split("\n").filter((l) => /invalid|error|BADSIG|mismatch|corrupt|fail|unexpected|NOT OK|not signed|unknown trust/i.test(l)).slice(0, 4).map((l) => `    ${l}`).join("\n"));
      state.change = (_, b) => b;
      const good = await run(kind.again.replace(/^[^;]*;/, ""));
      say(good.ok && program() === NEW, `${what} no more, it is installed`, good.output);
    }
    const gone = await run(kind.remove);
    say(gone.ok && program() === "", `\`${kind.remove}\` takes it away`, gone.output);
    menu(0, "uninstalling");
  } finally {
    close();
  }
  return problems;
}

/** Runs `command` while this process goes on answering. */
function execFileAll([command, ...args]: string[], done: (r: { ok: boolean; output: string }) => void): void {
  execFile(command, args, { encoding: "utf8", maxBuffer: 64 << 20, timeout: 300_000 }, (error, stdout, stderr) => done({ ok: !error, output: stdout + stderr }));
}

if (import.meta.main) {
  const [what, dir, name] = process.argv.slice(2);
  if (what === "make" && dir) await make(path.resolve(dir));
  else if ((what === "use" && dir && name) || (what === "mac" && dir)) {
    const problems = what === "mac" ? await useOnMac(dir) : await use(path.resolve(dir), name);
    process.exit(problems.length > 0 ? 1 : 0);
  } else throw new Error("node scripts/check-repository.ts make <dir> | use <dir> apt|dnf|pacman|brew | mac <.dmg>");
}
