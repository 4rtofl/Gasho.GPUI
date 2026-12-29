// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// 4rtofl/Gasho.GPUI#631's completion condition 9: Gasho (the default build) has nothing that runs WebAssembly
// (gasho-wasm-host, wasmtime): the trial feature wasm-plugins is Gasho Canary's alone (docs/canary.md). Read in what
// cargo resolves for each build (`cargo metadata`, which compiles nothing), from gasho-gpui down. node --test
// scripts/*.test.ts
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { test } from "node:test";

const ROOT = new URL("..", import.meta.url);

interface Metadata {
  packages: { id: string; name: string }[];
  resolve: { root: string; nodes: { id: string; deps: { pkg: string; dep_kinds: { kind: string | null }[] }[] }[] };
}

/** The names of the packages the build `features` links gasho-gpui with: its dependencies, theirs, and on. */
function linked(features: string[]): Set<string> {
  const out = execFileSync("cargo", ["metadata", "--locked", "--format-version", "1", ...features], {
    cwd: ROOT,
    encoding: "utf8",
    maxBuffer: 256 << 20,
  });
  const metadata = JSON.parse(out) as Metadata;
  const nodes = new Map(metadata.resolve.nodes.map((n) => [n.id, n]));
  const names = new Map(metadata.packages.map((p) => [p.id, p.name]));
  const seen = new Set<string>();
  const next = [metadata.resolve.root];
  while (next.length > 0) {
    const id = next.pop()!;
    if (seen.has(id)) continue;
    seen.add(id);
    for (const dep of nodes.get(id)?.deps ?? []) {
      // What the program is linked with: neither the tests' (dev) nor the build scripts' dependencies.
      if (dep.dep_kinds.some((k) => k.kind === null)) next.push(dep.pkg);
    }
  }
  return new Set([...seen].map((id) => names.get(id)!));
}

const WASM = ["gasho-wasm-host", "wasmtime", "wasmtime-wasi", "cranelift-codegen"];

test("Gasho is built without gasho-wasm-host and wasmtime", () => {
  const gasho = linked([]);
  assert.ok(gasho.has("gasho-gpui"));
  for (const name of WASM) assert.ok(!gasho.has(name), `Gasho links ${name}`);
});

test("Gasho Canary runs the app parts with them", () => {
  const canary = linked(["--features", "canary"]);
  for (const name of WASM) assert.ok(canary.has(name), `Gasho Canary links ${name}`);
});

// 4rtofl/Gasho.GPUI#853's completion condition 5: neither has the Gasho Canary that runs in a page (docs/web-host.md).
test("the Gasho Canary of a page is built without them", () => {
  const page = linked(["--features", "canary", "--filter-platform", "wasm32-unknown-unknown"]);
  assert.ok(page.has("gasho-gpui"));
  for (const name of WASM) assert.ok(!page.has(name), `the page links ${name}`);
});

// 4rtofl/Gasho.Epic#1730: the tests' stand-in for gasho-hub (crates/test-support) is a dev-dependency alone.
test("no build of the app has gasho-gpui-test-support", () => {
  for (const features of [[], ["--features", "canary"]]) {
    const app = linked(features);
    assert.ok(app.has("gasho-gpui-core"));
    assert.ok(!app.has("gasho-gpui-test-support"), `linked with ${features.join(" ") || "the default features"}`);
  }
});
