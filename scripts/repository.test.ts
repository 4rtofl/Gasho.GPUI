// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The repositories of apt, dnf and pacman, and Homebrew's cask (repository.ts, cask.ts): what can be told without the
// package managers, which the workflow check-repositories.yml has (check-repository.ts). node --test scripts/*.test.ts.
// The conditions are those of 4rtofl/Gasho.GPUI#1271.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { GASHO, GASHO_CANARY, packageFiles } from "./app.ts";
import { BASE, cask } from "./cask.ts";
import { commands, throwawayKey } from "./check-repository.ts";
import { ROOT } from "./native.ts";
import { aptIndexes, DNF_REPO, KEY_FINGERPRINT, newer, releaseTag, signedTag, toPublish, withKey } from "./repository.ts";

const read = (file: string) => fs.readFileSync(path.join(ROOT, file), "utf8");
const workflow = (name: string) => read(`.github/workflows/${name}.yml`).replace(/^\s*#.*\n/gm, "");
const jobs = (text: string) => Object.fromEntries(text.slice(text.indexOf("\njobs:\n") + 7).split(/\n(?= {2}[a-z]+:\n)/).map((j) => [/^ {2}([a-z]+):/.exec(j)![1], j]));
const noGpg = spawnSync("gpg", ["--version"]).error !== undefined;

// 7
test("the key's fingerprint is the one that was decided, and README.md says it, to read and to pacman", () => {
  assert.equal(KEY_FINGERPRINT, "ED770E490FC311E8BBF64E4F2BB6856AD7C8B44B");
  const readme = read("README.md");
  assert.ok(readme.replace(/[ \n]/g, "").includes(KEY_FINGERPRINT));
  assert.ok(readme.includes(KEY_FINGERPRINT.replace(/(.{4})(?!$)/g, "$1 ").replace(/^((?:\S+ ){4}\S+) /, "$1  ")), "as gpg shows it");
  assert.ok(commands(readme, "Arch Linux").includes(`sudo pacman-key --lsign-key ${KEY_FINGERPRINT}\n`));
});

// 1, 2, 3 and 5: check-repository.ts runs these very commands.
test("README.md has commands for apt, dnf, pacman and Homebrew, which ask for signatures", () => {
  const readme = read("README.md");
  assert.match(commands(readme, "Ubuntu・Debian（apt）"), /signed-by=\/etc\/apt\/keyrings\/gasho\.asc\] https:\/\/gasho\.4rtofl\.org\/gpui\/apt gasho main/);
  assert.match(commands(readme, "Fedora（dnf）"), /\/gpui\/gasho\.repo\n/);
  assert.match(commands(readme, "Arch Linux（pacman）"), /SigLevel = Required\\nServer/);
  assert.equal(commands(readme, "Homebrew（Mac・Linux）"), "brew install --cask 4rtofl/tap/gasho-canary");
  for (const line of ["gpgcheck=1", "repo_gpgcheck=1", `gpgkey=${BASE}/gasho.asc`, `baseurl=${BASE}/rpm`]) assert.ok(DNF_REPO.split("\n").includes(line), line);
  assert.doesNotMatch(readme, /trusted=yes|--nogpgcheck|SigLevel = (Optional|Never)|allow-unauthenticated/);
});

test("a newer version with all of its packages is published, and nothing else", () => {
  const assets = Object.values(packageFiles(GASHO_CANARY, "1.10.0"));
  assert.equal(toPublish({ version: "1.10.0", assets }, undefined).version, "1.10.0");
  assert.equal(toPublish({ version: "1.10.0", assets }, "1.9.9").version, "1.10.0");
  for (const out of ["1.10.0", "1.10.1", "2.0.0"]) assert.equal(toPublish({ version: "1.10.0", assets }, out).version, undefined, out);
  assert.match(toPublish({ version: "1.10.0", assets: assets.slice(1) }, "1.9.9").why, /has no gasho-canary_1\.10\.0_amd64\.deb/);
  assert.equal(toPublish({ version: "1.10.0", assets: [] }, undefined).version, undefined);
  assert.deepEqual([newer("1.0.10", "1.0.9"), newer("1.0.9", "1.0.10"), newer("1.0.9", "1.0.9")], [true, false, false]);
  assert.deepEqual([releaseTag("1.10.0"), releaseTag("1.10.100"), signedTag("1.10.0")], ["gpui-v1.10.0", "gpui-stable-v1.10.100", "gpui-packages-v1.10.0"]);
});

