// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The tests of gasho-gpui-core are one program, crates/core/tests/suite/main.rs, which names each file of them: cargo
// says nothing of a file it does not name, and the tests in it do not run (4rtofl/Gasho.Epic#1730). node --test
// scripts/*.test.ts
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "node:test";

import { ROOT } from "./native.ts";

const SUITE = path.join(ROOT, "crates/core/tests/suite");

test("main.rs names every file of the tests of gasho-gpui-core", () => {
  const files = fs.readdirSync(SUITE).filter((f) => f.endsWith(".rs") && f !== "main.rs");
  const main = fs.readFileSync(path.join(SUITE, "main.rs"), "utf8");
  const named = [...main.matchAll(/^mod (\w+);\r?$/gm)].map((m) => `${m[1]}.rs`);
  assert.deepEqual(named.sort(), files.sort());
});
