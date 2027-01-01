// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Opens the web's Gasho Canary (web.ts) in Chromium at the size of an iPhone, with a gashoHost of Node.js's and a
// stand-in for gasho-hub (web-host.ts), and checks what 4rtofl/Gasho.GPUI#828 says of it: it registers, connects, tells
// the list of sessions, connects again after a cut and not once its token is refused, and starts only with a gashoHost
// it knows; for 4rtofl/Gasho.GPUI#846, that it draws the view of a plugin's daemon part; and, for
// 4rtofl/Gasho.GPUI#868, that its notifications show while the page is not seen, and that the page is asked to allow
// them as they are turned on, and as the app opens with them on; and, for 4rtofl/Gasho.GPUI#687, that it is in the
// browser's language. It is worked with the keyboard, taps and the mouse, as a person would. What each check showed is
// kept as a picture.
//
//   node scripts/check-web.ts [--web dist/web] [--out dist/web-shots] [--size 402x874] [--scale 1] [--only pair,sessions]
//
// It needs playwright-core and a Chromium, which PLAYWRIGHT_CORE (the package's folder; else node_modules') and CHROMIUM
// (the program; else Playwright's own) name.
import assert from "node:assert/strict";
import fs from "node:fs";
import http from "node:http";
import { createRequire } from "node:module";
import type net from "node:net";
import path from "node:path";
import { parseArgs } from "node:util";
import { type HostSocket, type HttpRequest, type SocketEvent, type SocketRequest, type WebHub, hostHttp, hostSocket, startWebHub } from "./web-host.ts";

const ROOT = path.resolve(import.meta.dirname, "..");
const { values: args } = parseArgs({
  options: {
    web: { type: "string", default: path.join(ROOT, "dist", "web") },
    out: { type: "string", default: path.join(ROOT, "dist", "web-shots") },
    size: { type: "string", default: "402x874" },
    scale: { type: "string", default: "1" },
    only: { type: "string" },
  },
});
const [width, height] = args.size.split("x").map(Number);
assert.ok(width > 0 && height > 0, "--size is <width>x<height>");

/** The software renderer: a runner has no GPU. */
const CHROMIUM_ARGS = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"];
const CODE = "ABCD-2345";
const NOW = Date.now();

const PAGE = `<!DOCTYPE html>
<html lang="ja"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover">
<style>html, body { margin: 0; height: 100%; overflow: hidden; background: #000 }</style></head>
<body><script type="module">
import init from "./gasho-gpui.js";
init({ module_or_path: "./gasho-gpui_bg.wasm" }).catch((e) => gashoPageError(String(e)));
</script></body></html>`;

const session = (id: string, title: string, status: string, minutes: number) => ({
  sessionId: id,
  cwd: "/home/a/web",
  title,
  status,
  managed: true,
  gitBranch: "main",
  rcMode: "none",
  prLinks: [],
  lastActivityAt: NOW - minutes * 60_000,
  startedAt: NOW - 3_600_000,
});
const SNAPSHOT = {
  type: "snapshot",
  machines: [
    {
      id: "m1",
      name: "desk",
      connected: true,
      lastSeen: NOW,
      daemonVersion: "0.9.0",
      sessions: [session("s1", "ビルドを直す", "busy", 1), session("s2", "一覧を並べ替える", "idle", 20), session("s3", "試験を足す", "idle", 90)],
    },
  ],
  notifications: [],
  events: [],
  heartbeat: true,
};
const ENTRIES = [
  { uuid: "u1", ts: new Date(NOW - 120_000).toISOString(), role: "user", blocks: [{ type: "text", text: "ビルドが落ちています。直してください。" }] },
  { uuid: "a1", ts: new Date(NOW - 60_000).toISOString(), role: "assistant", blocks: [{ type: "text", text: "原因は `Cargo.lock` の版の違いでした。\n\n- 版を合わせました\n- CI を流し直しています\n\n記号：✻ ✕ ✔ ❯ ➜ ⠋ ⠙ ✅\n\n한국어로 답합니다\n\n这里发现错误，请检查" }] },
];