// 5: on macOS the app updates itself, and on Linux Homebrew does.
test("the cask has the .dmg for macOS and the archive for Linux, each by its SHA-256", () => {
  const text = cask(GASHO_CANARY, "1.10.0", { dmg: "a".repeat(64), brew: "b".repeat(64) });
  assert.match(text, /^cask "gasho-canary" do\n {2}version "1\.10\.0"\n {2}sha256 arm: +"a{64}",\n +x86_64_linux: "b{64}"\n/m);
  const [, mac, linux] = /on_macos do\n([\s\S]*?)\n {2}end\n {2}on_linux do\n([\s\S]*?)\n {2}end\n/.exec(text)!;
  assert.ok(mac.includes(`url "${BASE}/#{version}/gasho-canary-darwin-arm64.dmg"`) && mac.includes("auto_updates true") && mac.includes('app "Gasho Canary.app"'));
  assert.ok(linux.includes(`url "${BASE}/#{version}/gasho-canary-linux-x64.tar.gz"`) && !linux.includes("auto_updates"));
  assert.ok(linux.includes('binary "gasho-canary/gasho-gpui", target: "gasho-canary"'));
  // The app writes an entry and an icon by its own id in the same folders, and Homebrew puts no file where one is.
  const targets = [...linux.matchAll(/target: "#\{Dir\.home\}\/(.*)"/g)].map(([, target]) => target);
  assert.deepEqual(targets, [".local/share/applications/gasho-gpui-canary-homebrew.desktop", ".local/share/icons/hicolor/256x256/apps/gasho-gpui-canary-homebrew.png"]);
  const stable = cask(GASHO, "1.10.100", { dmg: "a".repeat(64), brew: "b".repeat(64) });
  assert.ok(stable.startsWith("# Written") && stable.includes('cask "gasho" do') && !/canary/i.test(stable), "nothing in common with Gasho's");
});

// 8
test("the key is only in a folder that goes away, and another key than the one expected is refused", { skip: noGpg }, () => {
  const passphrase = "a pass 'phrase'";
  const { key, fingerprint } = throwawayKey(passphrase);
  let home = "";
  const signed = withKey(key, passphrase, fingerprint, (signer) => {
    home = signer.home;
    assert.equal(fs.statSync(home).mode & 0o777, 0o700);
    assert.equal(fs.statSync(signer.passphraseFile).mode & 0o777, 0o600);
    assert.match(signer.publicKey, /^-----BEGIN PGP PUBLIC KEY BLOCK-----/);
    return aptIndexes([], signer, new Date(0));
  });
  assert.match(signed["apt/dists/gasho/InRelease"].toString(), /^-----BEGIN PGP SIGNED MESSAGE-----[\s\S]*Date: Thu, 01 Jan 1970 00:00:00 \+0000/);
  assert.ok(home && !fs.existsSync(home));
  const left = () => fs.readdirSync(os.tmpdir()).filter((f) => f.startsWith("gasho-key-"));
  const before = left();
  const said = (run: () => void) => {
    try {
      run();
    } catch (e) {
      return String(e);
    }
    return assert.fail("it was let through");
  };
  const errors = [
    said(() => withKey(key, passphrase, KEY_FINGERPRINT, () => assert.fail())),
    said(() => withKey("no key", passphrase, fingerprint, () => assert.fail())),
    said(() => withKey(key, "wrong", fingerprint, (s) => s.sign("x", "--detach-sign"))),
  ];
  assert.match(errors[0], new RegExp(`the key is not ${KEY_FINGERPRINT}, but ${fingerprint}`));
  for (const e of errors) assert.ok(!e.includes(passphrase) && !e.includes("A key of a check") && !e.includes("PRIVATE"), e);
  assert.deepEqual(left(), before);
});

