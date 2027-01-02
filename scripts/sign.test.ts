// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// How macOS's gasho-gpui is signed and notarized (sign.ts): node --test scripts/*.test.ts. Signing itself runs on macOS
// only (with a certificate made for the test): Developer ID's and Apple's notary service need the release's secrets.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { APP_ZIP, appProblems, GASHO, GASHO_CANARY, makeApp, zipApp } from "./app.ts";
import { appSignatureProblems, dmgSignatureProblems } from "./check-release.ts";
import { createArgs, dmgIdentifier, makeDmg, withDmg } from "./dmg.ts";
import { fakeDaemon } from "./fake-app.ts";
import { DAEMON_PROGRAMS } from "./daemon.ts";
import { LICENSES, readZip } from "./pack.ts";
import { APPLE_SECRETS, appleSigning, codesignArgs, designated, dmgArgs, ENTITLEMENTS, developerIdProblem, developerIdRequirement, IDENTIFIER, notarytoolArgs, notaryResult, SIGNED, signatureProblems, signDmg, signedCode, signedProblems, signingOf, signRelease, staplerArgs, trialProblem, unsignedWarning } from "./sign.ts";

const ROOT = path.resolve(import.meta.dirname, "..");
const TEAM = "ABCDE12345";
const ALL: Record<string, string> = {
  APPLE_DEVELOPER_ID_P12: Buffer.from("the p12").toString("base64"),
  APPLE_DEVELOPER_ID_PASSWORD: " pass word ",
  APPLE_TEAM_ID: TEAM,
  APPLE_NOTARY_KEY: "-----BEGIN PRIVATE KEY-----\nabc\n-----END PRIVATE KEY-----",
  APPLE_NOTARY_KEY_ID: "KEY1234567",
  APPLE_NOTARY_ISSUER_ID: "00000000-1111-2222-3333-444444444444",
};

test("gasho-gpui is signed with its own identifier, and the six secrets are named as Gasho.Hub's and Gasho.Daemon's", () => {
  assert.deepEqual(SIGNED, { "gasho-gpui": "org.4rtofl.gasho-gpui" });
  assert.equal(IDENTIFIER, "org.4rtofl.gasho-gpui");
  assert.deepEqual([...APPLE_SECRETS], ["APPLE_DEVELOPER_ID_P12", "APPLE_DEVELOPER_ID_PASSWORD", "APPLE_TEAM_ID", "APPLE_NOTARY_KEY", "APPLE_NOTARY_KEY_ID", "APPLE_NOTARY_ISSUER_ID"]);
});

test("Developer ID's keys are read when all six are set, and the missing ones are named otherwise", () => {
  const all = appleSigning(ALL);
  assert.ok("keys" in all);
  assert.equal(all.keys.p12.toString(), "the p12");
  assert.equal(all.keys.password, " pass word ");
  assert.equal(all.keys.team, TEAM);
  assert.equal(all.keys.notaryKeyId, "KEY1234567");
  assert.equal(all.keys.notaryIssuer, "00000000-1111-2222-3333-444444444444");
  assert.deepEqual(appleSigning({}), { missing: [...APPLE_SECRETS] });
  // A blank one (a secret that is not set gives "" to the job) is missing.
  assert.deepEqual(appleSigning({ ...ALL, APPLE_NOTARY_KEY: "", APPLE_TEAM_ID: "  " }), { missing: ["APPLE_TEAM_ID", "APPLE_NOTARY_KEY"] });
});