/** The cards the checks open (G2RUSL, 4rtofl/Gasho.Epic#1460), by name: openedCard() opens one. On `paper`, whose ground
 * nothing else of the page has: cardOf() finds a card by it. */
const CARDS = {
  sound: `state on = false
<Card title="音" theme="paper">
  <Sound bind={on} label="鳴らす" loop><Note pitch={440} length={1} /></Sound>
</Card>`,
};

/** What the page told its gashoHost. */
interface Told {
  ready: number;
  failed: string[];
  saved: Record<string, unknown>[];
  badge: number[];
  /** The ids of the notifications it was to show. */
  notices: string[];
  /** How many times it was asked to allow the notifications. */
  allows: number;
  /** What the page threw. */
  broken: string[];
  /** What the page's console said. */
  console: string[];
}

// Playwright's types are not here: only what this file uses of them.
interface Page {
  exposeFunction(name: string, f: (...args: never[]) => unknown): Promise<void>;
  addInitScript(script: string): Promise<void>;
  goto(url: string): Promise<unknown>;
  evaluate(script: string): Promise<unknown>;
  screenshot(options: { path?: string }): Promise<Buffer>;
  waitForTimeout(ms: number): Promise<void>;
  on(event: string, f: (e: never) => void): void;
  keyboard: { press(key: string): Promise<void>; type(text: string, options?: { delay?: number }): Promise<void> };
  touchscreen: { tap(x: number, y: number): Promise<void> };
  mouse: {
    move(x: number, y: number, options?: { steps?: number }): Promise<void>;
    down(): Promise<void>;
    up(): Promise<void>;
    click(x: number, y: number): Promise<void>;
  };
  close(): Promise<void>;
}

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT_CORE ?? "playwright-core");

const files = http.createServer((req, res) => {
  const name = new URL(req.url ?? "/", "http://x").pathname.slice(1);
  if (name === "") return void res.writeHead(200, { "content-type": "text/html" }).end(PAGE);
  if (name !== "gasho-gpui.js" && name !== "gasho-gpui_bg.wasm") return void res.writeHead(404).end();
  res.writeHead(200, { "content-type": name.endsWith(".js") ? "text/javascript" : "application/wasm" });
  fs.createReadStream(path.join(args.web, name)).pipe(res);
});
await new Promise<void>((r) => files.listen(0, "127.0.0.1", r));
const pageUrl = `http://127.0.0.1:${(files.address() as net.AddressInfo).port}/`;
const browser = await chromium.launch({ executablePath: process.env.CHROMIUM, args: CHROMIUM_ARGS });
fs.mkdirSync(args.out, { recursive: true });

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
/** Waits for `ok`, and no longer once the page of `told` says that the app did not load, or stopped. */
async function until(told: Told, what: string, ok: () => boolean, ms = 30_000): Promise<void> {
  const end = Date.now() + ms;
  while (!ok()) {
    assert.deepEqual(told.broken, [], `not: ${what}`);
    assert.ok(Date.now() < end, `not in ${ms / 1000} s: ${what}`);
    await sleep(50);
  }
}

interface Opened {
  page: Page;
  told: Told;
}
/** What a check opened, for what it shows and says once it ends: the checks run at the same time. */
type Of = (opened: Opened) => void;

