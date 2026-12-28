// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What the web's Gasho Canary is checked with (check-web.ts), of Node.js alone: a stand-in for gasho-hub that registers a
// device, tells a list of sessions and keeps what was sent to it, and the HTTP and the WebSocket of a page's gashoHost
// (docs/web-host.md), which Gasho.iOS's app has in Swift.
import crypto from "node:crypto";
import http from "node:http";
import type net from "node:net";
import { wsAccept } from "./check-launch.ts";

export type Header = [name: string, value: string];
export interface HttpRequest {
  method: string;
  url: string;
  headers: Header[];
  body: Uint8Array | null;
  redirects: "follow" | "manual";
  connectTimeoutMs: number;
  timeoutMs: number | null;
  maxBytes: number;
}
export interface HttpResponse {
  status: number;
  headers: Header[];
  body: Uint8Array;
}
export interface SocketRequest {
  url: string;
  headers: Header[];
  connectTimeoutMs: number;
}
export type SocketEvent =
  | { type: "open" }
  | { type: "text"; data: string }
  | { type: "close"; code: number; reason: string }
  | { type: "failed"; status: number | null; message: string };
export interface HostSocket {
  send(text: string): void;
  close(): void;
}

const TEXT = 1;
const CLOSE = 8;
const PING = 9;
const PONG = 10;

/** A WebSocket frame (RFC 6455), masked as a client's are. */
export function frame(opcode: number, payload: Buffer, masked: boolean): Buffer {
  const n = payload.length;
  const length = n < 126 ? Buffer.from([n]) : n < 1 << 16 ? Buffer.from([126, n >> 8, n & 0xff]) : Buffer.alloc(9);
  if (n >= 1 << 16) {
    length[0] = 127;
    length.writeBigUInt64BE(BigInt(n), 1);
  }
  if (!masked) return Buffer.concat([Buffer.from([0x80 | opcode]), length, payload]);
  length[0] |= 0x80;
  const mask = crypto.randomBytes(4);
  return Buffer.concat([Buffer.from([0x80 | opcode]), length, mask, payload.map((b, i) => b ^ mask[i % 4])]);
}

function closeFrame(code: number, reason: string, masked: boolean): Buffer {
  const payload = Buffer.alloc(2 + Buffer.byteLength(reason));
  payload.writeUInt16BE(code, 0);
  payload.write(reason, 2);
  return frame(CLOSE, payload, masked);
}

/** Reads the frames of a socket's bytes, and calls `on` with each whole message. */
export function frameReader(on: (opcode: number, payload: Buffer) => void): (bytes: Buffer) => void {
  let rest: Buffer = Buffer.alloc(0);
  let parts: Buffer[] = [];
  let kind = TEXT;
  return (bytes) => {
    rest = Buffer.concat([rest, bytes]);
    for (;;) {
      if (rest.length < 2) return;
      const opcode = rest[0] & 0x0f;
      const masked = (rest[1] & 0x80) !== 0;
      let length = rest[1] & 0x7f;
      let at = 2;
      if (length === 126) {
        if (rest.length < 4) return;
        length = rest.readUInt16BE(2);
        at = 4;
      } else if (length === 127) {
        if (rest.length < 10) return;
        length = Number(rest.readBigUInt64BE(2));
        at = 10;
      }
      const mask = masked ? rest.subarray(at, at + 4) : undefined;
      if (masked) at += 4;
      if (rest.length < at + length) return;
      const payload = Buffer.from(rest.subarray(at, at + length));
      if (mask) for (let i = 0; i < length; i++) payload[i] ^= mask[i % 4];
      const last = (rest[0] & 0x80) !== 0;
      rest = rest.subarray(at + length);
      if (opcode >= CLOSE) {
        on(opcode, payload);
        continue;
      }
      if (opcode !== 0) kind = opcode;
      parts.push(payload);
      if (!last) continue;
      on(kind, Buffer.concat(parts));
      parts = [];
    }
  };
}

export interface Device {
  deviceId: string;
  token: string;
  name: string;
}

export interface WebHub {
  url: string;
  /** What was asked, as "<method> <path>", in its order, with when. */
  asked: { route: string; at: number; body: string }[];
  /** The messages the app sent on each connection of /ws/client. */
  connections: Record<string, unknown>[][];
  /** Whether /ws/client refuses the device, with 401. */
  refuses: boolean;
  /** Whether /ws/client is cut before it opens, as while the server cannot be reached. */
  down: boolean;
  /** Sends a message on the connections open now. */
  tell(message: unknown): void;
  /** Ends the connections open now: with a close code, or cut with none. */
  end(code?: number): void;
  close(): Promise<void>;
}

