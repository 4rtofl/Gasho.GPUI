// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Installs Gasho Canary's MSI (msi.ts) as a person does, uses it, updates it and takes it away again
// (4rtofl/Gasho.GPUI#1275, whose completion conditions the numbers are of). It changes the user's own folders and keys: it
// runs as a user made for it, who is no administrator (check-msi-as.ps1, .github/workflows/msi.yml).
//
// The folder <dir> has what msi.yml puts there:
//
//   old.msi, new.msi     of the app of tests/self_update/app.rs, which opens no window and updates itself, as 1.2.3 with
//                        an older gasho-daemon and as 1.2.4 with the latest
//   app.msi              of Gasho Canary itself
//   windows_daemon.exe   crates/core/tests/windows_daemon.rs, which uses gasho-daemon as the app does
//   gasho-daemon\        the latest gasho-daemon, unpacked
//   older.txt            the version of the older one
//
//   node scripts/check-msi.ts make <dir>   puts them there, of what cargo built for dev
//   node scripts/check-msi.ts <dir>
import { execFileSync, spawn, spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { GASHO_CANARY, MSI_PLATFORM, packageFiles } from "./app.ts";
import { DAEMON_FOLDER, fetchDaemon } from "./daemon.ts";
import { buildMsi, MSI_ARGS, MSI_DONE } from "./msi.ts";
import { ROOT } from "./native.ts";
import { gpuiVersion } from "./pack.ts";

/** The first gasho-daemon for Windows: the one that is updated. */
const OLDER_DAEMON = "1.189.0";

const env = (name: string) => {
  const value = process.env[name];
  if (!value) throw new Error(`${name} is not set`);
  return value;
};
const app = GASHO_CANARY;
const programs = () => path.join(env("LOCALAPPDATA"), "Programs");
const folder = () => path.join(programs(), app.name);
const program = () => path.join(folder(), "gasho-gpui.exe");
/** Where the app gets an update ready (Place::work). */
const work = () => path.join(programs(), `.${app.id}-update`);
const shortcut = () => path.join(env("APPDATA"), "Microsoft/Windows/Start Menu/Programs", `${app.name}.lnk`);
const daemonRoot = () => path.join(env("LOCALAPPDATA"), "gasho", "daemon");
const daemon = () => path.join(daemonRoot(), "current", "gasho-daemon.exe");
const settings = () => path.join(env("APPDATA"), "gasho", "gpui-canary.json");
const state = (name: string) => path.join(env("USERPROFILE"), ".config", "gasho", name);

const problems: string[] = [];
function say(ok: boolean, what: string): void {
  console.log(`${ok ? "✓" : "✗"} ${what}`);
  if (!ok) problems.push(what);
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
async function until(what: string, seconds: number, done: () => boolean): Promise<boolean> {
  const end = Date.now() + seconds * 1000;
  while (!done()) {
    if (Date.now() > end) {
      say(false, `${what}, within ${seconds} s`);
      return false;
    }
    await sleep(250);
  }
  say(true, what);
  return true;
}

// A cmdlet that finds nothing would end it with 1.
const powershell = (script: string) => execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", `${script}; exit 0`], { encoding: "utf8" }).trim();

const WINDOWS = "Software\\Microsoft\\Windows\\CurrentVersion";
/** What Windows shows among what is installed by the app's name: the versions of it. */
function installed(): string[] {
  const keys = [`HKCU:\\${WINDOWS}`, `HKLM:\\${WINDOWS}`, `HKLM:\\${WINDOWS.replace("Software", "Software\\WOW6432Node")}`].map((k) => `'${k}\\Uninstall\\*'`).join();
  const shown = `Where-Object { $_.DisplayName -eq '${app.name}' -and $_.SystemComponent -ne 1 }`;
  return powershell(`Get-ItemProperty ${keys} -ErrorAction SilentlyContinue | ${shown} | ForEach-Object DisplayVersion`).split(/\s+/).filter(Boolean);
}

/** What starts `name` as the person signs in, or "": gasho-daemon's own, or the MSI's, which has the app see to it. */
const startsWithSignIn = (name = "GashoDaemon") => powershell(`(Get-ItemProperty 'HKCU:\\${WINDOWS}\\Run' -ErrorAction SilentlyContinue).'${name}'`);
const running = (name: string) => powershell(`(Get-Process '${name}' -ErrorAction SilentlyContinue | Measure-Object).Count`) !== "0";
const kill = (name: string) => void spawnSync("taskkill.exe", ["/F", "/IM", `${name}.exe`]);
const versionOf = (file: string) => spawnSync(file, ["version"], { encoding: "utf8" }).stdout?.trim() || undefined;
const text = (file: string) => (fs.existsSync(file) ? fs.readFileSync(file, "utf8") : "");

let logs = 0;
/** Runs Windows Installer on `msi` with no window, and says how it ended. */
function msiexec(what: "/i" | "/x", msi: string, expected = true): void {
  const log = path.join(env("TEMP"), `msi-${logs++}.log`);
  const from = Date.now();
  const r = spawnSync("msiexec.exe", [what, `"${msi}"`, "/qn", "/norestart", "/l*v", `"${log}"`], { windowsVerbatimArguments: true });
  const ok = r.status === 0;
  say(ok === expected, `msiexec ${what} ${path.basename(msi)} ends with ${r.status}, in ${((Date.now() - from) / 1000).toFixed(1)} s`);
  if (ok !== expected) console.log(fs.readFileSync(log, "utf16le").split("\n").slice(-120).join("\n"));
  const said = text(path.join(env("TEMP"), `${app.package}-msi.log`));
  if (said) console.log(`the app said: ${said}`);
}

/** Starts what the Run key says of `name`, as the sign-in does. */
function signIn(name?: string, extra: NodeJS.ProcessEnv = {}): void {
  const line = startsWithSignIn(name);
  if (line) spawn(line, { shell: true, detached: true, stdio: "ignore", windowsHide: true, env: { ...process.env, ...extra } }).unref();
}

/** The first sign-in after the MSI has the app put its gasho-daemon in. */
async function firstSignIn(extra: NodeJS.ProcessEnv = {}): Promise<void> {
  say(startsWithSignIn(app.name) === `"${program()}" ${MSI_ARGS.put}`, `the sign-in has the app see to gasho-daemon: ${startsWithSignIn(app.name)}`);
  signIn(app.name, extra);
  await until("the app has seen to gasho-daemon", 60, () => fs.existsSync(path.join(folder(), MSI_DONE)));
  const said = text(path.join(env("TEMP"), `${app.package}-msi.log`));
  if (said) console.log(`the app said: ${said}`);
}

async function signInStarts(extra: NodeJS.ProcessEnv = {}): Promise<void> {
  kill("gasho-daemon-service");
  kill("gasho-daemon");
  await until("gasho-daemon has ended", 30, () => !running("gasho-daemon") && !running("gasho-daemon-service"));
  signIn(undefined, extra);
  await until("what the sign-in starts has gasho-daemon run", 60, () => running("gasho-daemon"));
}

function isGone(what: string): void {
  say(!fs.existsSync(program()), `${what}: the program is gone`);
  say(!fs.existsSync(shortcut()), `${what}: its entry in the Start menu is gone`);
  say(installed().length === 0, `${what}: Windows does not have it among what is installed`);
  say(startsWithSignIn(app.name) === "", `${what}: the sign-in does not start it`);
  say(!fs.existsSync(work()), `${what}: nothing of an update is left`);
}

function daemonIsGone(what: string): void {
  say(!fs.existsSync(daemon()) && !fs.existsSync(path.join(daemonRoot(), "versions")), `${what}: gasho-daemon is gone with it`);
  say(startsWithSignIn() === "", `${what}: nothing starts with the sign-in`);
  say(!running("gasho-daemon"), `${what}: gasho-daemon does not run`);
}

/** 1, 3, 4 and 6: an app that updates itself by the next MSI. */
async function updates(dir: string, older: string, latest: string): Promise<void> {
  console.log("\n=== installed, updated by itself, and taken away");
  msiexec("/i", path.join(dir, "old.msi"));
  say(fs.existsSync(program()), `the app is in ${folder()}`);
  say(fs.existsSync(shortcut()), "it is in the Start menu");
  say(installed().join() === "1.2.3", `Windows has it among what is installed: ${installed().join()}`);
  await firstSignIn();
  say(versionOf(daemon()) === older, `gasho-daemon ${older} is the person's (${versionOf(daemon())})`);
  say(startsWithSignIn().includes("gasho-daemon-service.exe"), `it starts with the sign-in: ${startsWithSignIn()}`);
  await until("gasho-daemon runs", 30, () => running("gasho-daemon"));
  await signInStarts();

  // The person's, which an update and the end of it leave.
  fs.mkdirSync(path.dirname(settings()), { recursive: true });
  fs.writeFileSync(settings(), '{"kept": true}\n');
  const enabled = spawnSync(daemon(), ["direct", "enable"], { encoding: "utf8" });
  say(enabled.status === 0, `gasho-daemon direct enable: ${`${enabled.stdout}${enabled.stderr}`.trim()}`);
  fs.writeFileSync(state("kept.txt"), "kept\n");
  await until("its direct way is open", 60, () => fs.existsSync(state("direct.sock")));

  const file = packageFiles(app, "1.2.4").msi;
  const bytes = fs.readFileSync(path.join(dir, "new.msi"));
  const manifest = { version: "1.2.4", platforms: { [MSI_PLATFORM]: { file, sha256: crypto.createHash("sha256").update(bytes).digest("hex"), size: bytes.length } } };
  const server = http.createServer((req, res) => {
    const body = { "/gpui/latest.json": Buffer.from(JSON.stringify(manifest)), [`/gpui/1.2.4/${file}`]: bytes }[req.url ?? ""];
    console.log(`asked for ${req.url}`);
    res.writeHead(body ? 200 : 404, { "content-length": body?.length ?? 0 }).end(body);
  });
  await new Promise<void>((r) => server.listen(0, "127.0.0.1", r));
  const feed = `http://127.0.0.1:${(server.address() as { port: number }).port}/gpui`;
  const opened = () => text(path.join(folder(), "opened.log")).split("\n").filter(Boolean);
  spawn(program(), [], { stdio: "inherit", env: { ...process.env, GASHO_FAKE_FEED: feed } });
  if (!(await until("the app has updated itself, and opens again", 180, () => opened().length >= 2))) {
    for (const f of fs.existsSync(work()) ? fs.readdirSync(work(), { recursive: true, encoding: "utf8" }) : []) if (f.endsWith("replace.log")) console.log(text(path.join(work(), f)));
  }
  server.close();
  say(opened().map((l) => l.split(" ")[0]).join() === "1.2.3,1.2.4", `it was 1.2.3, and is 1.2.4: ${opened().join(" / ")}`);
  say(installed().join() === "1.2.4", `Windows has the new one alone: ${installed().join()}`);
  fs.writeFileSync(path.join(folder(), "close"), "");
  await until(`gasho-daemon ${latest} has taken over, and is confirmed`, 300, () => versionOf(daemon()) === latest && !fs.existsSync(path.join(daemonRoot(), "trial.json")));
  say(running("gasho-daemon"), "it runs");
  say(startsWithSignIn().includes(`${latest}`) || startsWithSignIn().includes("current"), `the sign-in starts the new one: ${startsWithSignIn()}`);
  say(text(settings()) === '{"kept": true}\n' && text(state("kept.txt")) === "kept\n" && text(state("direct.json")).includes("true"), "the settings and the records are as they were");

  msiexec("/i", path.join(dir, "old.msi"), false);
  say(installed().join() === "1.2.4", "an older one does not take its place");

  await until("the app has ended", 70, () => !running("gasho-gpui"));
  msiexec("/x", path.join(dir, "new.msi"));
  isGone("taken away");
  daemonIsGone("taken away");
  say(fs.existsSync(path.join(folder(), "opened.log")), "a file that is not its own is left in its folder");
  say(text(settings()) === '{"kept": true}\n' && text(state("kept.txt")) === "kept\n", "the settings and the records are left");
  fs.rmSync(folder(), { recursive: true });
}

/** 5 and 6: a gasho-daemon the person had. */
async function leavesTheirs(dir: string, latest: string): Promise<void> {
  console.log("\n=== beside a gasho-daemon of the person's own, newer than the one that comes with it");
  const own = (...args: string[]) => {
    const r = spawnSync(path.join(dir, "gasho-daemon", "gasho-daemon.exe"), args, { encoding: "utf8" });
    say(r.status === 0, `gasho-daemon ${args.join(" ")}${r.status === 0 ? "" : `: ${r.stdout}${r.stderr}`}`);
  };
  own("install");
  const r = spawnSync(daemon(), ["service", "install"], { encoding: "utf8" });
  say(r.status === 0, `gasho-daemon service install${r.status === 0 ? "" : `: ${r.stdout}${r.stderr}`}`);
  msiexec("/i", path.join(dir, "old.msi"));
  await firstSignIn();
  say(versionOf(daemon()) === latest, `gasho-daemon ${latest} is not taken back (${versionOf(daemon())})`);
  msiexec("/x", path.join(dir, "old.msi"));
  isGone("taken away again");
  say(!fs.existsSync(folder()), "its folder, with nothing else in it, is gone");
  say(versionOf(daemon()) === latest && startsWithSignIn() !== "" && running("gasho-daemon"), "the person's gasho-daemon is left, runs, and starts with the sign-in");
  const gone = spawnSync(daemon(), ["uninstall"], { encoding: "utf8" });
  say(gone.status === 0, `gasho-daemon uninstall${gone.status === 0 ? "" : `: ${gone.stdout}${gone.stderr}`}`);
}

/** 1, 2, 3 and 6: Gasho Canary itself. */
async function isUsed(dir: string): Promise<void> {
  console.log("\n=== Gasho Canary itself, used");
  for (const f of ["direct.json", "direct.sock"]) fs.rmSync(state(f), { force: true });
  fs.rmSync(settings(), { force: true });
  const msi = path.join(dir, "app.msi");
  msiexec("/i", msi);
  const said = spawnSync(program(), ["--self-update-identify"], { encoding: "utf8" }).stdout;
  say(said.includes(`"${app.id}"`), `it is Gasho Canary: ${said.trim()}`);
  // The agent is gasho-daemon's own mock: no agent, and no account, has a part in it.
  await firstSignIn({ GASHO_MOCK_AGENTS: "1" });
  await signInStarts({ GASHO_MOCK_AGENTS: "1" });

  const opened = path.join(env("TEMP"), "opened.json");
  const window = spawn(program(), ["--self-update-started", opened], { stdio: "inherit" });
  await until("its window opens", 90, () => fs.existsSync(opened));
  await sleep(3000);
  say(window.exitCode === null, "and it goes on");
  window.kill();
  await until("it is closed", 20, () => !running("gasho-gpui"));

  const test = ["--ignored", "--exact", "the_gasho_daemon_an_msi_put_there_is_used", "--nocapture"];
  const used = spawnSync(path.join(dir, "windows_daemon.exe"), test, { stdio: "inherit", env: { ...process.env, GASHO_MOCK_AGENTS: "1", GASHO_TEST_APP: program() } });
  say(used.status === 0, "the quick setup goes on to a session that replies");

  // The session's terminal still runs: nothing is taken from under it.
  say(running("gasho-terminal-host"), "the session's terminal runs");
  msiexec("/x", msi, false);
  say(fs.existsSync(program()) && installed().length === 1 && running("gasho-daemon") && startsWithSignIn() !== "", "while it does, all of it stays");
  kill("gasho-terminal-host");
  await until("the terminal has ended", 20, () => !running("gasho-terminal-host"));
  msiexec("/x", msi);
  isGone("taken away");
  daemonIsGone("taken away");
  say(!fs.existsSync(folder()), "its folder is gone");
}

/** tests/self_update/app.rs as `version`, behaving as `behavior` says: what the mark in it is for. */
function fakeProgram(version: string, behavior: string): Buffer {
  const program = fs.readFileSync(path.join(ROOT, "target/debug/examples/self_update_app.exe"));
  const at = program.indexOf("GASHO-FAKE-APP|");
  if (at < 0 || program.indexOf("GASHO-FAKE-APP|", at + 1) >= 0) throw new Error("the program does not have its mark once");
  program.write(`GASHO-FAKE-APP|${app.id}|${version}|${behavior}|`.padEnd(96), at, "latin1");
  return program;
}

/** Puts in `dir` what the checks are of. */
async function make(dir: string): Promise<void> {
  fs.mkdirSync(dir, { recursive: true });
  const at = (...p: string[]) => path.join(dir, ...p);
  await fetchDaemon("windows-x64", at(DAEMON_FOLDER));
  await fetchDaemon("windows-x64", at("older"), undefined, OLDER_DAEMON);
  fs.writeFileSync(at("older.txt"), `${OLDER_DAEMON}\n`);
  for (const [name, version, behavior, daemon] of [["old", "1.2.3", "updates", "older"], ["new", "1.2.4", "good", DAEMON_FOLDER]]) {
    fs.writeFileSync(at(`${name}.exe`), fakeProgram(version, behavior));
    buildMsi(app, { program: at(`${name}.exe`), daemon: at(daemon), version, out: at(`${name}.msi`), quick: true });
  }
  buildMsi(app, { program: path.join(ROOT, "target/debug/gasho-gpui.exe"), daemon: at(DAEMON_FOLDER), version: gpuiVersion(), out: at("app.msi"), quick: true });
  // cargo says where the test's program is: the folder is not the same in all its versions.
  const cargo = ["test", "-p", "gasho-gpui-core", "--locked", "--features", "canary", "--test", "windows_daemon", "--no-run", "--message-format=json"];
  const told = execFileSync("cargo", cargo, { cwd: ROOT, encoding: "utf8", maxBuffer: 1 << 28, stdio: ["ignore", "pipe", "inherit"] });
  const tests = told.split("\n").filter((l) => l.startsWith("{")).map((l) => JSON.parse(l)).filter((m) => m.executable && m.target?.name === "windows_daemon");
  if (tests.length !== 1) throw new Error(`cargo built windows_daemon.rs ${tests.length} times`);
  fs.copyFileSync(tests[0].executable, at("windows_daemon.exe"));
}

if (import.meta.main) {
  const making = process.argv[2] === "make";
  const named = process.argv[making ? 3 : 2];
  if (!named) {
    console.error("usage: node scripts/check-msi.ts [make] <dir>");
    process.exit(2);
  }
  const dir = path.resolve(named);
  if (making) {
    await make(dir);
    process.exit(0);
  }
  console.log(`the app is asked with ${Object.values(MSI_ARGS).join(" and ")}`);
  const latest = versionOf(path.join(dir, "gasho-daemon", "gasho-daemon.exe"));
  const older = text(path.join(dir, "older.txt")).trim();
  if (!latest || !older || latest === older) throw new Error(`two versions of gasho-daemon are needed: ${older} and ${latest}`);
  // Each is done whatever the one before came to: a run tells all it can.
  for (const check of [() => updates(dir, older, latest), () => leavesTheirs(dir, latest), () => isUsed(dir)]) {
    await check().catch((e) => say(false, `stopped: ${e instanceof Error ? e.stack : e}`));
  }
  if (problems.length > 0) console.error(`\n${problems.length} wrong:\n${problems.map((p) => `✗ ${p}`).join("\n")}`);
  process.exit(problems.length > 0 ? 1 : 0);
}