test("without every secret, gasho-gpui is left ad hoc with a warning that names the missing ones and no value", () => {
  assert.equal(signingOf(ALL).kind, "developer-id");
  const none = signingOf({});
  assert.equal(none.kind, "ad-hoc");
  assert.match((none as { warning: string }).warning, /^::warning title=gasho-gpui is not signed with Developer ID::The Actions secrets APPLE_DEVELOPER_ID_P12, .*APPLE_NOTARY_ISSUER_ID are not set, so darwin-arm64's gasho-gpui is released signed ad hoc and not notarized/);
  const some = signingOf({ ...ALL, APPLE_NOTARY_KEY_ID: "" });
  assert.equal(some.kind, "ad-hoc");
  const warning = (some as { warning: string }).warning;
  assert.equal(warning, unsignedWarning(["APPLE_NOTARY_KEY_ID"]));
  assert.match(warning, /secrets APPLE_NOTARY_KEY_ID is not set,/);
  for (const [name, value] of Object.entries(ALL)) assert.ok(!warning.includes(value.trim()), `the warning has no value of ${name}`);
  // CI's: a trial whatever the secrets, or nothing and no warning.
  assert.deepEqual(signingOf({ ...ALL, GASHO_SIGNING: "trial" }), { kind: "trial" });
  assert.deepEqual(signingOf({ GASHO_SIGNING: "ad-hoc" }), { kind: "ad-hoc" });
  assert.throws(() => signingOf({ GASHO_SIGNING: "developer-id" }), /GASHO_SIGNING is developer-id/);
});

test("left ad hoc, the build is not touched, and the warning goes out", () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-gpui-adhoc-"));
  const file = path.join(dir, "gasho-gpui");
  fs.writeFileSync(file, "the program");
  const logged: string[] = [];
  const log = console.log;
  console.log = (...a: unknown[]) => void logged.push(a.join(" "));
  try {
    assert.equal(signRelease(dir, {}), "ad-hoc");
    assert.equal(signRelease(dir, { GASHO_SIGNING: "ad-hoc" }), "ad-hoc");
    assert.equal(fs.readFileSync(file, "utf8"), "the program");
  } finally {
    console.log = log;
    fs.rmSync(dir, { recursive: true, force: true });
  }
  assert.equal(logged.length, 1);
  assert.match(logged[0], /^::warning title=gasho-gpui is not signed with Developer ID::/);
});

test("on another machine than a Mac, Developer ID's keys stop the build", { skip: process.platform === "darwin" }, () => {
  assert.throws(() => signRelease(os.tmpdir(), ALL), /on a Mac only/);
});

test("the designated requirement of Developer ID is the identifier and the team's, whatever the certificate", () => {
  const want = `designated => identifier "org.4rtofl.gasho-gpui" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] /* exists */ and certificate leaf[field.1.2.840.113635.100.6.1.13] /* exists */ and certificate leaf[subject.OU] = ${TEAM}`;
  assert.equal(developerIdRequirement(IDENTIFIER, TEAM), want);
  assert.equal(developerIdProblem(want, IDENTIFIER, TEAM), undefined);
  // A team ID that starts with a digit is quoted.
  assert.equal(developerIdProblem(developerIdRequirement(IDENTIFIER, '"1BCDE12345"'), IDENTIFIER, "1BCDE12345"), undefined);
  // Another team, another identifier, ad hoc, a certificate of its own, or a requirement with more in it.
  assert.match(developerIdProblem(developerIdRequirement(IDENTIFIER, "ZZZZZ99999"), IDENTIFIER, TEAM) ?? "", /not designated => identifier/);
  assert.ok(developerIdProblem(developerIdRequirement("org.4rtofl.gasho-hub", TEAM), IDENTIFIER, TEAM));
  assert.ok(developerIdProblem('# designated => cdhash H"0123456789abcdef0123456789abcdef01234567"', IDENTIFIER, TEAM));
  assert.ok(developerIdProblem(`designated => identifier "${IDENTIFIER}" and certificate leaf = H"0123456789abcdef0123456789abcdef01234567"`, IDENTIFIER, TEAM));
  assert.ok(developerIdProblem(`${want} and cdhash H"0123456789abcdef0123456789abcdef01234567"`, IDENTIFIER, TEAM));
  assert.ok(developerIdProblem(undefined, IDENTIFIER, TEAM));
});