/** Opens the page in a browser set to `locale`, with a gashoHost of this version that kept `config`. */
async function open(of: Of, config: unknown, { version = 1, locale = "ja-JP" } = {}): Promise<Opened> {
  const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: Number(args.scale), isMobile: true, hasTouch: true, locale });
  const page = (await context.newPage()) as Page;
  const told: Told = { ready: 0, failed: [], saved: [], badge: [], notices: [], allows: 0, broken: [], console: [] };
  const sockets = new Map<number, HostSocket>();
  let telling = Promise.resolve<unknown>(undefined);
  const expose = (name: string, f: (...a: never[]) => unknown) => page.exposeFunction(name, f);
  await expose("gashoPageError", (text: string) => void told.broken.push(text));
  await expose("gashoReady", () => void told.ready++);
  await expose("gashoFailed", (why: string) => void told.failed.push(why));
  await expose("gashoSave", (json: string) => void told.saved.push(JSON.parse(json)));
  await expose("gashoBadge", (n: number) => void told.badge.push(n));
  await expose("gashoNotify", (id: string) => void told.notices.push(id));
  await expose("gashoAllow", () => void told.allows++);
  await expose("gashoHttp", async (request: Omit<HttpRequest, "body"> & { body: number[] | null }) => {
    const { status, headers, body } = await hostHttp({ ...request, body: request.body && Uint8Array.from(request.body) });
    return { status, headers, body: [...body] };
  });
  await expose("gashoOpen", (id: number, request: SocketRequest) => {
    const tell = (event: SocketEvent) => {
      telling = telling.then(() => page.evaluate(`gashoSocketEvent(${id}, ${JSON.stringify(event)})`)).catch(() => {});
    };
    sockets.set(id, hostSocket(request, tell));
  });
  await expose("gashoSend", (id: number, text: string) => sockets.get(id)?.send(text));
  await expose("gashoClose", (id: number) => sockets.get(id)?.close());
  await page.addInitScript(`{
    const sockets = new Map();
    let next = 0;
    globalThis.gashoSocketEvent = (id, event) => sockets.get(id)?.(event);
    globalThis.gashoHost = {
      version: ${JSON.stringify(version)},
      deviceName: "iPhone",
      config: () => ${JSON.stringify(config === null ? null : JSON.stringify(config))},
      saveConfig: (json) => gashoSave(json),
      http: async (request) => {
        const answer = await gashoHttp({ ...request, body: request.body && [...request.body] });
        return { ...answer, body: new Uint8Array(answer.body) };
      },
      webSocket: (request, on) => {
        const id = ++next;
        sockets.set(id, on);
        gashoOpen(id, request);
        return { send: (text) => void gashoSend(id, text), close: () => { sockets.delete(id); gashoClose(id); } };
      },
      pickFiles: async () => [],
      shareFile: async () => false,
      notify: ({ id }) => gashoNotify(id),
      // Answered by the check (gashoAllowed), as the person answers the system.
      allowNotifications: () => new Promise((allow, refuse) => {
        globalThis.gashoAllowed = (why) => (why === undefined ? allow() : refuse(new Error(why)));
        gashoAllow();
      }),
      onNotificationOpened: () => {},
      setBadge: (count) => void gashoBadge(count),
      ready: () => void gashoReady(),
      failed: (message) => void gashoFailed(message),
    };
  }`);
  page.on("console", (m: { type(): string; text(): string }) => void told.console.push(`[${m.type()}] ${m.text().slice(0, 400)}`));
  page.on("pageerror", (e: Error) => void told.broken.push(e.message.slice(0, 400)));
  of({ page, told });
  await page.goto(pageUrl);
  return { page, told };
}

async function shot(page: Page, name: string): Promise<void> {
  await page.screenshot({ path: path.join(args.out, `${name}.png`) });
}

/** Opens the page and waits until its first screen is drawn. */
async function opened(of: Of, config: unknown, locale?: string): Promise<Opened> {
  const at = Date.now();
  const { page, told } = await open(of, config, { locale });
  await until(told, "the first screen is drawn", () => told.ready > 0 || told.failed.length > 0, 60_000);
  assert.deepEqual(told.failed, []);
  told.console.push(`the first screen in ${Date.now() - at} ms`);
  await page.waitForTimeout(1000);
  return { page, told };
}

const device = () => ({ deviceId: "phone", token: `t-${Math.random().toString(36).slice(2)}`, name: "iPhone" });
type Device = ReturnType<typeof device>;

/** The answer to a transcript.get: a conversation of `entries`. */
const transcriptOf = (m: Record<string, unknown>, entries: unknown[]) => ({ type: "transcript.page", machine: m.machine, sessionId: m.sessionId, entries, start: 0, total: entries.length });

