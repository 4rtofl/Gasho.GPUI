// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// How check-release.ts reads gasho-gpui.exe (its PE headers and resources), on stand-ins of fake-exe.ts:
// node --test scripts/*.test.ts
import assert from "node:assert/strict";
import { test } from "node:test";
import { productOf, windowsProgramProblems } from "./check-release.ts";
import { fakeExe } from "./fake-exe.ts";

test("a program of the GUI with Gasho's version and an icon of ID 1 is taken", () => {
  assert.deepEqual(windowsProgramProblems(fakeExe({ version: "1.8.0" }), "1.8.0"), []);
  assert.deepEqual(windowsProgramProblems(fakeExe({ version: "2.0.0-rc.1" }), "2.0.0-rc.1"), []);
});

test("a program that opens a console window is refused", () => {
  assert.deepEqual(windowsProgramProblems(fakeExe({ subsystem: 3 }), "1.8.0"), ["its subsystem is 3 (console), not 2 (GUI): it opens a console window"]);
});

test("a program without version information, or with another version or product, is refused", () => {
  assert.deepEqual(windowsProgramProblems(fakeExe({ version: null }), "1.8.0"), ["it has no version information (VERSIONINFO)"]);
  assert.deepEqual(windowsProgramProblems(fakeExe({ version: "1.7.9" }), "1.8.0"), [
    "its file version is 1.7.9.0, not 1.8.0.0",
    'its ProductVersion is "1.7.9", not "1.8.0"',
    'its FileVersion is "1.7.9", not "1.8.0"',
  ]);
  assert.deepEqual(windowsProgramProblems(fakeExe({ strings: { ProductName: "gasho-gpui", FileVersion: "1.8.0" } }), "1.8.0"), [
    'its ProductName is "gasho-gpui", not "Gasho"',
    "its ProductVersion is missing, not \"1.8.0\"",
  ]);
});

// Gasho Canary's exe says its own name (build.rs), which the release checks while it builds Gasho Canary.
test("Gasho Canary's program is taken with its own name, and Gasho's is not", () => {
  assert.equal(productOf([]), "Gasho");
  assert.equal(productOf(["canary"]), "Gasho Canary");
  const canary = fakeExe({ strings: { ProductName: "Gasho Canary", ProductVersion: "1.8.0", FileVersion: "1.8.0" } });
  assert.deepEqual(windowsProgramProblems(canary, "1.8.0", "Gasho Canary"), []);
  assert.deepEqual(windowsProgramProblems(fakeExe({ version: "1.8.0" }), "1.8.0", "Gasho Canary"), [
    'its ProductName is "Gasho", not "Gasho Canary"',
  ]);
});

test("a program without an icon of ID 1 is refused", () => {
  assert.deepEqual(windowsProgramProblems(fakeExe({ icon: false }), "1.8.0"), ["it has no icon of ID 1, the one GPUI gives the window and the taskbar"]);
});

test("a program without resources, or that is not one, is refused", () => {
  assert.deepEqual(windowsProgramProblems(fakeExe({ version: null, icon: false }), "1.8.0"), [
    "it has no version information (VERSIONINFO)",
    "it has no icon of ID 1, the one GPUI gives the window and the taskbar",
  ]);
  assert.match(windowsProgramProblems(Buffer.from("the program for windows-x64\n"), "1.8.0").join("\n"), /^cannot be read as a Windows program: no MZ header$/);
  assert.match(windowsProgramProblems(fakeExe().subarray(0, 0x300), "1.8.0").join("\n"), /^its resources cannot be read: /);
});
