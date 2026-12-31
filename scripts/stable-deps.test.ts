// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// 4rtofl/Gasho.GPUI#631's completion condition 9: Gasho (the default build) has nothing that runs WebAssembly
// (gasho-wasm-host, wasmtime): the trial feature wasm-plugins is Gasho Canary's alone (docs/canary.md). Read in what
// cargo resolves for each build (`cargo metadata`, which compiles nothing), from gasho-gpui down. node --test
// scripts/*.test.ts
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";

const ROOT = new URL("..", import.meta.url);

interface Metadata {
  packages: { id: string; name: string }[];
  resolve: { nodes: { id: string; deps: { pkg: string; dep_kinds: { kind: string | null }[] }[] }[] };
}

/**
 * The names of the packages the build `features` links the package `root` with: its dependencies, theirs, and on. With
 * `tests`, what its own tests and build script take too.
 */
function linked(features: string[], root = "gasho-gpui", tests = false): Set<string> {
  const out = execFileSync("cargo", ["metadata", "--locked", "--format-version", "1", ...features], {
    cwd: ROOT,
    encoding: "utf8",
    maxBuffer: 256 << 20,
  });
  const metadata = JSON.parse(out) as Metadata;
  const nodes = new Map(metadata.resolve.nodes.map((n) => [n.id, n]));
  const names = new Map(metadata.packages.map((p) => [p.id, p.name]));
  const seen = new Set<string>();
  const start = metadata.packages.find((p) => p.name === root)?.id;
  assert.ok(start, `the workspace has ${root}`);
  const next = [start];
  while (next.length > 0) {
    const id = next.pop()!;
    if (seen.has(id)) continue;
    seen.add(id);
    for (const dep of nodes.get(id)?.deps ?? []) {
      // What the program is linked with: neither the tests' (dev) nor the build scripts' dependencies.
      if (dep.dep_kinds.some((k) => k.kind === null) || (tests && id === start)) next.push(dep.pkg);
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

// 4rtofl/Gasho.GPUI#787: what plays the sounds of the Viewer (4rtofl/Gasho.Epic#1269) and of the cards is Gasho Canary's
// alone (its completion condition 9), and not the web's, which has no Viewer and plays none of a card's.
test("cpal is linked by Gasho Canary for macOS and Windows alone", () => {
  const targets = { "aarch64-apple-darwin": true, "x86_64-pc-windows-msvc": true, "x86_64-unknown-linux-gnu": false, "wasm32-unknown-unknown": false };
  for (const [target, plays] of Object.entries(targets)) {
    const on = ["--filter-platform", target];
    assert.ok(!linked(on).has("cpal"), `Gasho links cpal for ${target}`);
    assert.equal(linked([...on, "--features", "canary"]).has("cpal"), plays, `Gasho Canary for ${target}`);
  }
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

// 4rtofl/Gasho.Epic#1867: gasho-gpui-primitives (crates/primitives) is below gasho-gpui-core, and its tests are too.
test("gasho-gpui-primitives has nothing of gasho-gpui-core", () => {
  for (const features of [[], ["--features", "canary"]]) {
    assert.ok(linked(features).has("gasho-gpui-primitives"));
    const primitives = linked(features, "gasho-gpui-primitives", true);
    for (const name of ["gasho-gpui", "gasho-gpui-core", "gasho-gpui-test-support"]) assert.ok(!primitives.has(name), `gasho-gpui-primitives has ${name}`);
  }
});

// 4rtofl/Gasho.Epic#1876: gasho-gpui-ui-kit (crates/ui-kit) is above gasho-gpui-primitives and apart from gasho-gpui-core.
test("gasho-gpui-ui-kit has nothing of gasho-gpui-core", () => {
  for (const features of [[], ["--features", "canary"]]) {
    assert.ok(linked(features).has("gasho-gpui-ui-kit"));
    const uiKit = linked(features, "gasho-gpui-ui-kit", true);
    assert.ok(uiKit.has("gasho-gpui-primitives"));
    // The fields are in it (4rtofl/Gasho.Epic#1882): the message box reads its Markdown with nothing of gasho-gpui-core.
    assert.ok(uiKit.has("markdown"), "gasho-gpui-ui-kit reads the message box's Markdown");
    for (const name of ["gasho-gpui", "gasho-gpui-core", "gasho-gpui-test-support"]) assert.ok(!uiKit.has(name), `gasho-gpui-ui-kit has ${name}`);
  }
});

// 4rtofl/Gasho.GPUI#985: the Markdown is drawn by gasho-gpui-ui-kit, from values the app makes of what its screens hold.
test("gasho-gpui-ui-kit draws the Markdown with nothing of the screens", () => {
  for (const name of ["markdown_view.rs", "rich_text.rs"]) {
    assert.ok(!existsSync(new URL(`src/ui/${name}`, ROOT)), `src/ui/${name} is moved`);
    const code = readFileSync(new URL(`crates/ui-kit/src/${name}`, ROOT), "utf8")
      .split("\n")
      .filter((line) => !line.trimStart().startsWith("//"))
      .join("\n");
    for (const what of ["gasho_gpui::", "gasho_gpui_core", "Root", "Detail", "MediaEntry", "GitHubRefKey", "reply_image", "reply_visual"]) {
      assert.ok(!new RegExp(`\\b${what}`).test(code), `crates/ui-kit/src/${name} names ${what}`);
    }
  }
});

// 4rtofl/Gasho.GPUI#1001: the dialogs are given what they say and do by the app.
test("gasho-gpui-ui-kit draws the dialogs with nothing of the screens", () => {
  for (const name of ["modal.rs", "confirm.rs", "enter.rs"]) {
    const code = readFileSync(new URL(`crates/ui-kit/src/${name}`, ROOT), "utf8")
      .split("\n")
      .filter((line) => !line.trimStart().startsWith("//"))
      .join("\n");
    for (const what of ["gasho_gpui::", "gasho_gpui_core", "Root", "Live", "AppStore", "ClientToHub", "CommandResult"]) {
      assert.ok(!new RegExp(`\\b${what}`).test(code), `crates/ui-kit/src/${name} names ${what}`);
    }
  }
});

// 4rtofl/Gasho.GPUI#1002: a list is given its rows and the one highlighted, and tells the app of the keys and presses:
// the state machine that moves the highlight stays in gasho-gpui-core.
test("gasho-gpui-ui-kit draws the lists picked from with nothing of the screens", () => {
  const code = readFileSync(new URL("crates/ui-kit/src/selectable_list.rs", ROOT), "utf8")
    .split("\n")
    .filter((line) => !line.trimStart().startsWith("//"))
    .join("\n");
  for (const what of ["gasho_gpui::", "gasho_gpui_core", "Root", "Live", "AppStore", "ClientToHub", "CommandResult"]) {
    assert.ok(!new RegExp(`\\b${what}`).test(code), `crates/ui-kit/src/selectable_list.rs names ${what}`);
  }
});

// 4rtofl/Gasho.GPUI#1003: the notices are given what they say, and tell the app of the presses and the pointer: when each
// goes (NoticeQueue) stays in gasho-gpui-core.
test("gasho-gpui-ui-kit draws the notices with nothing of the screens", () => {
  for (const name of ["toast.rs", "inline_notice.rs"]) {
    const code = readFileSync(new URL(`crates/ui-kit/src/${name}`, ROOT), "utf8")
      .split("\n")
      .filter((line) => !line.trimStart().startsWith("//"))
      .join("\n");
    for (const what of ["gasho_gpui::", "gasho_gpui_core", "Root", "Live", "AppStore", "ClientToHub", "CommandResult"]) {
      assert.ok(!new RegExp(`\\b${what}`).test(code), `crates/ui-kit/src/${name} names ${what}`);
    }
  }
});

// Its feature test-support keeps what the tests read of what was drawn, and gives each thread colors of its own.
test("no build of the app has gasho-gpui-ui-kit's test-support", () => {
  for (const features of [[], ["--features", "canary"]]) {
    const tree = (edges: string) =>
      execFileSync("cargo", ["tree", "--locked", "-p", "gasho-gpui", "-e", edges, "--prefix", "none", "-f", "{p} [{f}]", ...features], { cwd: ROOT, encoding: "utf8" })
        .split("\n")
        .filter((line) => line.startsWith("gasho-gpui-ui-kit "));
    const app = tree("normal");
    assert.ok(app.length > 0);
    for (const line of app) assert.ok(!line.includes("test-support"), line);
    assert.ok(tree("normal,dev").some((line) => line.includes("test-support")), "the app's tests have it");
  }
});

// 4rtofl/Gasho.Epic#2028: gasho-gpui-protocol (crates/protocol) is below gasho-gpui-core, and knows no screen.
test("gasho-gpui-protocol has nothing of gasho-gpui-core, the screens' crates and GPUI", () => {
  for (const features of [[], ["--features", "canary"]]) {
    assert.ok(linked(features, "gasho-gpui-core").has("gasho-gpui-protocol"));
    const protocol = linked(features, "gasho-gpui-protocol", true);
    for (const name of ["gasho-gpui", "gasho-gpui-core", "gasho-gpui-primitives", "gasho-gpui-ui-kit", "gasho-gpui-test-support", "gpui", "gpui_platform", "egpui"]) {
      assert.ok(!protocol.has(name), `gasho-gpui-protocol has ${name}`);
    }
  }
});

// What gasho-gpui-protocol has of Gasho Canary's alone is built by its own feature canary, which gasho-gpui-core passes on.
test("gasho-gpui-protocol is Gasho Canary's in Gasho Canary alone, from gasho-gpui and from gasho-gpui-core", () => {
  for (const root of ["gasho-gpui", "gasho-gpui-core"]) {
    const features = (args: string[]) =>
      execFileSync("cargo", ["tree", "--locked", "-p", root, "-e", "normal", "--prefix", "none", "-f", "{p} [{f}]", ...args], { cwd: ROOT, encoding: "utf8" })
        .split("\n")
        .filter((line) => line.startsWith("gasho-gpui-protocol "))
        .map((line) => /\[(.*)\]/.exec(line)?.[1]);
    assert.deepEqual(new Set(features([])), new Set([""]), root);
    assert.deepEqual(new Set(features(["--features", "canary"])), new Set(["canary"]), root);
  }
});
