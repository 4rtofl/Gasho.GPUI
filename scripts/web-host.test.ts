// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The stand-ins check-web.ts checks the web's Gasho Canary with, against each other: node --test scripts/*.test.ts
import assert from "node:assert/strict";
import http from "node:http";
import type net from "node:net";
import { after, test } from "node:test";
import { type Header, type HttpRequest, type SocketEvent, frame, frameReader, hostHttp, hostSocket, startWebHub } from "./web-host.ts";

const device = { deviceId: "d1", token: "tok", name: "" };
const hub = await startWebHub({
  device,
  code: "ABCD-2345",
  snapshot: { type: "snapshot", machines: [] },
  answer: (m) => (m.type === "echo" ? m : undefined),
});
after(() => hub.close());
const cookie: Header = ["cookie", "gasho_device=d1.tok"];
const ask = (url: string, more: Partial<HttpRequest> = {}) =>
  hostHttp({ method: "GET", url, headers: [], body: null, redirects: "manual", connectTimeoutMs: 2000, timeoutMs: 5000, maxBytes: 1 << 20, ...more });

/** The events of a socket, each waited for in turn. */
function events(url: string, headers: Header[]) {
  const got: SocketEvent[] = [];
  let wake = () => {};
  const socket = hostSocket({ url, headers, connectTimeoutMs: 2000 }, (e) => {
    got.push(e);
    wake();
  });
  const next = async () => {
    while (got.length === 0) await new Promise<void>((r) => (wake = r));
    return got.shift()!;
  };
  return { socket, next };
}

test("a frame is read back whole, of any length, masked or not, and in pieces", () => {
  for (const length of [0, 125, 126, 65535, 65536]) {
    for (const masked of [true, false]) {
      const got: [number, string][] = [];
      const read = frameReader((opcode, payload) => got.push([opcode, payload.toString()]));
      const bytes = Buffer.concat([frame(1, Buffer.from("a".repeat(length)), masked), frame(9, Buffer.from("p"), masked)]);
      for (let at = 0; at < bytes.length; at += 1000) read(bytes.subarray(at, at + 1000));
      assert.deepEqual(got, [[1, "a".repeat(length)], [9, "p"]]);
    }
  }
});

test("the hub registers a device by its code alone, and knows it by its cookie", async () => {
  const json: Header[] = [["content-type", "application/json"]];
  const pair = (code: string) =>
    ask(`${hub.url}/api/pair`, { method: "POST", headers: json, body: Buffer.from(JSON.stringify({ kind: "browser", name: "iPhone", code })) });
  assert.equal((await pair("AAAA-2222")).status, 400);
  const paired = await pair("ABCD-2345");
  assert.equal(paired.status, 201);
  assert.match(paired.headers.find(([n]) => n === "set-cookie")?.[1] ?? "", /^gasho_device=d1\.tok;/);
  assert.equal((await ask(`${hub.url}/api/me`)).status, 401);
  const me = await ask(`${hub.url}/api/me`, { headers: [cookie] });
  assert.deepEqual(JSON.parse(Buffer.from(me.body).toString()), { id: "d1", name: "iPhone" });
});

test("a socket opens, tells the snapshot, sends, and says how it was closed or cut", async () => {
  const url = `${hub.url.replace("http", "ws")}/ws/client`;
  const { socket, next } = events(url, [cookie]);
  assert.deepEqual(await next(), { type: "open" });
  assert.deepEqual(await next(), { type: "text", data: '{"type":"snapshot","machines":[]}' });
  socket.send('{"type":"echo","n":1}');
  assert.deepEqual(await next(), { type: "text", data: '{"type":"echo","n":1}' });
  assert.deepEqual(hub.connections.at(-1), [{ type: "echo", n: 1 }]);
  hub.end(4401);
  assert.deepEqual(await next(), { type: "close", code: 4401, reason: "" });

  const cut = events(url, [cookie]);
  await cut.next();
  await cut.next();
  hub.end();
  assert.deepEqual(await cut.next(), { type: "close", code: 1006, reason: "" });

  assert.deepEqual(await events(url, []).next(), { type: "failed", status: 401, message: "HTTP 401" });
});

test("a redirect is followed when asked, without the cookie on another host, and a large body refused", async (t) => {
  const seen: string[] = [];
  const server = http.createServer((req, res) => {
    seen.push(`${req.headers.host?.split(":")[0]} ${req.headers.cookie ?? "-"}`);
    if (req.url === "/a") res.writeHead(302, { location: `http://localhost:${port}/b` }).end();
    else res.end("0123456789");
  });
  t.after(() => {
    server.closeAllConnections();
    server.close();
  });
  await new Promise<void>((r) => server.listen(0, "127.0.0.1", r));
  const port = (server.address() as net.AddressInfo).port;
  const url = `http://127.0.0.1:${port}/a`;
  assert.equal((await ask(url, { headers: [cookie] })).status, 302);
  const followed = await ask(url, { headers: [cookie], redirects: "follow" });
  assert.equal(Buffer.from(followed.body).toString(), "0123456789");
  assert.deepEqual(seen.slice(-2), [`127.0.0.1 ${cookie[1]}`, "localhost -"]);
  await assert.rejects(ask(`http://127.0.0.1:${port}/b`, { maxBytes: 5 }), /maxBytes/);
});