async function hubOf(of: Device, more: { snapshot?: object; answer?: (m: Record<string, unknown>) => unknown } = {}): Promise<WebHub> {
  return startWebHub({
    device: { ...of },
    code: CODE,
    snapshot: { ...SNAPSHOT, ...more.snapshot },
    answer: (m) => more.answer?.(m) ?? (m.type === "transcript.get" ? transcriptOf(m, ENTRIES) : undefined),
  });
}

/** A plugin of plugin API 2 whose view of the text picked both its parts draw: the app part does not run in a browser. */
const PLUGIN = {
  id: "p",
  enabled: true,
  daemon: { m1: { state: "running", wasm: true } },
  manifest: {
    id: "p",
    name: "p",
    version: "1.0.0",
    api: "1.21",
    wasm: { api: "2.0", app: "app.wasm", daemon: "daemon.wasm", contributes: { answerSelection: [{ id: "v", label: "意味を調べる", parts: ["app", "daemon"] }] } },
  },
};
/** Its tree: a line of text over a button as wide as the view. */
const TREE = {
  nodes: [
    { key: null, part: { tag: "text", val: { text: "daemon の部分の木", style: "normal", tone: "neutral", maxLines: null, selectable: false } } },
    { key: "go", part: { tag: "button", val: { label: "押す", style: "primary", icon: null, disabled: false, action: "go", confirm: null } } },
    { key: null, part: { tag: "stack", val: { direction: "column", gap: "small", align: "stretch", spread: false, children: [0, 1] } } },
  ],
};
const routes = (hub: WebHub) => hub.asked.map((a) => a.route);
const count = (hub: WebHub, route: string) => routes(hub).filter((r) => r === route).length;
const CONNECT = "GET /ws/client";

/** Registers on the registration screen. The page is used by touch: no field has the keys before a finger touches it, and
 * the server's URL is asked for from the start, empty, where none is kept. `url` is typed there. */
async function register(page: Page, url?: string): Promise<void> {
  // The card is in the middle, and about as high with the URL's field as with what the app says of a device it logged out.
  // The code's fourth box.
  await page.touchscreen.tap(width / 2 - 25, height / 2 - 102);
  await page.waitForTimeout(300);
  await page.keyboard.type(CODE.replace("-", ""), { delay: 40 });
  await page.waitForTimeout(300);
  if (url !== undefined) {
    await page.touchscreen.tap(width / 2, height / 2 + 62);
    await page.waitForTimeout(300);
    await page.keyboard.type(url, { delay: 10 });
    await page.waitForTimeout(300);
  }
  await page.keyboard.press("Enter");
}

/** The registration screen is back: it registers from there. */
async function backAtRegistration({ page, told }: Opened, hub: WebHub): Promise<void> {
  const before = count(hub, "POST /api/pair");
  await register(page);
  await until(told, "it registers again", () => count(hub, "POST /api/pair") > before);
}

const notification = (id: string, sessionId: string) => ({ id, machine: "m1", sessionId, at: Date.now(), kind: "done", title: id, read: false });

/** Has the page seen, or not, as an iPhone's app in front and in the back is. */
async function see(page: Page, seen: boolean): Promise<void> {
  await page.evaluate(`{
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => ${seen ? '"visible"' : '"hidden"'} });
    Object.defineProperty(document, "hasFocus", { configurable: true, value: () => ${seen} });
    document.dispatchEvent(new Event("visibilitychange"));
  }`);
  await page.waitForTimeout(300);
}

/** The switch of 「この端末に通知する」, at the end of the first section of 「通知」. */
const NOTIFY_SWITCH: [number, number] = [width - 34, 74];

/** What is tapped to open the settings from the home: the sidebar and 「設定」. */
const TO_SETTINGS = [[28, 24], [62, 234]];
/** 「表示」 in the settings' list. */
const DISPLAY = [width / 2, 114];
/** 「通知」 in the settings' list (below 「表示」 and 「言語」). */
const NOTIFY = [width / 2, 214];

