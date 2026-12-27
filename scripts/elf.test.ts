// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What elf.ts reads of a Linux program, on stand-ins (fake-elf.ts) and on this machine's Node.js: node --test scripts/*.test.ts
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import fs from "node:fs";
import { test } from "node:test";
import { GLIBC_MAX, glibcProblems, glibcVersions } from "./elf.ts";
import { fakeElf } from "./fake-elf.ts";

test("the versions a program asks of glibc are read, of each of its libraries and of no other library", () => {
  const elf = fakeElf({ "libm.so.6": ["GLIBC_2.29"], "libstdc++.so.6": ["GLIBCXX_3.4.30", "CXXABI_1.3"], "libc.so.6": ["GLIBC_2.34", "GLIBC_2.2.5"] });
  assert.deepEqual(glibcVersions(elf), ["GLIBC_2.29", "GLIBC_2.34", "GLIBC_2.2.5"]);
});

test("glibc 2.35 (Ubuntu 22.04's) and older are taken, and newer is refused", () => {
  assert.equal(GLIBC_MAX, "2.35");
  assert.deepEqual(glibcProblems(fakeElf({ "libc.so.6": ["GLIBC_2.2.5", "GLIBC_2.9", "GLIBC_2.35"] })), []);
  for (const newer of ["GLIBC_2.36", "GLIBC_2.35.1", "GLIBC_2.100", "GLIBC_3.0"]) {
    assert.deepEqual(glibcProblems(fakeElf({ "libc.so.6": ["GLIBC_2.2.5", newer] })), [`it asks glibc for ${newer}, newer than 2.35: it does not start on Ubuntu 22.04`]);
  }
  // As ld marks a program with packed relocations, which glibc reads from 2.36 on.
  assert.match(glibcProblems(fakeElf({ "libc.so.6": ["GLIBC_2.2.5", "GLIBC_ABI_DT_RELR"] })).join("\n"), /GLIBC_ABI_DT_RELR/);
});

test("a file that is no program of Linux, is cut short, or asks nothing of glibc is refused", () => {
  assert.match(glibcProblems(Buffer.from("the program\n".repeat(20))).join("\n"), /cannot be read as a Linux program/);
  const elf = fakeElf();
  assert.match(glibcProblems(elf.subarray(0, elf.length - 100)).join("\n"), /cannot be read as a Linux program/);
  assert.match(glibcProblems(fakeElf({ "libgcc_s.so.1": ["GCC_3.0"] })).join("\n"), /asks no version of glibc/);
});

test("a real program's versions are those readelf reads", (t) => {
  if (process.platform !== "linux" || spawnSync("readelf", ["--version"]).status !== 0) return t.skip("no readelf here");
  const said = execFileSync("readelf", ["-VW", process.execPath], { encoding: "utf8", maxBuffer: 1 << 28 });
  const needs = said.slice(said.indexOf("Version needs section"));
  const want = [...needs.matchAll(/Name: (GLIBC_\S+)/g)].map((m) => m[1]);
  assert.ok(want.length > 0);
  // Each once, though several libraries are asked for it.
  assert.deepEqual(glibcVersions(fs.readFileSync(process.execPath)).sort(), [...new Set(want)].sort());
});
