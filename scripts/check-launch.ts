// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Starts gasho-gpui as a person would, paired with a gasho-hub of its own (a stand-in on 127.0.0.1 that answers what
// gasho-gpui asks as it connects: /api/health, /api/me and the WebSocket /ws/client), and checks that it connects,
// opens its window (on macOS, and on Linux with X11) and keeps running. CI's darwin-arm64 runs it on the program it
// signed with the hardened runtime (4rtofl/Gasho.Epic#1161), unpacked from its archive, and on Gasho Canary.app's, from
// its zip: what is released starts under the hardened runtime with the two entitlements it has (allow-jit and
// allow-unsigned-executable-memory, for the app parts of plugin API 2: scripts/gasho-gpui.entitlements). CI's launch
// runs it on the program built for linux-x64, on Ubuntu 22.04 and 24.04, in Xvfb (4rtofl/Gasho.GPUI#775).
//
// gasho-gpui reads the file GASHO_GPUI_CONFIG names (crates/core/src/config.rs): one with the stand-in's URL and a device it knows
// is written for the run, and removed afterwards. The window is looked for with CoreGraphics' list of the windows on
// screen (a small Swift program built for the run), by the program's process, or in X11's tree of windows (xwininfo), by
// its WM_CLASS.
//
//   node scripts/check-launch.ts <program>
import { type ChildProcess, execFileSync, spawn } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import type net from "node:net";
import os from "node:os";
import path from "node:path";

/** What gasho-gpui asks gasho-hub as it connects with a saved device (crates/core/src/session.rs, crates/core/src/ws.rs), in its order. */
export const CONNECTS = ["GET /api/health", "GET /api/me", "GET /ws/client"] as const;

/** RFC 6455's GUID, which the accept of a handshake is made with. */
const WS_GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

/** The Sec-WebSocket-Accept of a handshake whose Sec-WebSocket-Key is key. */
export function wsAccept(key: string): string {
  return crypto.createHash("sha1").update(key + WS_GUID).digest("base64");
}

export interface FakeHub {
  url: string;
  /** What was asked, as "<method> <path>", in its order. */
  routes: string[];
  close(): Promise<void>;
}

/** A stand-in for gasho-hub on 127.0.0.1 that knows device: its health, the device's /api/me and /ws/client, which it
 * opens and keeps open, sending nothing. */
export function startFakeHub(device: { deviceId: string; token: string }): Promise<FakeHub> {
  const routes: string[] = [];
  const sockets = new Set<net.Socket>();
  const known = (req: http.IncomingMessage) => (req.headers.cookie ?? "").split(";").some((c) => c.trim() === `gasho_device=${device.deviceId}.${device.token}`);
  const pathOf = (req: http.IncomingMessage) => new URL(req.url ?? "/", "http://127.0.0.1").pathname;
  const server = http.createServer((req, res) => {
    const p = pathOf(req);
    routes.push(`${req.method} ${p}`);
    const json = (status: number, body: unknown) => {
      res.writeHead(status, { "content-type": "application/json" });
      res.end(JSON.stringify(body));
    };
    if (p === "/api/health") return json(200, { ok: true, version: "check-launch", protocol: 1 });
    if (p === "/api/me") return known(req) ? json(200, { id: device.deviceId, name: "check-launch" }) : json(401, { error: "unauthorized" });
    json(404, { error: "not found" });
  });
  server.on("connection", (s: net.Socket) => {
    sockets.add(s);
    s.on("close", () => sockets.delete(s));
  });
  server.on("upgrade", (req: http.IncomingMessage, socket: net.Socket) => {
    const p = pathOf(req);
    routes.push(`${req.method} ${p}`);
    socket.on("error", () => {});
    const key = req.headers["sec-websocket-key"];
    if (p !== "/ws/client" || !known(req) || typeof key !== "string") {
      socket.end("HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
      return;
    }
    socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${wsAccept(key)}\r\n\r\n`);
    // What it sends is read and left: the window is drawn without the hub's snapshot.
    socket.on("data", () => {});
  });
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address() as net.AddressInfo;
      resolve({
        url: `http://127.0.0.1:${port}`,
        routes,
        close: () =>
          new Promise<void>((done) => {
            for (const s of sockets) s.destroy();
            server.close(() => done());
          }),
      });
    });
  });
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** A Swift program that says how many windows of the process (its pid, the argument) are on screen, in the normal
 * layer: CoreGraphics' list tells the owner and the layer of each without the right to record the screen. */
const WINDOWS_SWIFT = `import CoreGraphics
let pid = Int32(CommandLine.arguments[1])!
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
print(list.filter { ($0[kCGWindowOwnerPID as String] as? Int32) == pid && ($0[kCGWindowLayer as String] as? Int) == 0 }.count)
`;

/** The ids of gasho-gpui's windows (Gasho's and Gasho Canary's) in what `xwininfo -root -tree` printed, by the WM_CLASS
 * crates/core/src/edition.rs gives them (APP_ID). */