async function tapEach(page: Page, places: number[][]): Promise<void> {
  for (const [x, y] of places) {
    await page.touchscreen.tap(x, y);
    await page.waitForTimeout(1000);
  }
}

/** Opens the conversation whose answer is the card `name`, and keeps the picture `card-<name>` of it. */
async function openedCard(of: Of, name: keyof typeof CARDS): Promise<Opened & { hub: WebHub }> {
  const phone = device();
  const answer = { type: "text", text: "[g2:6tqf2d]", cards: [{ ticket: "6tqf2d", source: CARDS[name], words: "カード" }] };
  const entries = [ENTRIES[0], { ...ENTRIES[1], blocks: [answer] }];
  const hub = await hubOf(phone, { answer: (m) => (m.type === "transcript.get" ? transcriptOf(m, entries) : undefined) });
  const { page, told } = await opened(of, { server: hub.url, ...phone });
  await until(told, "it connects", () => hub.connections.length > 0);
  await page.waitForTimeout(2000);
  await page.touchscreen.tap(width / 2, 700);
  await until(told, "the session tapped opens", () => hub.connections.flat().some((m) => m.type === "transcript.get"));
  await page.waitForTimeout(1500);
  await shot(page, `card-${name}`);
  return { page, told, hub };
}

type Rgb = [red: number, green: number, blue: number];
/** Of a card on `paper`: its ground, and what says that something went wrong (Palette::of, src/ui/g2rusl/parts.rs). */
const PAPER: Rgb = [0xf7, 0xf5, 0xf0];
const PAPER_DANGER: Rgb = [0xb9, 0x1c, 0x1c];

/** How many pixels of the page are of the color `rgb`, each part of it within `near`, and the box they are in. */
async function colored(page: Page, rgb: Rgb, near: number): Promise<{ count: number; left: number; top: number; right: number; bottom: number }> {
  const png = (await page.screenshot({})).toString("base64");
  const found = await page.evaluate(`(async () => {
    const image = await createImageBitmap(await (await fetch("data:image/png;base64,${png}")).blob());
    const canvas = new OffscreenCanvas(image.width, image.height).getContext("2d");
    canvas.drawImage(image, 0, 0);
    const { data } = canvas.getImageData(0, 0, image.width, image.height);
    const scale = image.width / ${width};
    const at = { count: 0, left: Infinity, top: Infinity, right: 0, bottom: 0 };
    for (let i = 0; i < data.length; i += 4) {
      if (!${JSON.stringify(rgb)}.every((c, n) => Math.abs(data[i + n] - c) <= ${near})) continue;
      const x = ((i / 4) % image.width) / scale, y = Math.floor(i / 4 / image.width) / scale;
      at.count++;
      at.left = Math.min(at.left, x);
      at.top = Math.min(at.top, y);
      at.right = Math.max(at.right, x);
      at.bottom = Math.max(at.bottom, y);
    }
    return at;
  })()`);
  return found as Awaited<ReturnType<typeof colored>>;
}

/** Where the card is on the page. */
async function cardOf(page: Page) {
  const card = await colored(page, PAPER, 1);
  assert.ok(card.count > 1000, `the card is drawn: ${card.count} pixels of its ground`);
  return card;
}

