// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Signs the macOS gasho-gpui with Apple's Developer ID and has Apple notarize it (4rtofl/Gasho.Epic#1161), as
// Gasho.Hub's scripts/sign.ts does for gasho-hub. It is signed with the hardened runtime, Apple's timestamp and an
// identifier that stays (org.4rtofl.gasho-gpui), so that its designated requirement (`codesign -d -r-`) names the
// identifier and the team, not the certificate nor the program's hash: the same in every version, and with a renewed
// certificate. Gatekeeper takes it from a browser's download once Apple has notarized it (a lone program cannot have
// the ticket stapled to it: Gatekeeper asks Apple over the network).
//
// Its app (Gasho.app or Gasho Canary.app, app.ts) is signed and notarized with it, the same way, with its own identifier
// (native.ts gives it).
// The ticket is stapled to the app, so that Gatekeeper opens it without the network. The .dmg of Gasho Canary.app (dmg.ts)
// is made of that app, and is signed and notarized after it (signDmg).
//
// How it is signed (GASHO_SIGNING; native.ts signs darwin's build so):
//
//   (not set)   with every one of APPLE_SECRETS: Developer ID and notarized; a failure stops the build. Without one of
//               them, gasho-gpui is left as the linker signed it (ad hoc), with a warning that names what is missing
//               (never a value): the release goes out all the same. The app is signed ad hoc by codesign: the linker's
//               signature is of the program alone, and an app with it is broken
//   trial       with a certificate made for this run (signed by itself) and thrown away with the keychain, with the
//               hardened runtime and no timestamp, not notarized: CI's (pull requests have none of the secrets). It
//               goes the same way as Developer ID's (codesignArgs, signedProblems): only the certificate, the timestamp
//               and the notarization differ
//   ad-hoc      as without the secrets, with no warning
//
// Two entitlements are given (ENTITLEMENTS): com.apple.security.cs.allow-jit and allow-unsigned-executable-memory, for
// wasmtime to run the code it compiles of the plugins' app parts (plugin API 2, 4rtofl/Gasho.Epic#1177): wasmtime maps
// its code without MAP_JIT, which a Mac with System Integrity Protection on refuses without the second
// (4rtofl/Gasho.Epic#1319), as gasho-daemon has them (Gasho.Daemon#382). Otherwise
// gasho-gpui makes no code as it runs (Metal's shaders are built with it), loads no library but the system's, and reads
// no DYLD_* variable. Its window, its connection to gasho-hub and its notifications (notify-rust) ask for none under the
// hardened runtime (docs/release.md, 署名).
//
//   node scripts/sign.ts <dir>     signs <dir>/gasho-gpui so. One at a time: it changes the keychain search list while
//                                  it signs
import { execFileSync, spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

export const IDENTIFIER = "org.4rtofl.gasho-gpui";
/** The programs signed, and the identifier of each. */
export const SIGNED: Record<string, string> = { "gasho-gpui": IDENTIFIER };
/** The entitlements of the programs that need any: gasho-gpui runs the code wasmtime compiles (the plugins' app parts
 * of plugin API 2), which the hardened runtime refuses without com.apple.security.cs.allow-jit and
 * allow-unsigned-executable-memory. */
export const ENTITLEMENTS: Record<string, string> = {
  "gasho-gpui": path.join(import.meta.dirname, "gasho-gpui.entitlements"),
};
/** What codesign signs: a program or an app, its identifier, and its entitlements (a plist) when it needs any. */
export interface SignedCode {
  file: string;
  identifier: string;
  entitlements?: string;
}

/** What is signed of the build in dir: the programs of SIGNED, and the app made of them, if there is one. The app runs
 * gasho-gpui: it has the same entitlements. */
export function signedCode(dir: string, app?: SignedCode): SignedCode[] {
  return [...Object.entries(SIGNED).map(([name, identifier]) => ({ file: path.join(dir, name), identifier, entitlements: ENTITLEMENTS[name] })), ...(app ? [{ ...app, entitlements: ENTITLEMENTS["gasho-gpui"] }] : [])];
}

/** The Actions secrets of Developer ID and of Apple's notary service (docs/release.md「公開に要る設定」), as Gasho.Hub,
 * Gasho.Daemon and Gasho.Senju name them: the organization's, the same for all. */
export const APPLE_SECRETS = [
  "APPLE_DEVELOPER_ID_P12",
  "APPLE_DEVELOPER_ID_PASSWORD",
  "APPLE_TEAM_ID",
  "APPLE_NOTARY_KEY",
  "APPLE_NOTARY_KEY_ID",
  "APPLE_NOTARY_ISSUER_ID",
] as const;
/** The intermediate certificate of Developer ID, which codesign puts into the signature when the Mac lacks it. */
const DEVELOPER_ID_CA = "https://www.apple.com/certificateauthority/DeveloperIDG2CA.cer";
/** The days a certificate of a trial lasts. */
const TRIAL_DAYS = 2;

export interface SigningKey {
  /** The .p12: a certificate for code signing and its key. */
  p12: Buffer;
  password: string;
}

export interface AppleKeys extends SigningKey {
  team: string;
  /** The App Store Connect API key (the .p8's text), its ID and its issuer's. */
  notaryKey: string;
  notaryKeyId: string;
  notaryIssuer: string;
}

/** Developer ID's keys from the environment, or the names of those missing (blank counts as missing). */
export function appleSigning(env: NodeJS.ProcessEnv = process.env): { keys: AppleKeys } | { missing: string[] } {
  const missing = APPLE_SECRETS.filter((name) => !env[name]?.trim());
  if (missing.length > 0) return { missing };
  const v = (name: (typeof APPLE_SECRETS)[number]) => env[name]!.trim();
  return {
    keys: {
      p12: Buffer.from(v("APPLE_DEVELOPER_ID_P12"), "base64"),
      // The password as it is: blanks may be part of it.
      password: env.APPLE_DEVELOPER_ID_PASSWORD!,
      team: v("APPLE_TEAM_ID"),
      notaryKey: v("APPLE_NOTARY_KEY"),
      notaryKeyId: v("APPLE_NOTARY_KEY_ID"),
      notaryIssuer: v("APPLE_NOTARY_ISSUER_ID"),
    },
  };
}

export type Signing = { kind: "developer-id"; keys: AppleKeys } | { kind: "trial" } | { kind: "ad-hoc"; warning?: string };

/** How darwin's build is signed (GASHO_SIGNING, above). */
export function signingOf(env: NodeJS.ProcessEnv = process.env): Signing {
  const mode = env.GASHO_SIGNING ?? "";
  if (mode === "trial") return { kind: "trial" };
  if (mode === "ad-hoc") return { kind: "ad-hoc" };
  if (mode !== "") throw new Error(`GASHO_SIGNING is ${mode}: it is trial, ad-hoc or not set`);
  const apple = appleSigning(env);
  return "keys" in apple ? { kind: "developer-id", keys: apple.keys } : { kind: "ad-hoc", warning: unsignedWarning(apple.missing) };
}

/** The warning of a release left signed ad hoc (a workflow command: GitHub Actions shows it on the run). It names the
 * secrets missing, never a value. */
export function unsignedWarning(missing: string[]): string {
  return `::warning title=gasho-gpui is not signed with Developer ID::The Actions secrets ${missing.join(", ")} ${missing.length === 1 ? "is" : "are"} not set, so darwin-arm64's gasho-gpui is released signed ad hoc and not notarized: Gatekeeper stops it when a browser downloaded it (docs/release.md, 署名).`;
}

/** The designated requirement of a program signed with Developer ID by team, with the identifier. */
export function developerIdRequirement(identifier: string, team: string): string {
  return `designated => identifier "${identifier}" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] /* exists */ and certificate leaf[field.1.2.840.113635.100.6.1.13] /* exists */ and certificate leaf[subject.OU] = ${team}`;
}

/** What is wrong with a designated requirement for one of Developer ID (team's, the identifier's), or undefined. The
 * team is said with quotes or without them (codesign quotes one that starts with a digit). */
export function developerIdProblem(requirement: string | undefined, identifier: string, team: string): string | undefined {
  const want = [developerIdRequirement(identifier, team), developerIdRequirement(identifier, `"${team}"`)];
  if (requirement !== undefined && want.includes(requirement)) return undefined;
  return `its designated requirement is ${requirement ?? "(none)"}, not ${want[0]}`;
}

/** What is wrong with a designated requirement for one of a trial's certificate (any, or the one of hash), or undefined. */
export function trialProblem(requirement: string | undefined, identifier: string, hash?: string): string | undefined {
  const leaf = hash ? hash.toLowerCase() : "[0-9a-f]{40}";
  const re = new RegExp(`^designated => identifier "${identifier.replaceAll(".", "\\.")}" and certificate leaf = H"${leaf}"$`);
  if (requirement !== undefined && re.test(requirement)) return undefined;
  return `its designated requirement is ${requirement ?? "(none)"}, not identifier "${identifier}" and certificate leaf = H"${hash?.toLowerCase() ?? "<SHA-1>"}"`;
}

/** What is wrong with a signature as `codesign -dv --verbose=4` says it (its stderr): the hardened runtime for both; and
 * for Developer ID, its certificate, team and Apple's timestamp. */
export function signatureProblems(details: string, developerId: boolean, team?: string): string[] {
  const problems: string[] = [];
  const flags = /^CodeDirectory .*\bflags=(0x[0-9a-f]+)\(([^)]*)\)/m.exec(details);
  if (!flags || (Number.parseInt(flags[1], 16) & 0x10000) === 0) problems.push(`it has no hardened runtime (flags=${flags ? `${flags[1]}(${flags[2]})` : "?"}, not 0x10000(runtime))`);
  if (developerId) {
    if (!/^Authority=Developer ID Application: /m.test(details)) problems.push("it is not signed by a Developer ID Application certificate (no Authority=Developer ID Application: …)");
    if (!/^Timestamp=/m.test(details)) problems.push("it has no timestamp of Apple's (no Timestamp=…)");
    const said = /^TeamIdentifier=(.*)$/m.exec(details)?.[1];
    if (team !== undefined && said !== team) problems.push(`its team is ${said ?? "(none)"}, not ${team}`);
  }
  return problems;
}