/** A stand-in for gasho-hub on 127.0.0.1. `code` registers `device`, which it then knows; `snapshot` is what it sends on
 * /ws/client as it opens, as it is by then, and `answer` what it sends for a message. */
export function startWebHub(opts: {
  device: Device;
  code: string;
  snapshot: unknown;
  answer?: (message: Record<string, unknown>) => unknown;
}): Promise<WebHub> {
  const { device, code, snapshot } = opts;
  const all = new Set<net.Socket>();
  const open = new Set<net.Socket>();
  const known = (req: http.IncomingMessage) =>
    (req.headers.cookie ?? "").split(";").some((c) => c.trim() === `gasho_device=${device.deviceId}.${device.token}`);
  const pathOf = (req: http.IncomingMessage) => new URL(req.url ?? "/", "http://127.0.0.1").pathname;
  const hub: WebHub = {
    url: "",
    asked: [],
    connections: [],
    refuses: false,
    down: false,
    tell(message) {
      for (const s of open) s.write(frame(TEXT, Buffer.from(JSON.stringify(message)), false));
    },
    end(closeCode) {
      for (const s of open) {
        if (closeCode === undefined) s.destroy();
        else s.end(closeFrame(closeCode, "", false));
      }
      open.clear();
    },
    close: () =>
      new Promise<void>((done) => {
        for (const s of all) s.destroy();
        server.close(() => done());
      }),
  };
  const server = http.createServer((req, res) => {
    const chunks: Buffer[] = [];
    req.on("data", (c: Buffer) => chunks.push(c));
    req.on("end", () => {
      const p = pathOf(req);
      const body = Buffer.concat(chunks).toString();
      hub.asked.push({ route: `${req.method} ${p}`, at: Date.now(), body });
      const json = (status: number, answer: unknown, headers: Record<string, string> = {}) => {
        res.writeHead(status, { "content-type": "application/json", ...headers });
        res.end(JSON.stringify(answer));
      };
      if (p === "/api/health") return json(200, { ok: true, version: "check-web", protocol: 1 });
      if (p === "/api/pair" && req.method === "POST") {
        const asked = JSON.parse(body) as { code?: string; name?: string };
        if (asked.code !== code) return json(400, { error: "the code is wrong, used or expired" });
        device.name = asked.name ?? "";
        return json(201, { id: device.deviceId, name: device.name }, {
          "set-cookie": `gasho_device=${device.deviceId}.${device.token}; Path=/; HttpOnly; SameSite=Lax`,
        });
      }
      if (!known(req)) return json(401, { error: "unauthorized" });
      if (p === "/api/me") return json(200, { id: device.deviceId, name: device.name });
      json(404, { error: "not found" });
    });
  });
  server.on("connection", (s: net.Socket) => {
    all.add(s);
    s.on("close", () => {
      all.delete(s);
      open.delete(s);
    });
  });
  server.on("upgrade", (req: http.IncomingMessage, socket: net.Socket) => {
    const p = pathOf(req);
    hub.asked.push({ route: `${req.method} ${p}`, at: Date.now(), body: "" });
    socket.on("error", () => {});
    if (hub.down) return void socket.destroy();
    const key = req.headers["sec-websocket-key"];
    if (hub.refuses || p !== "/ws/client" || !known(req) || typeof key !== "string") {
      socket.end("HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
      return;
    }
    socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${wsAccept(key)}\r\n\r\n`);
    const messages: Record<string, unknown>[] = [];
    hub.connections.push(messages);
    open.add(socket);
    const send = (message: unknown) => socket.write(frame(TEXT, Buffer.from(JSON.stringify(message)), false));
    socket.on(
      "data",
      frameReader((opcode, payload) => {
        if (opcode === CLOSE) return void socket.end(frame(CLOSE, payload, false));
        if (opcode !== TEXT) return;
        const message = JSON.parse(payload.toString()) as Record<string, unknown>;
        messages.push(message);
        if (message.type === "ping") return send({ type: "pong" });
        const answer = opts.answer?.(message);
        if (answer !== undefined) send(answer);
      }),
    );
    send(snapshot);
  });
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      hub.url = `http://127.0.0.1:${(server.address() as net.AddressInfo).port}`;
      resolve(hub);
    });
  });
}

const headersOf = (headers: Header[]) => {
  const of: Record<string, string[]> = {};
  for (const [name, value] of headers) (of[name] ??= []).push(value);
  return of;
};
const answered = (raw: string[]): Header[] =>
  raw.flatMap((name, i): Header[] => (i % 2 === 0 ? [[name.toLowerCase(), raw[i + 1]]] : []));