// 8
test("the secrets are in the one step that needs them, of a workflow that runs from main alone", () => {
  const text = workflow("repositories");
  // Gasho.Epic's Worker starts it (infra/release-trigger): GitHub's own schedule does not fire in 4rtofl's repositories.
  assert.match(text, /\non:\n {2}workflow_dispatch:\n\npermissions: \{\}\n/);
  const { plan, sign, publish, tap } = jobs(text);
  assert.match(plan, /\n {4}if: github\.repository == '4rtofl\/Gasho\.GPUI' && github\.ref == 'refs\/heads\/main'\n/);
  assert.match(sign, /\n {4}needs: plan\n/);
  assert.match(sign, /\n {4}environment: packages\n {4}permissions:\n {6}contents: read\n {6}attestations: read\n/);
  assert.match(sign, /persist-credentials: false/);
  assert.match(publish, /\n {4}needs: sign\n[\s\S]*\n {6}contents: write\n/);
  assert.match(tap, /needs: \[plan, publish\]\n {4}if: \$\{\{ !cancelled\(\) && needs\.plan\.result == 'success' \}\}\n/);
  const uses = (job: string) => [...job.matchAll(/secrets\.(\w+)/g)].map((m) => m[1]);
  assert.deepEqual([uses(plan), uses(sign), uses(publish), uses(tap)], [[], ["GASHO_PACKAGES_KEY", "GASHO_PACKAGES_PASSPHRASE"], [], ["GASHO_TAP_KEY"]]);
  for (const job of [sign, tap]) assert.equal(job.split(/\n(?= {6}- )/).filter((s) => s.includes("secrets.")).length, 1);
  assert.doesNotMatch(text, /set -x|echo "?\$GASHO_(PACKAGES|TAP)/);
  for (const f of fs.readdirSync(path.join(ROOT, ".github/workflows")).filter((f) => f !== "repositories.yml")) assert.doesNotMatch(read(`.github/workflows/${f}`), /secrets\.GASHO_(PACKAGES|TAP)/, f);
});

// 6: of what publish does, the push to the branch is the last, and it is one commit.
test("the signed files are on a release before the branch names them", () => {
  const source = read("scripts/repository.ts");
  const body = source.slice(source.indexOf("\nfunction publish("), source.indexOf("\nif (import.meta.main)"));
  const order = ['"release", "create"', '"release", "upload"', '"commit-tree"', '"push"'].map((s) => body.indexOf(s));
  assert.ok(order.every((at, i) => at > (order[i - 1] ?? 0)), order.join());
  assert.doesNotMatch(body, /--force|\+\$\{commit\}/);
  assert.match(body, /"--latest=false"/, "the newest release stays the app's");
});

// 1 to 5
test("the package managers run README's commands for a pull request that changes the repositories", () => {
  const text = workflow("check-repositories");
  for (const on of ["ubuntu:22.04", "ubuntu:24.04", "fedora:latest", "archlinux:latest", "ghcr.io/homebrew/brew:latest"]) assert.ok(text.includes(on), on);
  for (const file of ["README.md", "scripts/repository.ts", "scripts/cask.ts", "infra/install/src/**"]) assert.ok(text.includes(`- ${file}\n`), file);
  assert.match(text, /check-repository\.ts make/);
  assert.match(text, /check-repository\.ts use/);
  assert.match(workflow("darwin-check"), /node scripts\/check-repository\.ts mac dist\/release\/gasho-canary-darwin-arm64\.dmg/);
  assert.doesNotMatch(text, /secrets\./);
});