/** The program's designated requirement, as `codesign -d -r-` says it ("designated => …"; "# designated => cdhash …"
 * for one signed ad hoc, which has only the one implied). */
export function designated(file: string): string | undefined {
  const out = execFileSync("codesign", ["-d", "-r-", file], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
  return out.split("\n").find((l) => /^(# )?designated => /.test(l));
}

/** What `codesign -dv --verbose=4` says of the program (on its stderr). */
export function details(file: string): string {
  const r = spawnSync("codesign", ["-dv", "--verbose=4", file], { encoding: "utf8" });
  if (r.status !== 0) throw new Error(`codesign -dv ${file}: ${r.stderr.trim()}`);
  return r.stderr;
}

/** What is wrong with the signature of a program (its requirement and its details), as signed in mode. */
export function signedProblems(file: string, identifier: string, mode: "trial" | "developer-id", opts: { team?: string; hash?: string } = {}): string[] {
  const requirement = designated(file);
  const problem = mode === "developer-id" ? developerIdProblem(requirement, identifier, opts.team ?? "") : trialProblem(requirement, identifier, opts.hash);
  return [...(problem ? [problem] : []), ...signatureProblems(details(file), mode === "developer-id", opts.team)];
}

/** codesign's arguments to sign file: the hardened runtime, the identifier, Apple's timestamp or none, and the
 * `entitlements` (a plist) when it needs any. */
export function codesignArgs(file: string, identifier: string, hash: string, keychain: string, timestamp: boolean, entitlements?: string): string[] {
  return [
    "--force",
    "--options",
    "runtime",
    timestamp ? "--timestamp" : "--timestamp=none",
    "--identifier",
    identifier,
    ...(entitlements ? ["--entitlements", entitlements] : []),
    "--keychain",
    keychain,
    "--sign",
    hash,
    file,
  ];
}

/** The App Store Connect API key notarytool signs in with: the .p8's file, its ID and its issuer's. */
export interface NotaryAuth {
  key: string;
  keyId: string;
  issuer: string;
}

/** How long notarytool waits for Apple's answer. */
const NOTARY_TIMEOUT = "30m";

/** xcrun's arguments for notarytool: submit the zip `what` and wait for the answer, or the log of the submission `what`. */
export function notarytoolArgs(command: "submit" | "log", what: string, auth: NotaryAuth): string[] {
  const keys = ["--key", auth.key, "--key-id", auth.keyId, "--issuer", auth.issuer];
  if (command === "log") return ["notarytool", "log", what, ...keys];
  return ["notarytool", "submit", what, ...keys, "--wait", "--timeout", NOTARY_TIMEOUT, "--output-format", "json"];
}

/** xcrun's arguments for stapler: staple the notarization's ticket to the app, or check the one stapled to it. */
export function staplerArgs(command: "staple" | "validate", app: string): string[] {
  return ["stapler", command, app];
}

/** The submission's ID and status, from what `notarytool submit --output-format json` printed. */
export function notaryResult(out: string): { id?: string; status: string } {
  const json = out.slice(out.indexOf("{"), out.lastIndexOf("}") + 1);
  try {
    const r = JSON.parse(json) as { id?: unknown; status?: unknown };
    return { id: typeof r.id === "string" ? r.id : undefined, status: typeof r.status === "string" ? r.status : "unknown" };
  } catch {
    return { status: "unknown" };
  }
}

function security(...args: string[]): string {
  return execFileSync("security", args, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
}

/** The user's keychain search list. */
function searchList(): string[] {
  return [...security("list-keychains", "-d", "user").matchAll(/"([^"]*)"/g)].map((m) => m[1]);
}

/** Makes a certificate for code signing, signed by itself, and its .p12 in dir (a trial's: it lasts TRIAL_DAYS). */
function trialKey(dir: string): SigningKey {
  const at = (f: string) => path.join(dir, f);
  fs.writeFileSync(
    at("certificate.cnf"),
    "[req]\ndistinguished_name = dn\nx509_extensions = ext\nprompt = no\n[dn]\nCN = Gasho GPUI (trial)\n[ext]\nbasicConstraints = critical, CA:false\nkeyUsage = critical, digitalSignature\nextendedKeyUsage = critical, codeSigning\n",
  );
  const password = crypto.randomBytes(24).toString("base64url");
  fs.writeFileSync(at("trial-password"), password, { mode: 0o600 });
  const openssl = (...args: string[]) => execFileSync("openssl", args, { stdio: ["ignore", "ignore", "pipe"] });
  openssl("req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", String(TRIAL_DAYS), "-config", at("certificate.cnf"), "-keyout", at("key.pem"), "-out", at("certificate.pem"));
  fs.chmodSync(at("key.pem"), 0o600);
  // The ciphers macOS's `security import` reads: it does not read what OpenSSL 3 and later make by default ("MAC
  // verification failed").
  openssl("pkcs12", "-export", "-inkey", at("key.pem"), "-in", at("certificate.pem"), "-name", "Gasho GPUI (trial)", "-out", at("trial.p12"), "-passout", `file:${at("trial-password")}`, "-certpbe", "PBE-SHA1-3DES", "-keypbe", "PBE-SHA1-3DES", "-macalg", "sha1");
  const key = { p12: fs.readFileSync(at("trial.p12")), password };
  for (const f of ["key.pem", "trial.p12", "trial-password"]) fs.rmSync(at(f));
  return key;
}

/** Signed with a certificate: Developer ID's ("developer-id": the AppleKeys), or one made here ("trial"). */
type Certified = Exclude<Signing, { kind: "ad-hoc" }>;

/**
 * Signs each of SIGNED in dir, and the app, as `how` says (with Apple's timestamp for Developer ID), and checks each
 * signature (signedProblems). Throws on any failure.
 */
export function sign(dir: string, how: Certified, app?: SignedCode): void {
  const code = signedCode(dir, app);
  const hash = withIdentity(how, (hash, keychain) => {
    for (const { file, identifier, entitlements } of code) {
      execFileSync("codesign", codesignArgs(file, identifier, hash, keychain, how.kind === "developer-id", entitlements), { stdio: "inherit" });
    }
    return hash;
  });
  for (const { file, identifier } of code) {
    execFileSync("codesign", ["--verify", "--strict", "--verbose=2", file], { stdio: "inherit" });
    const problems = signedProblems(file, identifier, how.kind, how.kind === "developer-id" ? { team: how.keys.team } : { hash });
    if (problems.length > 0) throw new Error(`${file} was signed, but ${problems.join("; ")}`);
    console.log(`signed ${path.relative(process.cwd(), file)} (${how.kind}): ${designated(file)}`);
  }
}

/** Gives `use` the SHA-1 of the certificate `how` signs with and the keychain it is in, which is removed afterwards. */
function withIdentity<T>(how: Certified, use: (hash: string, keychain: string) => T): T {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-signing-"));
  const keychain = path.join(tmp, "signing.keychain-db");
  const pass = crypto.randomBytes(16).toString("hex");
  try {
    const key = how.kind === "developer-id" ? how.keys : trialKey(tmp);
    fs.writeFileSync(path.join(tmp, "signing.p12"), key.p12, { mode: 0o600 });
    security("create-keychain", "-p", pass, keychain);
    security("set-keychain-settings", keychain);
    security("unlock-keychain", "-p", pass, keychain);
    security("import", path.join(tmp, "signing.p12"), "-k", keychain, "-P", key.password, "-T", "/usr/bin/codesign");
    fs.rmSync(path.join(tmp, "signing.p12"));
    if (how.kind === "developer-id") {
      // Without it, a Mac that lacks it puts no chain into the signature. A runner has it: go on without it.
      const ca = path.join(tmp, "DeveloperIDG2CA.cer");
      if (spawnSync("curl", ["-fsS", "-o", ca, DEVELOPER_ID_CA], { stdio: "inherit" }).status === 0) {
        spawnSync("security", ["import", ca, "-k", keychain], { stdio: "ignore" });
      } else {
        console.log(`sign.ts: could not fetch ${DEVELOPER_ID_CA}; going on with the Mac's own`);
      }
    }
    // codesign may use the key without asking.
    security("set-key-partition-list", "-S", "apple-tool:,apple:,codesign:", "-s", "-k", pass, keychain);
    const identities = [...security("find-identity", "-p", "codesigning", keychain).matchAll(/^\s*\d+\) ([0-9A-F]{40}) "([^"]*)"/gm)];
    const identity = how.kind === "developer-id" ? identities.find((m) => m[2].startsWith("Developer ID Application: ")) : identities[0];
    if (!identity) throw new Error(how.kind === "developer-id" ? "APPLE_DEVELOPER_ID_P12 has no Developer ID Application certificate with its key" : "the trial's .p12 has no certificate for code signing with its key");
    const hash = identity[1];
    // codesign finds a certificate macOS does not trust only in a keychain of the search list (--keychain alone: "no
    // identity found"); the list is put back whatever happens. Meanwhile a signal does not end this process before
    // that (Ctrl+C stops codesign, which fails).
    const saved = searchList();
    const wait = () => {};
    process.on("SIGINT", wait).on("SIGTERM", wait);
    try {
      security("list-keychains", "-d", "user", "-s", keychain, ...saved);
      return use(hash, keychain);
    } finally {
      security("list-keychains", "-d", "user", "-s", ...saved);
      process.off("SIGINT", wait).off("SIGTERM", wait);
    }
  } finally {
    try {
      security("delete-keychain", keychain);
    } catch {
      // Not made: nothing to remove.
    }
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

/** Has Apple notarize the programs of SIGNED in dir and the app (signed with Developer ID), in one submission: throws,
 * with Apple's log, unless it is Accepted. The ticket is stapled to the app; the programs are not changed (nothing can be
 * stapled to them). */
export function notarize(dir: string, keys: AppleKeys, app?: SignedCode): void {
  const code = signedCode(dir, app);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-notary-"));
  try {
    const programs = path.join(tmp, "programs");
    fs.mkdirSync(programs);
    for (const { file } of code) execFileSync("ditto", [file, path.join(programs, path.basename(file))], { stdio: "inherit" });
    const zip = path.join(tmp, "notarize.zip");
    execFileSync("ditto", ["-c", "-k", "--keepParent", programs, zip], { stdio: "inherit" });
    submit(zip, code.map(({ file }) => path.basename(file)).join(", "), keys);
    if (app) execFileSync("xcrun", staplerArgs("staple", app.file), { stdio: "inherit" });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

/** Submits `file` (a zip or a .dmg), which has `names` in it, to Apple's notary service, and waits for its answer. */
function submit(file: string, names: string, keys: AppleKeys): void {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-notary-"));
  try {
    const keyFile = path.join(tmp, "AuthKey.p8");
    const auth = { key: keyFile, keyId: keys.notaryKeyId, issuer: keys.notaryIssuer };
    fs.writeFileSync(keyFile, keys.notaryKey.endsWith("\n") ? keys.notaryKey : `${keys.notaryKey}\n`, { mode: 0o600 });
    console.log(`sign.ts: submitting ${names} to Apple's notary service (this takes some minutes)`);
    const r = spawnSync("xcrun", notarytoolArgs("submit", file, auth), { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
    const result = notaryResult(r.stdout ?? "");
    if (result.status !== "Accepted") {
      console.error(r.stdout);
      if (result.id) spawnSync("xcrun", notarytoolArgs("log", result.id, auth), { stdio: ["ignore", "inherit", "inherit"] });
      throw new Error(`Apple did not notarize ${names}: ${result.status}${result.id ? ` (${result.id})` : ""}`);
    }
    console.log(`notarized ${names}: ${result.id}`);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

/** codesign's arguments to sign a .dmg: as codesignArgs, without the hardened runtime, which is of programs. */
export function dmgArgs(file: string, identifier: string, hash: string, keychain: string, timestamp: boolean): string[] {
  return ["--force", timestamp ? "--timestamp" : "--timestamp=none", "--identifier", identifier, "--keychain", keychain, "--sign", hash, file];
}

/** What is wrong with the signature of a .dmg, as signed in mode (signedProblems' for what is no program). */
export function dmgProblems(file: string, identifier: string, mode: "trial" | "developer-id", team?: string): string[] {
  if (spawnSync("codesign", ["-d", file], { stdio: "ignore" }).status !== 0) return ["it is not signed at all"];
  const requirement = designated(file);
  const problem = mode === "developer-id" ? developerIdProblem(requirement, identifier, team ?? "") : trialProblem(requirement, identifier);
  return [...(problem ? [problem] : []), ...(mode === "developer-id" && !/^Timestamp=/m.test(details(file)) ? ["it has no timestamp of Apple's (no Timestamp=…)"] : [])];
}

/** Signs the .dmg `file` of an app that signRelease signed, in the same way, and with Developer ID has it notarized and its
 * own ticket stapled to it. Signed ad hoc, the app's .dmg is left as it is. */
export function signDmg(file: string, identifier: string, env: NodeJS.ProcessEnv = process.env): void {
  const how = signingOf(env);
  if (how.kind === "ad-hoc") return;
  withIdentity(how, (hash, keychain) => execFileSync("codesign", dmgArgs(file, identifier, hash, keychain, how.kind === "developer-id"), { stdio: "inherit" }));
  const problems = dmgProblems(file, identifier, how.kind, how.kind === "developer-id" ? how.keys.team : undefined);
  if (problems.length > 0) throw new Error(`${file} was signed, but ${problems.join("; ")}`);
  if (how.kind !== "developer-id") return;
  submit(file, path.basename(file), how.keys);
  execFileSync("xcrun", staplerArgs("staple", file), { stdio: "inherit" });
}

/** Signs darwin's build in dir, and the app made of it, as GASHO_SIGNING says (above), and says how it was signed. On
 * another machine than a Mac it is left as the linker signed it, unless Developer ID's keys are given (a release needs a
 * Mac). */
export function signRelease(dir: string, env: NodeJS.ProcessEnv = process.env, app?: SignedCode): Signing["kind"] {
  const how = signingOf(env);
  if (how.kind === "ad-hoc") {
    if (how.warning) console.log(how.warning);
    if (app) {
      execFileSync("codesign", ["--force", "--identifier", app.identifier, "--sign", "-", app.file], { stdio: "inherit" });
      execFileSync("codesign", ["--verify", "--strict", "--verbose=2", app.file], { stdio: "inherit" });
    }
    return "ad-hoc";
  }
  if (process.platform !== "darwin") {
    if (how.kind === "developer-id") throw new Error("gasho-gpui is signed with Developer ID on a Mac only (codesign, notarytool)");
    console.log("sign.ts: gasho-gpui is left signed ad hoc: codesign is macOS's");
    return "ad-hoc";
  }
  sign(dir, how, app);
  if (how.kind === "developer-id") notarize(dir, how.keys, app);
  else console.log("sign.ts: a trial: signed with a certificate made for this run, and not notarized");
  return how.kind;
}

if (import.meta.main) {
  const args = process.argv.slice(2);
  if (args.length !== 1) {
    console.error("usage: node scripts/sign.ts <dir>");
    process.exit(2);
  }
  signRelease(path.resolve(args[0]));
}
