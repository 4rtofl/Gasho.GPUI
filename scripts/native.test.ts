// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// How native.ts builds gasho-gpui (the profile, where cargo puts it) and which machines' it signs: node --test
// scripts/*.test.ts
import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "node:test";
import { builtPath, cargoBuildArgs, featuresOf, profileOf, RELEASE_TARGETS, signs, updatesOf } from "./native.ts";

test("only darwin's build is signed: linux-x64's and windows-x64's are built as before", () => {
  assert.deepEqual(Object.keys(RELEASE_TARGETS).filter(signs), ["darwin-arm64"]);
  assert.equal(signs("darwin-x64"), true);
  assert.equal(signs("linux-x64"), false);
  assert.equal(signs("windows-x64"), false);
});

test("a release is built for release; CI's darwin-arm64 asks for a dev build, signed the same way", () => {
  assert.equal(profileOf({}), "release");
  assert.equal(profileOf({ GASHO_NATIVE_PROFILE: "" }), "release");
  assert.equal(profileOf({ GASHO_NATIVE_PROFILE: "release" }), "release");
  assert.equal(profileOf({ GASHO_NATIVE_PROFILE: "dev" }), "dev");
  assert.throws(() => profileOf({ GASHO_NATIVE_PROFILE: "debug" }), /GASHO_NATIVE_PROFILE is debug: it is dev, release or not set/);
});

test("cargo builds the release as before, and a dev build without --release, from where cargo puts each", () => {
  assert.deepEqual(cargoBuildArgs("aarch64-apple-darwin", "release"), ["build", "--release", "--locked", "--target", "aarch64-apple-darwin"]);
  assert.deepEqual(cargoBuildArgs("x86_64-unknown-linux-gnu", "release"), ["build", "--release", "--locked", "--target", "x86_64-unknown-linux-gnu"]);
  assert.deepEqual(cargoBuildArgs(undefined, "release"), ["build", "--release", "--locked"]);
  assert.deepEqual(cargoBuildArgs(undefined, "dev"), ["build", "--locked"]);
  assert.equal(builtPath("/t", "x86_64-pc-windows-msvc", "release", "gasho-gpui.exe"), "/t/x86_64-pc-windows-msvc/release/gasho-gpui.exe");
  assert.equal(builtPath("/t", undefined, "release", "gasho-gpui"), "/t/release/gasho-gpui");
  assert.equal(builtPath("/t", undefined, "dev", "gasho-gpui"), "/t/debug/gasho-gpui");
});

// docs/self-update.md: `cargo build` alone, and CI's dev build, look for no updates.
test("a build for release looks for its updates, and one that is not released does not", () => {
  assert.equal(updatesOf("release", {}), "release");
  assert.equal(updatesOf("release", { GASHO_GPUI_UPDATES: "" }), "release");
  assert.equal(updatesOf("dev", {}), "");
  assert.equal(updatesOf("release", { GASHO_GPUI_UPDATES: "http://127.0.0.1:8000/gpui" }), "http://127.0.0.1:8000/gpui");
});

// docs/canary.md: Gasho by default, Gasho Canary with the cargo feature canary.
test("the app is built as Gasho by default, and as Gasho Canary with GASHO_NATIVE_FEATURES=canary", () => {
  assert.deepEqual(featuresOf({}), []);
  assert.deepEqual(featuresOf({ GASHO_NATIVE_FEATURES: "" }), []);
  assert.deepEqual(featuresOf({ GASHO_NATIVE_FEATURES: "canary" }), ["canary"]);
  assert.throws(() => featuresOf({ GASHO_NATIVE_FEATURES: "beta" }), /GASHO_NATIVE_FEATURES is beta: it is canary or not set/);
  assert.deepEqual(cargoBuildArgs(undefined, "release", ["canary"]), ["build", "--release", "--locked", "--features", "canary"]);
  assert.deepEqual(cargoBuildArgs("aarch64-apple-darwin", "dev", ["canary"]), ["build", "--locked", "--target", "aarch64-apple-darwin", "--features", "canary"]);
});

// Until 4rtofl/Gasho.Epic#1017 releases the two apps apart, the release is Gasho Canary: the Beta features were on
// for everyone, and the default build has none of them.
test("the release is built as Gasho Canary until each app is released apart", () => {
  const yml = fs.readFileSync(new URL("../.github/workflows/release.yml", import.meta.url), "utf8");
  assert.match(yml, /\n {10}GASHO_NATIVE_FEATURES: canary\n/);
});