/** gashoHost's `http`, for http:// alone. */
export async function hostHttp(request: HttpRequest): Promise<HttpResponse> {
  let { url, method, body, headers } = request;
  const until = request.timeoutMs === null ? undefined : Date.now() + request.timeoutMs;
  for (let step = 0; ; step++) {
    const response = await new Promise<HttpResponse>((resolve, reject) => {
      const req = http.request(url, { method, headers: headersOf(headers), agent: false }, (res) => {
        const chunks: Buffer[] = [];
        let size = 0;
        res.on("data", (c: Buffer) => {
          size += c.length;
          chunks.push(c);
          if (size <= request.maxBytes) return;
          reject(new Error("the body is larger than maxBytes"));
          req.destroy();
        });
        res.on("error", reject);
        res.on("close", () => reject(new Error("the answer was cut")));
        res.on("end", () => resolve({ status: res.statusCode ?? 0, headers: answered(res.rawHeaders), body: Buffer.concat(chunks) }));
      });
      const connect = setTimeout(() => req.destroy(new Error("no connection in time")), request.connectTimeoutMs);
      const total = until === undefined ? undefined : setTimeout(() => req.destroy(new Error("no answer in time")), Math.max(0, until - Date.now()));
      req.on("socket", (s) => (s.connecting ? s.once("connect", () => clearTimeout(connect)) : clearTimeout(connect)));
      req.on("error", reject);
      req.on("close", () => {
        clearTimeout(connect);
        clearTimeout(total);
      });
      req.end(body ?? undefined);
    });
    const location = response.headers.find(([name]) => name === "location")?.[1];
    if (request.redirects === "manual" || ![301, 302, 303, 307, 308].includes(response.status) || location === undefined) return response;
    if (step === 10) throw new Error("too many redirects");
    const next = new URL(location, url);
    if (next.hostname !== new URL(url).hostname) headers = headers.filter(([name]) => name.toLowerCase() !== "cookie");
    if (response.status < 307 && method !== "HEAD") {
      method = "GET";
      body = null;
    }
    url = next.href;
  }
}

/** gashoHost's `webSocket`, for ws:// alone. */
export function hostSocket(request: SocketRequest, on: (event: SocketEvent) => void): HostSocket {
  let closed = false;
  let socket: net.Socket | undefined;
  /** What ends it is told once. */
  const end = (event: SocketEvent) => {
    if (closed) return;
    closed = true;
    clearTimeout(timer);
    on(event);
  };
  const key = crypto.randomBytes(16).toString("base64");
  const req = http.request(request.url.replace(/^ws/, "http"), {
    headers: { ...headersOf(request.headers), connection: "Upgrade", upgrade: "websocket", "sec-websocket-version": "13", "sec-websocket-key": key },
  });
  const timer = setTimeout(() => {
    end({ type: "failed", status: null, message: "no connection in time" });
    req.destroy();
  }, request.connectTimeoutMs);
  req.on("response", (res) => {
    res.resume();
    end({ type: "failed", status: res.statusCode ?? null, message: `HTTP ${res.statusCode}` });
  });
  req.on("error", (e) => end({ type: "failed", status: null, message: e.message }));
  req.on("upgrade", (res, upgraded: net.Socket, head) => {
    if (closed) return void upgraded.destroy();
    if (res.headers["sec-websocket-accept"] !== wsAccept(key)) {
      upgraded.destroy();
      return end({ type: "failed", status: null, message: "a wrong Sec-WebSocket-Accept" });
    }
    clearTimeout(timer);
    socket = upgraded;
    on({ type: "open" });
    const read = frameReader((opcode, payload) => {
      if (closed) return;
      if (opcode === TEXT) on({ type: "text", data: payload.toString() });
      else if (opcode === PING) upgraded.write(frame(PONG, payload, true));
      else if (opcode === CLOSE) {
        upgraded.end(frame(CLOSE, payload, true));
        end({ type: "close", code: payload.length >= 2 ? payload.readUInt16BE(0) : 1005, reason: payload.subarray(2).toString() });
      }
    });
    upgraded.on("data", read);
    upgraded.on("error", () => {});
    upgraded.on("close", () => end({ type: "close", code: 1006, reason: "" }));
    if (head.length > 0) read(head);
  });
  req.end();
  return {
    send(text) {
      if (!closed) socket?.write(frame(TEXT, Buffer.from(text), true));
    },
    close() {
      if (closed) return;
      closed = true;
      clearTimeout(timer);
      if (socket) socket.end(closeFrame(1000, "", true));
      else req.destroy();
    },
  };
}