test("a trial's requirement is the identifier and its certificate", () => {
  const hash = "0123456789ABCDEF0123456789ABCDEF01234567";
  const said = `designated => identifier "org.4rtofl.gasho-gpui" and certificate leaf = H"${hash.toLowerCase()}"`;
  assert.equal(trialProblem(said, IDENTIFIER, hash), undefined);
  assert.equal(trialProblem(said, IDENTIFIER), undefined);
  assert.ok(trialProblem(said, IDENTIFIER, "F".repeat(40)));
  assert.ok(trialProblem(said.replace("gasho-gpui", "gasho-gpuix"), IDENTIFIER));
  assert.ok(trialProblem('# designated => cdhash H"0123456789abcdef0123456789abcdef01234567"', IDENTIFIER));
});

test("codesign -dv says the hardened runtime, Developer ID's certificate, the team and Apple's timestamp", () => {
  const developerId = [
    "Executable=/tmp/gasho-gpui",
    "Identifier=org.4rtofl.gasho-gpui",
    "Format=Mach-O thin (arm64)",
    "CodeDirectory v=20500 size=91200 flags=0x10000(runtime) hashes=2840+7 location=embedded",
    "Signature size=9049",
    "Authority=Developer ID Application: 4rtofl (ABCDE12345)",
    "Authority=Developer ID Certification Authority",
    "Authority=Apple Root CA",
    "Timestamp=Dec 20, 2026 at 10:00:00",
    "Info.plist=not bound",
    `TeamIdentifier=${TEAM}`,
    "Runtime Version=26.0.0",
  ].join("\n");
  assert.deepEqual(signatureProblems(developerId, true, TEAM), []);
  assert.deepEqual(signatureProblems(developerId, false), []);
  assert.deepEqual(signatureProblems(developerId, true, "ZZZZZ99999"), ["its team is ABCDE12345, not ZZZZZ99999"]);
  // As Rust's linker signs it: ad hoc, no runtime, no team, no timestamp.
  const adHoc = ["Executable=/tmp/gasho-gpui", "Identifier=gasho_gpui-0123456789abcdef", "CodeDirectory v=20400 size=91200 flags=0x20002(adhoc,linker-signed) hashes=2840+0 location=embedded", "Signature=adhoc", "TeamIdentifier=not set"].join("\n");
  assert.equal(signatureProblems(adHoc, false).length, 1);
  assert.match(signatureProblems(adHoc, false)[0], /no hardened runtime \(flags=0x20002\(adhoc,linker-signed\)/);
  assert.equal(signatureProblems(adHoc, true, TEAM).length, 4);
  // Signed with --timestamp=none: no Timestamp line.
  assert.deepEqual(signatureProblems(developerId.replace(/^Timestamp=.*\n/m, ""), true, TEAM), ["it has no timestamp of Apple's (no Timestamp=…)"]);
  // More flags beside the runtime are fine.
  assert.deepEqual(signatureProblems(developerId.replace("flags=0x10000(runtime)", "flags=0x10002(adhoc,runtime)"), false), []);
});

test("codesign signs with the hardened runtime and the identifier, with Apple's timestamp for Developer ID and none for a trial", () => {
  assert.deepEqual(codesignArgs("/d/gasho-gpui", IDENTIFIER, "ABC", "/k/signing.keychain-db", true), ["--force", "--options", "runtime", "--timestamp", "--identifier", IDENTIFIER, "--keychain", "/k/signing.keychain-db", "--sign", "ABC", "/d/gasho-gpui"]);
  assert.deepEqual(codesignArgs("/d/gasho-gpui", IDENTIFIER, "ABC", "/k/signing.keychain-db", false), ["--force", "--options", "runtime", "--timestamp=none", "--identifier", IDENTIFIER, "--keychain", "/k/signing.keychain-db", "--sign", "ABC", "/d/gasho-gpui"]);
});

// 4rtofl/Gasho.GPUI#631 完了の条件 11: the signed gasho-gpui may run the code wasmtime compiles (the app parts).
test("gasho-gpui is signed with the entitlements to run the code wasmtime compiles", () => {
  const args = codesignArgs("/d/gasho-gpui", IDENTIFIER, "ABC", "/k/signing.keychain-db", false, ENTITLEMENTS["gasho-gpui"]);
  const i = args.indexOf("--entitlements");
  assert.ok(i > 0 && args[i + 1].endsWith(path.join("scripts", "gasho-gpui.entitlements")), args.join(" "));
  assert.equal(args.at(-1), "/d/gasho-gpui");
  assert.deepEqual(Object.keys(ENTITLEMENTS), Object.keys(SIGNED));
  const plist = fs.readFileSync(ENTITLEMENTS["gasho-gpui"], "utf8");
  assert.match(plist, /<key>com\.apple\.security\.cs\.allow-jit<\/key>\s*<true\/>/);
  // CI's Mac runs a component without this one too (darwin-check.yml): a Mac with System Integrity Protection on kills gasho-gpui
  // as a component runs (4rtofl/Gasho.Epic#1319, as gasho-daemon's: Gasho.Daemon#382).
  assert.match(plist, /<key>com\.apple\.security\.cs\.allow-unsigned-executable-memory<\/key>\s*<true\/>/);
});

test("notarytool is given the App Store Connect API key as a file, its ID and issuer, and waits for Apple's answer", () => {
  const auth = { key: "/t/AuthKey.p8", keyId: "KEY1234567", issuer: "issuer" };
  assert.deepEqual(notarytoolArgs("submit", "/t/notarize.zip", auth), ["notarytool", "submit", "/t/notarize.zip", "--key", "/t/AuthKey.p8", "--key-id", "KEY1234567", "--issuer", "issuer", "--wait", "--timeout", "30m", "--output-format", "json"]);
  assert.deepEqual(notarytoolArgs("log", "id-1", auth), ["notarytool", "log", "id-1", "--key", "/t/AuthKey.p8", "--key-id", "KEY1234567", "--issuer", "issuer"]);
});

test("notarytool's result is Accepted, or anything else stops the release", () => {
  assert.deepEqual(notaryResult('{"id":"2d7e","message":"Processing complete","status":"Accepted"}\n'), { id: "2d7e", status: "Accepted" });
  assert.deepEqual(notaryResult('Conducting pre-submission checks...\n{"id":"2d7e","status":"Invalid"}'), { id: "2d7e", status: "Invalid" });
  assert.deepEqual(notaryResult(""), { status: "unknown" });
  assert.deepEqual(notaryResult("Error: HTTP status code: 401"), { status: "unknown" });
});

/** The lines of the first step of `job` in the workflow `text` whose `run` has `run`, up to the next step; the only one,
 * unless CI's, which does the same for Gasho after Gasho Canary (release-workflow.test.ts). */
function step(text: string, job: string, run: string, count = 1): string {
  const start = text.indexOf(`\n  ${job}:\n`);
  assert.ok(start >= 0, `the job ${job}`);
  const next = text.slice(start + 1).search(/\n {2}[a-z-]+:\n/);
  const body = text.slice(start, next < 0 ? undefined : start + 1 + next);
  const steps = body.split(/\n(?= {6}- )/);
  const found = steps.filter((s) => s.includes(run));
  assert.equal(found.length, count, `${count} of ${job}'s steps run ${run}`);
  return found[0];
}

test("darwin's build is signed with Developer ID only when the six secrets reach the step of the release's darwin-arm64 that signs, and never in CI", () => {
  // The jobs both releases build in (4rtofl/Gasho.GPUI#776).
  const release = fs.readFileSync(path.join(ROOT, ".github/workflows/release-build.yml"), "utf8");
  const native = step(release, "native", "node scripts/native.ts ${{ matrix.platform }}");
  for (const name of APPLE_SECRETS) {
    const line = `          ${name}: \${{ matrix.platform == 'darwin-arm64' && secrets.${name} || '' }}`;
    assert.ok(native.split("\n").includes(line), `${name} goes to the step that builds and signs, for darwin-arm64 alone`);
    const uses = release.split("\n").filter((l) => new RegExp(`secrets\\.${name}\\b`).test(l));
    // The team goes also to the step that checks the signature: it is no key.
    assert.deepEqual(uses, name === "APPLE_TEAM_ID" ? [line, line] : [line], `${name} goes nowhere else`);
  }
  // The release's build is not CI's: it is built for release, and a failure of the signature or the notarization stops it.
  assert.ok(!/GASHO_NATIVE_PROFILE|GASHO_SIGNING:/.test(release), "release-build.yml builds for release and signs as the secrets say");
  assert.ok(!/continue-on-error/.test(release), "nothing in the release goes on after a failure");
  const checked = step(release, "native", "node scripts/check-release.ts");
  assert.match(checked, /if: steps\.native\.outputs\.signing == 'developer-id'/);
  assert.match(checked, /GASHO_SIGNING_REQUIRED: developer-id/);
  assert.match(native, /id: native/);
  for (const f of fs.readdirSync(path.join(ROOT, ".github/workflows"))) {
    if (f === "release-build.yml") continue;
    const text = fs.readFileSync(path.join(ROOT, ".github/workflows", f), "utf8");
    if (f === "release.yml" || f === "stable.yml") {
      // Each hands them to that workflow, by name, and to nothing else.
      const handed = text.split("\n").filter((l) => /secrets\.APPLE_/.test(l));
      assert.deepEqual(handed, APPLE_SECRETS.map((name) => `      ${name}: \${{ secrets.${name} }}`), f);
      assert.ok(!/secrets: inherit/.test(text), f);
      continue;
    }
    assert.ok(!/APPLE_/.test(text), `${f} has no secret of Apple`);
  }
  // CI signs a build of its own (dev) with a trial's certificate, and checks it so, and that it starts.
  const ci = fs.readFileSync(path.join(ROOT, ".github/workflows/darwin-check.yml"), "utf8");
  const build = step(ci, "darwin", "node scripts/native.ts", 2);
  assert.match(build, /GASHO_SIGNING: trial/);
  assert.match(build, /GASHO_NATIVE_PROFILE: dev/);
  assert.match(step(ci, "darwin", "node scripts/check-release.ts", 2), /GASHO_SIGNING_REQUIRED: trial/);
  assert.ok(step(ci, "darwin", "node scripts/check-launch.ts", 3));
  assert.ok(step(ci, "darwin", "node --test scripts/sign.test.ts"));
});

test("the notarization's ticket is stapled to the app, once Apple has notarized it, and to nothing else", () => {
  const app = { file: `/t/${GASHO_CANARY.bundle}`, identifier: GASHO_CANARY.identifier };
  // The app runs gasho-gpui, and so the code wasmtime compiles: it has gasho-gpui's entitlements.
  const entitlements = ENTITLEMENTS["gasho-gpui"];
  const program = { file: path.join("/d", "gasho-gpui"), identifier: IDENTIFIER, entitlements };
  assert.deepEqual(signedCode("/d", app), [program, { ...app, entitlements }]);
  assert.deepEqual(signedCode("/d"), [program]);
  assert.deepEqual(staplerArgs("staple", app.file), ["stapler", "staple", app.file]);
  assert.deepEqual(staplerArgs("validate", app.file), ["stapler", "validate", app.file]);
});

// The signing itself, with a certificate made for the test, on a program that runs with the hardened runtime.
test("on macOS, a trial signs gasho-gpui with the hardened runtime and the identifier, and it still runs", { skip: process.platform !== "darwin" }, () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-gpui-sign-"));
  try {
    // A small program the linker signs ad hoc, as it signs gasho-gpui.
    fs.writeFileSync(path.join(dir, "main.c"), '#include <stdio.h>\nint main(void) { puts("runs"); return 0; }\n');
    execFileSync("cc", ["-o", path.join(dir, "gasho-gpui"), path.join(dir, "main.c")], { stdio: "inherit" });
    const file = path.join(dir, "gasho-gpui");
    assert.match(designated(file) ?? "", /^# designated => cdhash /, "the linker signs it ad hoc");
    assert.equal(signRelease(dir, { GASHO_SIGNING: "trial" }), "trial");
    assert.deepEqual(signedProblems(file, IDENTIFIER, "trial"), []);
    assert.equal(execFileSync(file, { encoding: "utf8" }), "runs\n");
    // A trial is not Developer ID's.
    assert.ok(signedProblems(file, IDENTIFIER, "developer-id", { team: TEAM }).length > 0);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

// 4rtofl/Gasho.GPUI#766, 6, and 4rtofl/Gasho.GPUI#776, 6: each app, put together, signed and zipped as native.ts does, and
// opened again. Signed ad hoc too, as a release without Apple's secrets is.
for (const mac of [GASHO_CANARY, GASHO]) test(`on macOS, ${mac.bundle} is signed as a trial and ad hoc, and its signature holds once it is zipped and opened again`, { skip: process.platform !== "darwin" }, () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-gpui-app-"));
  try {
    fs.writeFileSync(path.join(dir, "main.c"), '#include <stdio.h>\nint main(void) { puts("runs"); return 0; }\n');
    const program = path.join(dir, "gasho-gpui");
    execFileSync("cc", ["-o", program, path.join(dir, "main.c")], { stdio: "inherit" });
    for (const how of ["ad-hoc", "trial"] as const) {
      const daemon = mac === GASHO_CANARY ? fakeDaemon(path.join(dir, "daemon")) : undefined;
      // The programs of gasho-daemon are signed by its own release.
      if (daemon) for (const name of DAEMON_PROGRAMS) fs.copyFileSync(program, path.join(daemon, name));
      const app = makeApp({ app: mac, program, dir: path.join(dir, how), version: "1.8.0", root: ROOT, daemon });
      assert.equal(signRelease(dir, { GASHO_SIGNING: how }, { file: app, identifier: mac.identifier }), how);
      const zip = path.join(dir, how, APP_ZIP);
      zipApp(app, zip);
      assert.deepEqual(appProblems(mac, readZip(fs.readFileSync(zip)), "1.8.0", LICENSES), [], how);
      const opened = path.join(dir, how, "opened");
      execFileSync("ditto", ["-x", "-k", zip, opened]);
      execFileSync("codesign", ["--verify", "--strict", "--verbose=2", path.join(opened, mac.bundle)], { stdio: "inherit" });
      assert.equal(execFileSync(path.join(opened, mac.bundle, "Contents/MacOS/gasho-gpui"), { encoding: "utf8" }), "runs\n");
      // The hardened runtime (a trial's) asks for gasho-gpui's entitlements; an ad hoc signature is without either.
      const given = execFileSync("codesign", ["-d", "--entitlements", "-", path.join(opened, mac.bundle)], { encoding: "utf8" });
      for (const key of ["allow-jit", "allow-unsigned-executable-memory"]) assert.equal(given.includes(`com.apple.security.cs.${key}`), how === "trial", `${how}: ${key}`);
      // check-release.ts takes a trial's as a trial's, and neither as Developer ID's (no ticket is stapled to it).
      assert.deepEqual(appSignatureProblems(mac, zip, "", undefined), [], how);
      assert.equal(appSignatureProblems(mac, zip, "trial", undefined).length === 0, how === "trial", how);
      const developerId = appSignatureProblems(mac, zip, "developer-id", TEAM).join("\n");
      assert.match(developerId, /is not signed as developer-id/, how);
      assert.match(developerId, /stapler validate/, how);
    }
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

// 4rtofl/Gasho.GPUI#1270, 3.
test("the .dmg is signed with an identifier of its own and Apple's timestamp, and none of a program's rights", () => {
  const id = dmgIdentifier(GASHO_CANARY);
  assert.equal(id, "org.4rtofl.gasho-gpui-canary.dmg");
  assert.deepEqual(dmgArgs("/d/a.dmg", id, "ABC", "/k", true), ["--force", "--timestamp", "--identifier", id, "--keychain", "/k", "--sign", "ABC", "/d/a.dmg"]);
  assert.ok(dmgArgs("/d/a.dmg", id, "ABC", "/k", false).includes("--timestamp=none"));
  assert.deepEqual(createArgs(GASHO_CANARY, "/f", "/o.dmg"), ["create", "-volname", "Gasho Canary", "-srcfolder", "/f", "-fs", "HFS+", "-format", "ULFO", "-ov", "/o.dmg"]);
});

test("on macOS, the .dmg has the signed app and a link to Applications, and is signed as the app is", { skip: process.platform !== "darwin" }, () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-gpui-dmg-"));
  try {
    fs.writeFileSync(path.join(dir, "main.c"), '#include <stdio.h>\nint main(void) { puts("runs"); return 0; }\n');
    const program = path.join(dir, "gasho-gpui");
    execFileSync("cc", ["-o", program, path.join(dir, "main.c")], { stdio: "inherit" });
    const daemon = fakeDaemon(path.join(dir, "daemon"));
    for (const name of DAEMON_PROGRAMS) fs.copyFileSync(program, path.join(daemon, name));
    const app = makeApp({ app: GASHO_CANARY, program, dir: path.join(dir, "app"), version: "1.8.0", root: ROOT, daemon });
    signRelease(dir, { GASHO_SIGNING: "trial" }, { file: app, identifier: GASHO_CANARY.identifier });
    const dmg = path.join(dir, "gasho-canary-darwin-arm64.dmg");
    makeDmg(GASHO_CANARY, app, dmg);
    assert.match(dmgSignatureProblems(GASHO_CANARY, dmg, "trial", undefined).join("\n"), /\.dmg/, "not signed yet");
    signDmg(dmg, dmgIdentifier(GASHO_CANARY), { GASHO_SIGNING: "trial" });
    assert.deepEqual(dmgSignatureProblems(GASHO_CANARY, dmg, "trial", undefined), []);
    const opened = withDmg(dmg, (volume) => execFileSync(path.join(volume, GASHO_CANARY.bundle, "Contents/MacOS/gasho-gpui"), { encoding: "utf8" }));
    assert.equal(opened, "runs\n");
    // Neither the .dmg nor the app in it is Developer ID's.
    const developerId = dmgSignatureProblems(GASHO_CANARY, dmg, "developer-id", TEAM).join("\n");
    for (const said of [/\.dmg is not signed as developer-id/, /Gasho Canary\.app is not signed as developer-id/, /stapler validate refuses gasho-canary/, /spctl --assess --type open/]) assert.match(developerId, said);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("on macOS, an app changed after it was signed is refused", { skip: process.platform !== "darwin" }, () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-gpui-app-"));
  try {
    fs.writeFileSync(path.join(dir, "main.c"), "int main(void) { return 0; }\n");
    const program = path.join(dir, "gasho-gpui");
    execFileSync("cc", ["-o", program, path.join(dir, "main.c")], { stdio: "inherit" });
    const app = makeApp({ app: GASHO_CANARY, program, dir, version: "1.8.0", root: ROOT });
    signRelease(dir, { GASHO_SIGNING: "trial" }, { file: app, identifier: GASHO_CANARY.identifier });
    fs.appendFileSync(path.join(app, "Contents/Resources", LICENSES[0]), "changed\n");
    const zip = path.join(dir, APP_ZIP);
    zipApp(app, zip);
    assert.match(appSignatureProblems(GASHO_CANARY, zip, "trial", undefined).join("\n"), /codesign --verify --strict/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