const checks: Record<string, (of: Of) => Promise<void>> = {
  // 完了の条件 7
  async version(of) {
    const { page, told } = await open(of, null, { version: 2 });
    await until(told, "failed is told", () => told.failed.length > 0);
    assert.match(told.failed[0], /version/);
    await page.waitForTimeout(1000);
    assert.equal(told.ready, 0, "it did not start");
    assert.equal(await page.evaluate("document.querySelectorAll('canvas').length"), 0, "it drew nothing");
  },

  // 完了の条件 2 と 3
  async pair(of) {
    const phone = device();
    const hub = await hubOf(phone);
    const { page, told } = await opened(of, null);
    await shot(page, "pair");
    assert.deepEqual(told.saved, []);
    await register(page, hub.url);
    await until(told, "the hub is asked to register it", () => count(hub, "POST /api/pair") > 0);
    const asked = JSON.parse(hub.asked.find((a) => a.route === "POST /api/pair")!.body);
    assert.deepEqual(asked, { kind: "browser", name: "iPhone", code: CODE });
    await until(told, "the token is handed to saveConfig", () => told.saved.some((c) => c.token === phone.token));
    const saved = told.saved.find((c) => c.token === phone.token)!;
    assert.equal(saved.server, hub.url);
    assert.equal(saved.deviceId, phone.deviceId);
    await until(told, "it connects", () => hub.connections.length > 0);
    await page.waitForTimeout(1000);
    await shot(page, "paired");
    await hub.close();
  },

  // 完了の条件 4
  async sessions(of) {
    const phone = device();
    const hub = await hubOf(phone);
    const { page, told } = await opened(of, { server: hub.url, ...phone });
    await until(told, "it connects", () => hub.connections.length > 0);
    const asked = routes(hub);
    for (const route of ["GET /api/health", "GET /api/me", CONNECT]) assert.ok(asked.includes(route), `${route}: ${asked.join(", ")}`);
    await page.waitForTimeout(2000);
    await shot(page, "sessions");
    // The second of the list at home opens as it is tapped: its conversation is asked for.
    const opens = () => hub.connections.flat().filter((m) => m.type === "transcript.get").map((m) => m.sessionId);
    assert.deepEqual(opens(), []);
    await page.touchscreen.tap(width / 2, 700);
    await until(told, "the session tapped opens", () => opens().length > 0);
    assert.equal(opens()[0], "s2");
    await page.waitForTimeout(1500);
    await shot(page, "session");
    await hub.close();
  },

  // 4rtofl/Gasho.GPUI#846 の完了の条件 11
  async plugin(of) {
    const phone = device();
    const hub = await hubOf(phone, {
      snapshot: { plugins: [PLUGIN] },
      answer: (m) => (m.type === "plugin.view.render" ? { type: "plugin.view.tree", requestId: m.requestId, revision: 1, tree: TREE } : undefined),
    });
    const { page, told } = await opened(of, { server: hub.url, ...phone });
    const sent = (type: string) => hub.connections.flat().filter((m) => m.type === type);
    await until(told, "it connects", () => hub.connections.length > 0);
    await page.waitForTimeout(2000);
    await page.touchscreen.tap(width / 2, 700);
    await until(told, "a session opens", () => sent("transcript.get").length > 0);
    await page.waitForTimeout(1500);
    // The first item of the reply's list is picked, and the plugin's item in the menu under it pressed.
    await page.mouse.move(62, 288);
    await page.mouse.down();
    await page.mouse.move(160, 288, { steps: 5 });
    await page.mouse.up();
    await page.waitForTimeout(500);
    await shot(page, "plugin-menu");
    await page.mouse.click(220, 331);
    await until(told, "its daemon part is asked for the view", () => sent("plugin.view.render").length > 0);
    assert.equal(sent("plugin.view.render")[0].machine, "m1");
    await page.waitForTimeout(500);
    await shot(page, "plugin");
    // The button of the tree, as wide as its words, is drawn where it is pressed.
    await page.mouse.click(90, 377);
    await until(told, "the button of its tree is pressed", () => sent("plugin.view.event").length > 0);
    assert.equal((sent("plugin.view.event")[0].event as { action: string }).action, "go");
    await hub.close();
  },

  // 完了の条件 5
  async reconnect(of) {
    const phone = device();
    const hub = await hubOf(phone);
    const { page, told } = await opened(of, { server: hub.url, ...phone });
    await until(told, "it connects", () => hub.connections.length === 1);
    await page.waitForTimeout(1000);
    const cut = Date.now();
    hub.end();
    await until(told, "it connects again", () => hub.connections.length === 2);
    const waited = hub.asked.filter((a) => a.route === CONNECT)[1].at - cut;
    assert.ok(waited >= 500, `it waited ${waited} ms to connect again`);
    await page.waitForTimeout(1000);

    hub.end(4401);
    await page.waitForTimeout(5000);
    assert.equal(count(hub, CONNECT), 2, "it does not connect again after 4401");
    await shot(page, "after-4401");
    await backAtRegistration({ page, told }, hub);
    assert.ok(told.saved.length > 0);
    await until(told, "it connects once registered", () => hub.connections.length === 3);
    await page.waitForTimeout(1000);

    hub.refuses = true;
    hub.end();
    await until(told, "it tries to connect again", () => count(hub, CONNECT) === 4);
    await page.waitForTimeout(5000);
    assert.equal(count(hub, CONNECT), 4, "it does not connect again after a 401");
    await shot(page, "after-401");
    await backAtRegistration({ page, told }, hub);
    await hub.close();
  },

  // 4rtofl/Gasho.GPUI#868 の完了の条件 1〜3
  async notify(of) {
    const phone = device();
    const notifications: unknown[] = [];
    const hub = await hubOf(phone, { snapshot: { notifications } });
    const tell = (id: string, sessionId: string) => {
      const told = notification(id, sessionId);
      notifications.push(told);
      hub.tell({ type: "notification", notification: told });
    };
    const { page, told } = await opened(of, { server: hub.url, ...phone, notify: { enabled: true, kinds: ["done"] } });
    await until(told, "it connects", () => hub.connections.length === 1);
    await until(told, "the page is asked to allow them as the app opens with them on", () => told.allows > 0, 5000);
    await see(page, true);
    tell("seen", "s1");
    await page.waitForTimeout(1500);
    assert.deepEqual(told.notices, [], "none while the page is seen");

    await see(page, false);
    tell("unseen", "s2");
    await until(told, "one that comes while the page is not seen shows", () => told.notices.length > 0, 5000);
    await page.waitForTimeout(1500);
    assert.deepEqual(told.notices, ["unseen"], "once");

    // Cut, and connected again while it is still not seen.
    notifications.push(notification("missed", "s3"));
    hub.end();
    await until(told, "it connects again", () => hub.connections.length === 2);
    await until(told, "the one missed shows", () => told.notices.length > 1, 5000);
    await page.waitForTimeout(1500);
    assert.deepEqual(told.notices, ["unseen", "missed"]);

    // Cut while it is not seen, and connected again only once it is seen.
    const tries = count(hub, CONNECT);
    hub.down = true;
    hub.end();
    notifications.push(notification("back", "s1"));
    await until(told, "it tries to connect again", () => count(hub, CONNECT) > tries);
    assert.equal(hub.connections.length, 2);
    await see(page, true);
    hub.down = false;
    await until(told, "it connects once seen", () => hub.connections.length === 3);
    await page.waitForTimeout(1500);
    assert.deepEqual(told.notices, ["unseen", "missed"], "none once the page is seen");
    assert.equal(told.allows, 1, "asked once, and not as it connects again");
    await hub.close();
  },

  // 4rtofl/Gasho.GPUI#868 の完了の条件 4 と 5
  async allow(of) {
    const phone = device();
    const hub = await hubOf(phone);
    const { page, told } = await opened(of, { server: hub.url, ...phone });
    await until(told, "it connects", () => hub.connections.length === 1);
    await page.waitForTimeout(1000);
    assert.equal(told.allows, 0, "not asked as the app opens with them off");
    await tapEach(page, [...TO_SETTINGS, NOTIFY]);
    /** Presses the switch, and gives the screen once it is `on`. */
    const turn = async (on: boolean) => {
      const saved = told.saved.length;
      await page.touchscreen.tap(...NOTIFY_SWITCH);
      await until(told, `the notifications are turned ${on ? "on" : "off"}`, () => told.saved.length > saved, 5000);
      assert.equal((told.saved.at(-1)!.notify as { enabled: boolean }).enabled, on);
      await page.waitForTimeout(1000);
      return page.screenshot({});
    };
    const answer = async (why?: string) => {
      await page.evaluate(`gashoAllowed(${JSON.stringify(why)})`);
      await page.waitForTimeout(1000);
      return page.screenshot({});
    };

    const on = await turn(true);
    assert.equal(told.allows, 1, "asked once as they are turned on");
    assert.ok(on.equals(await answer()), "nothing is said once they are allowed");
    await shot(page, "notify-on");
    await turn(false);
    assert.equal(told.allows, 1, "not asked as they are turned off");

    assert.ok(on.equals(await turn(true)));
    assert.equal(told.allows, 2);
    assert.ok(!on.equals(await answer("通知が許されていません")), "why they are refused is told");
    await shot(page, "notify-refused");
    await turn(false);

    // A page from before it was asked to.
    await page.evaluate("void delete gashoHost.allowNotifications");
    assert.ok(on.equals(await turn(true)));
    assert.equal(told.allows, 2);
    await hub.close();
  },

  // 4rtofl/Gasho.GPUI#687 の完了の条件 4 と 5
  async language(of) {
    /** 設定 › 表示, which is in the language the app is in (whether picked or the browser's). */
    const display = async (locale: string, language?: string) => {
      const phone = device();
      const hub = await hubOf(phone);
      const { page, told } = await opened(of, { server: hub.url, ...phone, language }, locale);
      await until(told, "it connects", () => hub.connections.length === 1);
      await page.waitForTimeout(1000);
      await tapEach(page, [...TO_SETTINGS, DISPLAY]);
      await shot(page, `language-${language ?? "none"}-${locale}`);
      const drawn = await page.screenshot({});
      await page.close();
      await hub.close();
      return drawn;
    };
    const japanese = await display("ja-JP");
    const english = await display("ja-JP", "en");
    assert.ok(!english.equals(japanese), "the language picked is used, whatever the browser's");
    assert.ok((await display("en-US")).equals(english), "the browser's is used until one is picked");
  },

  // 4rtofl/Gasho.GPUI#787: the page plays no sound, and says so as a computer without a device does.
  async sound(of) {
    const { page, told, hub } = await openedCard(of, "sound");
    assert.equal((await colored(page, PAPER_DANGER, 12)).count, 0, "nothing is said before the button is tapped");
    for (const tap of ["first", "second"]) {
      // The button, 44px high, is under the title: the card's room, a line of 25px and the room between.
      const card = await cardOf(page);
      await page.touchscreen.tap(card.left + 60, card.top + 18 + 25 + 20 + 22);
      await page.waitForTimeout(1000);
      await shot(page, `card-sound-${tap}-tap`);
      const { count } = await colored(page, PAPER_DANGER, 12);
      assert.ok(count > 50, `why nothing is heard is said after the ${tap} tap: ${count} pixels`);
    }
    // The app goes on: it connects again after a cut.
    hub.end();
    await until(told, "it connects again", () => hub.connections.length === 2);
    await hub.close();
  },
};

const wanted = args.only?.split(",") ?? Object.keys(checks);
for (const name of wanted) assert.ok(checks[name], `--only knows ${Object.keys(checks).join(", ")}, not ${name}`);
/** The checks need nothing of each other, and mostly wait: each has a page and a hub of its own, all at once. */
const results = await Promise.all(
  wanted.map(async (name) => {
    let shown: Opened | undefined;
    let why: string | undefined;
    try {
      await checks[name]((o) => (shown = o));
      assert.deepEqual(shown?.told.broken, []);
      assert.deepEqual(shown?.told.console.filter((l) => l.includes("panicked")), []);
    } catch (e) {
      why = e instanceof Error ? e.message : String(e);
      if (shown) await shot(shown.page, `${name}-failed`).catch(() => {});
    }
    console.log([why === undefined ? `✓ ${name}` : `✗ ${name}: ${why}`, ...(shown?.told.console.slice(0, 40) ?? []).map((l) => `  ${l}`)].join("\n"));
    await shown?.page.close().catch(() => {});
    return why === undefined;
  }),
);
await browser.close();
files.close();
process.exit(results.every(Boolean) ? 0 : 1);
