// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What web.ts changes in egpui's source and reads in Cargo.lock: node --test scripts/*.test.ts
import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "node:test";
import { clippy, LINKED, lockedCrates, namesStdInstant, strayCrates, withWebTime } from "./web.ts";

const LOCK = fs.readFileSync(new URL("../Cargo.lock", import.meta.url), "utf8");

test("web-time's Instant takes the place of std's, in every spelling of a use, and the rest stays std's", () => {
  for (const [from, to] of [
    ["use std::time::Instant;", "use web_time::Instant;"],
    ["use std::time::{Duration, Instant};", "use std::time::{Duration};\nuse web_time::Instant;"],
    ["    use std::time::{Instant};", "    use web_time::Instant;"],
    ["use std::{\n    rc::Rc,\n    time::{Duration, Instant},\n};", "use std::{rc::Rc, time::{Duration}};\nuse web_time::Instant;"],
    ["use std::{cell::{Cell, RefCell}, time::Instant};", "use std::{cell::{Cell, RefCell}};\nuse web_time::Instant;"],
    ["let at: std::time::Instant = now;", "let at: web_time::Instant = now;"],
    ["use std::time::Duration;", "use std::time::Duration;"],
  ]) {
    assert.equal(withWebTime(from), to);
    assert.ok(!namesStdInstant(to), to);
  }
  assert.ok(namesStdInstant("use std::{rc::Rc, time::{Duration, Instant}};"));
  assert.ok(namesStdInstant("use std::time::Instant as Now;"));
});

test("a crate of another version than Cargo.lock's is told", () => {
  const lock = '[[package]]\nname = "a"\nversion = "1.0.0"\nsource = "registry"\nchecksum = "abc"\n\n[[package]]\nname = "b"\nversion = "2.0.0"\n';
  assert.deepEqual(lockedCrates(lock)[0], { name: "a", version: "1.0.0", source: "registry", checksum: "abc" });
  assert.deepEqual(strayCrates(lock, lock), []);
  assert.deepEqual(strayCrates(lock, lock.replace("2.0.0", "2.1.0")), ["b 2.1.0"]);
});

test("Cargo.lock has the wasm-bindgen and the egpui web.ts is written for", () => {
  const source = fs.readFileSync(new URL("web.ts", import.meta.url), "utf8");
  const version = (name: string) => lockedCrates(LOCK).find((c) => c.name === name)?.version;
  assert.ok(source.includes(`WASM_BINDGEN_VERSION = "${version("wasm-bindgen")}"`));
  assert.ok(source.includes(`EGPUI = "${version("egpui")}"`));
});

test("the folder cargo is run in has every crate of the workspace", () => {
  const manifest = fs.readFileSync(new URL("../Cargo.toml", import.meta.url), "utf8");
  const members = /^members = \[(.*)\]$/m.exec(manifest)?.[1].split(",").map((m) => m.trim().replaceAll('"', ""));
  assert.ok(members?.includes("crates/core"));
  for (const member of members) assert.ok(LINKED.includes(member.split("/")[0]), `${member} is linked`);
});

// A crate's own folder leads clippy to the repository's clippy.toml, which has none of the web's lints.
test("the web's clippy checks gasho-gpui-core, gasho-gpui-primitives, gasho-gpui-protocol and gasho-gpui-ui-kit too, with the lints of the web", () => {
  const { args, env } = clippy("/work");
  const packages = args.flatMap((arg, i) => (arg === "-p" ? [args[i + 1]] : []));
  assert.deepEqual(packages, ["gasho-gpui", "gasho-gpui-core", "gasho-gpui-primitives", "gasho-gpui-protocol", "gasho-gpui-ui-kit"]);
  assert.ok(args.includes("--lib"), "the crates of crates/ have a library alone");
  assert.equal(env.CLIPPY_CONF_DIR, "/work");
});
