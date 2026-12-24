// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// How check-launch.ts starts a program at a gasho-hub of its own and sees it connect, on stand-ins for gasho-gpui
// (Node.js scripts that ask what gasho-gpui asks): node --test scripts/*.test.ts. Its window is not looked
// for here (CI's darwin-arm64 and launch start gasho-gpui itself, on macOS and on Linux).
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, test } from "node:test";
import { CONNECTS, launch, startFakeHub, windowIds, wsAccept } from "./check-launch.ts";

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gpui-launch-"));
after(() => fs.rmSync(dir, { recursive: true, force: true }));

let programs = 0;

/** A stand-in for gasho-gpui: reads the file GASHO_GPUI_CONFIG names, as gasho-gpui does, then runs `body`. */
function program(body: string): string {
  const file = path.join(dir, `program-${programs++}.mjs`);
  fs.writeFileSync(
    file,
    `#!/usr/bin/env node
import crypto from "node:crypto";
import fs from "node:fs";
import http from "node:http";
const config = JSON.parse(fs.readFileSync(process.env.GASHO_GPUI_CONFIG, "utf8"));
const cookie = "gasho_device=" + config.deviceId + "." + config.token;
const get = async (p, headers = {}) => {
  const r = await fetch(config.server + p, { headers });
  if (!r.ok) throw new Error(p + ": " + r.status);
  return r.json();
};
const upgrade = () => new Promise((resolve, reject) => {
  const key = crypto.randomBytes(16).toString("base64");
  const want = crypto.createHash("sha1").update(key + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").digest("base64");
  const req = http.request(config.server + "/ws/client", { headers: { connection: "Upgrade", upgrade: "websocket", "sec-websocket-key": key, "sec-websocket-version": "13", cookie } });
  req.on("upgrade", (res, socket) => (res.headers["sec-websocket-accept"] === want ? resolve(socket) : reject(new Error("a wrong accept"))));
  req.on("response", (res) => reject(new Error("no upgrade: " + res.statusCode)));
  req.on("error", reject);
  req.end();
});
${body}
`,
  );
  fs.chmodSync(file, 0o755);
  return file;
}

const quick = { timeoutMs: 10_000, settleMs: 300, window: false };

test("the accept of a WebSocket's handshake is RFC 6455's", () => {
  assert.equal(wsAccept("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
});

test("the hub answers as gasho-hub to the device of the file it writes, and refuses another", async () => {
  const hub = await startFakeHub({ deviceId: "ci", token: "tok" });
  try {
    const health = await (await fetch(`${hub.url}/api/health`)).json();
    assert.deepEqual(health, { ok: true, version: "check-launch", protocol: 1 });
    assert.equal((await fetch(`${hub.url}/api/me`)).status, 401);
    assert.deepEqual(await (await fetch(`${hub.url}/api/me`, { headers: { cookie: "gasho_device=ci.tok" } })).json(), { id: "ci", name: "check-launch" });
    assert.deepEqual(hub.routes, ["GET /api/health", "GET /api/me", "GET /api/me"]);
  } finally {
    await hub.close();
  }
});

test("a program that connects to the hub as gasho-gpui does and keeps running is taken, and ended afterwards", async () => {
  assert.deepEqual([...CONNECTS], ["GET /api/health", "GET /api/me", "GET /ws/client"]);
  const file = program(`await get("/api/health"); await get("/api/me", { cookie }); await upgrade(); setInterval(() => {}, 1000);`);
  const result = await launch(file, quick);
  assert.deepEqual(result.problems, []);
  assert.deepEqual(result.routes.slice(0, 3), [...CONNECTS]);
  assert.equal(result.ended, true, "the program is ended once it is checked");
});

test("a program that ends before it connects, or that stops after the health, is refused", async () => {
  const ends = await launch(program(`console.error("broken"); process.exit(3);`), quick);
  assert.equal(ends.problems.length, 1);
  assert.match(ends.problems[0], /^it ended \(code 3\) before it connected: it asked the hub for nothing\nbroken\n$/);
  const stops = await launch(program(`await get("/api/health"); setInterval(() => {}, 1000);`), { ...quick, timeoutMs: 1500 });
  assert.deepEqual(stops.problems, ["it did not ask the hub for GET /api/me, GET /ws/client in 1.5 s"]);
});

test("a program that ends right after it connected is refused", async () => {
  const file = program(`await get("/api/health"); await get("/api/me", { cookie }); await upgrade(); setTimeout(() => process.exit(0), 50);`);
  const result = await launch(file, { ...quick, settleMs: 2000 });
  assert.equal(result.problems.length, 1);
  assert.match(result.problems[0], /^it ended \(code 0\) after it connected/);
});

test("gasho-gpui's windows are found in X11's tree by their WM_CLASS, Gasho's and Gasho Canary's", () => {
  const tree = `
xwininfo: Window id: 0x50d (the root window) (has no name)

  Root window id: 0x50d (the root window) (has no name)
  Parent window id: 0x0 (none)
     3 children:
     0x200001 "Gasho Canary": ("gasho-gpui-canary" "gasho-gpui-canary")  1280x800+162+100  +162+100
     0x400002 "Gasho": ("gasho-gpui" "gasho-gpui")  1280x800+0+0  +0+0
     0x600003 "gasho-gpui": ("xterm" "XTerm")  10x10+0+0  +0+0
`;
  assert.deepEqual(windowIds(tree), ["0x200001", "0x400002"]);
});