export function windowIds(tree: string): string[] {
  return [...tree.matchAll(/^\s*(0x[0-9a-f]+) .*: \("gasho-gpui(?:-canary)?" "[^"]*"\) /gm)].map((m) => m[1]);
}

/** Says how many windows of the process are on screen; what it needs is made in `tmp`. */
function windowCounter(tmp: string): (pid: number) => number {
  if (process.platform === "linux") {
    const xwininfo = (...args: string[]) => execFileSync("xwininfo", args, { encoding: "utf8" });
    return () => windowIds(xwininfo("-root", "-tree")).filter((id) => xwininfo("-id", id).includes("Map State: IsViewable")).length;
  }
  const lister = path.join(tmp, "windows");
  fs.writeFileSync(`${lister}.swift`, WINDOWS_SWIFT);
  execFileSync("swiftc", ["-O", "-o", lister, `${lister}.swift`], { stdio: "inherit" });
  return (pid) => Number(execFileSync(lister, [String(pid)], { encoding: "utf8" }).trim());
}

/** Whether a window can be looked for here: on macOS, and on Linux with an X11 display. */
const SEES_WINDOWS = process.platform === "darwin" || (process.platform === "linux" && !!process.env.DISPLAY);

export interface LaunchOptions {
  /** How long it may take to connect, and then to open its window. */
  timeoutMs?: number;
  /** How long it must keep running once it connected and opened its window. */
  settleMs?: number;
  /** Whether its window is looked for (by default, where it can be). */
  window?: boolean;
  /** Done while it runs, once it connected and opened its window, with its process's id. What it throws is a problem. */
  during?: (pid: number) => void;
}

export interface LaunchResult {
  problems: string[];
  routes: string[];
  /** Whether the program is no longer running (it is ended once checked). */
  ended: boolean;
  /** What it printed. */
  output: string;
}

/** Starts program paired with a stand-in gasho-hub and checks it as the top of this file says. */
export async function launch(program: string, opts: LaunchOptions = {}): Promise<LaunchResult> {
  const timeoutMs = opts.timeoutMs ?? 90_000;
  const settleMs = opts.settleMs ?? 5_000;
  const window = opts.window ?? SEES_WINDOWS;
  const device = { deviceId: "check-launch", token: crypto.randomBytes(16).toString("hex"), name: "check-launch" };
  const hub = await startFakeHub(device);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-gpui-launch-"));
  const problems: string[] = [];
  let output = "";
  let child: ChildProcess | undefined;
  let closed: string | undefined;
  let whenClosed: Promise<void> = Promise.resolve();
  try {
    const config = path.join(tmp, "gpui.json");
    fs.writeFileSync(config, JSON.stringify({ server: hub.url, ...device }), { mode: 0o600 });
    child = spawn(program, [], { env: { ...process.env, GASHO_GPUI_CONFIG: config }, stdio: ["ignore", "pipe", "pipe"] });
    child.stdout?.on("data", (d) => (output += d));
    child.stderr?.on("data", (d) => (output += d));
    whenClosed = new Promise<void>((resolve) => {
      child!.on("error", (e) => {
        output += `${e.message}\n`;
        closed ??= "it could not be started";
        resolve();
      });
      child!.on("close", (code, signal) => {
        closed ??= code === null ? `signal ${signal}` : `code ${code}`;
        resolve();
      });
    });
    const missing = () => CONNECTS.filter((r) => !hub.routes.includes(r));
    const deadline = Date.now() + timeoutMs;
    while (missing().length > 0 && closed === undefined && Date.now() < deadline) await sleep(100);
    if (closed !== undefined && missing().length > 0) {
      problems.push(`it ended (${closed}) before it connected: it asked the hub for ${hub.routes.length > 0 ? hub.routes.join(", ") : "nothing"}\n${output}`);
    } else if (missing().length > 0) {
      problems.push(`it did not ask the hub for ${missing().join(", ")} in ${timeoutMs / 1000} s`);
    } else {
      if (window && closed === undefined) {
        const count = windowCounter(tmp);
        const windowDeadline = Math.max(deadline, Date.now() + 30_000);
        let windows = 0;
        while (closed === undefined && Date.now() < windowDeadline) {
          windows = count(child.pid!);
          if (windows > 0) break;
          await sleep(500);
        }
        if (windows > 0) console.log(`check-launch: it has ${windows} window${windows === 1 ? "" : "s"} on screen`);
        else if (closed === undefined) problems.push("it opened no window on screen");
      }
      const settled = Date.now() + settleMs;
      while (closed === undefined && Date.now() < settled) await sleep(100);
      if (closed !== undefined) problems.push(`it ended (${closed}) after it connected\n${output}`);
      else opts.during?.(child.pid!);
    }
  } catch (e) {
    problems.push((e as Error).message);
  } finally {
    if (child && closed === undefined) {
      child.kill("SIGTERM");
      await Promise.race([whenClosed, sleep(3_000)]);
      if (closed === undefined) {
        child.kill("SIGKILL");
        await whenClosed;
      }
    }
    await hub.close();
    fs.rmSync(tmp, { recursive: true, force: true });
  }
  return { problems, routes: [...hub.routes], ended: closed !== undefined, output };
}

if (import.meta.main) {
  const args = process.argv.slice(2);
  if (args.length !== 1) {
    console.error("usage: node scripts/check-launch.ts <program>");
    process.exit(2);
  }
  const result = await launch(path.resolve(args[0]));
  console.log(`check-launch: it asked the hub for ${result.routes.join(", ") || "nothing"}`);
  if (result.output) console.log(`check-launch: what it printed:\n${result.output}`);
  if (result.problems.length > 0) {
    for (const p of result.problems) console.error(`✗ ${p}`);
    process.exit(1);
  }
  console.log(`✓ ${args[0]} connected to the hub${SEES_WINDOWS ? ", opened its window" : ""} and kept running`);
}
