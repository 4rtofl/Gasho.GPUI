<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# ページの約束事（`globalThis.gashoHost`）

Gasho Canary のアプリは、wasm32 にも組めます。iPhone のアプリ（[Gasho.iOS](https://github.com/4rtofl/Gasho.iOS)）は、組んだものを WKWebView で表示します（[4rtofl/Gasho.Epic#1661](https://github.com/4rtofl/Gasho.Epic/issues/1661)）。

wasm32 のアプリは、通信・設定の保存・ファイルの選択と共有・通知・バッジを、ページが `globalThis.gashoHost` に置いたもの（ホスト）に頼みます。ページの JavaScript は Cookie のヘッダーを付けられず、ページのオリジンも gasho-hub と違うので、アプリから gasho-hub へ直接はつなげないためです。

この文書を、アプリ（Gasho.GPUI）とホスト（Gasho.iOS など）の約束の正とします。変えるときは、両方のリポジトリの作業の Issue に書いてからにします。

## 形

```ts
// ページが、アプリを始める前に globalThis.gashoHost に置く。
interface GashoHost {
  /** この約束事の番号。アプリの知っている番号と違えば、アプリは始めずに failed を呼ぶ */
  version: 1;
  /** 登録のときに gasho-hub に送る、端末の名前（例: "iPhone"） */
  deviceName: string;

  // 設定
  /** 最後に保存した JSON の文字列。無ければ null。端末のトークンを含む */
  config(): string | null;
  /** 保存する。呼んだ順に処理し、最後に渡したものが残る。保存できなければ reject する */
  saveConfig(json: string): Promise<void>;

  // 通信
  /** HTTP の要求を 1 つ送る。応答が返れば、4xx と 5xx でも resolve する。
   *  つながらない・時間切れ・maxBytes を超えたときは reject する */
  http(request: HttpRequest): Promise<HttpResponse>;
  /** WebSocket を開く。返したものの close() を呼んだあとは、on を呼ばない */
  webSocket(request: SocketRequest, on: (event: SocketEvent) => void): HostSocket;

  // ファイル
  /** 写真かファイルを選んでもらう。取り消したら空の配列 */
  pickFiles(): Promise<PickedFile[]>;
  /** url のファイルを取り、name の名前で共有の画面を出す。取り消したら false */
  shareFile(request: { url: string; headers: Header[]; name: string }): Promise<boolean>;

  // 通知
  /** 通知を許すかを利用者に聞く。もう決まっていれば、聞かずに答える。許されれば resolve し、許されなければ、理由の文で
   *  reject する。このメソッドの無いページでは、アプリは呼ばない */
  allowNotifications(): Promise<void>;
  /** 通知を出す。許されていないなどで出せなければ、理由の文で reject する */
  notify(notice: { id: string; title: string; body: string }): Promise<void>;
  /** 通知が押されたら、その id で callback を呼ぶ。アプリが始まる前に押されたものは、登録したときに 1 回渡す */
  onNotificationOpened(callback: (id: string) => void): void;
  /** アイコンのバッジの数。0 で消す */
  setBadge(count: number): void;

  // 起動
  /** 最初の画面を描いた */
  ready(): void;
  /** アプリが始められない、または止まった。message は原因の文 */
  failed(message: string): void;

  // 実行ログ
  /** アプリの実行ログの 1 行。このメソッドの無いページでは、アプリは呼ばない */
  log?(line: { level: "error" | "warn" | "info" | "debug"; from: string; text: string }): void;
}

type Header = [name: string, value: string];

interface HttpRequest {
  method: string;
  url: string;
  /** Cookie もここに入れる。ホストは、ここに無い Cookie と Origin を付けない */
  headers: Header[];
  body: Uint8Array | null;
  /** manual は 3xx をそのまま返す。follow は 10 回までたどり、ホスト名が変わるか、https から http に下がったら、Cookie を付けない */
  redirects: "follow" | "manual";
  connectTimeoutMs: number;
  /** 本文を読み終えるまでの全体の時間。null なら限らない */
  timeoutMs: number | null;
  /** 応答の本文の大きさの上限 */
  maxBytes: number;
}
interface HttpResponse {
  status: number;
  /** 名前は小文字。Set-Cookie は 1 つずつ別の要素 */
  headers: Header[];
  body: Uint8Array;
}

interface SocketRequest { url: string; headers: Header[]; connectTimeoutMs: number }
type SocketEvent =
  | { type: "open" }
  | { type: "text"; data: string }
  /** 開いたあとに閉じた、または切れた。切れたときの code は 1006 */
  | { type: "close"; code: number; reason: string }
  /** 開けなかった。相手が HTTP で断ったら、status にその番号が入る */
  | { type: "failed"; status: number | null; message: string };
interface HostSocket { send(text: string): void; close(): void }

interface PickedFile { name: string; mime: string; bytes: Uint8Array }
```

## 始まり方

- `gasho-gpui.js` は ES モジュール（`wasm-bindgen --target web`）です。ページは、`globalThis.gashoHost` を置いてから読み込み、既定の export（`init()`）を呼びます。アプリは、それだけで始まります
- `version` がアプリの知らない番号なら、アプリは始めずに `failed` を呼びます

```html
<script type="module">
  import init from "./gasho-gpui.js";
  globalThis.gashoHost = host;
  await init({ module_or_path: "./gasho-gpui_bg.wasm" });
</script>
```

## 通知

- アプリは、次のときに `allowNotifications` を 1 回ずつ呼びます。はじめての通知は、アプリが裏にあるときに来るので、`notify` の中で許可を聞いても間に合わないためです
  - 利用者が、設定の「この端末に通知する」をオンにしたとき
  - 「この端末に通知する」がオンのまま、登録してある設定でアプリが始まり、gasho-hub につながったとき。iPhone では、アプリを消して入れ直すと、設定は Keychain に残り、通知の許可だけが消えるためです
- オフにしたとき、オフのまま始まったとき、登録の画面で始まったときと、接続が切れてつなぎ直したときは、呼びません
- reject されたら、アプリは理由の文を、設定の「この端末に通知を出せませんでした：…」に出します。設定はオンのままです
- `allowNotifications` は、`version` が 1 のまま、あとから足したものです（[4rtofl/Gasho.GPUI#868](https://github.com/4rtofl/Gasho.GPUI/issues/868)）。無いページでは、アプリは呼ばずにオンにします
- `notify` は、アプリが前面に無いあいだだけ呼びます。前面にあるとみなすのは、`document.visibilityState` が `visible` で、`document.hasFocus()` が `true` のときです。裏に回ったときと戻ったときに、ページに `visibilitychange` が届くようにします

## 実行ログ

アプリは、起動・gasho-hub から切れた理由・panic・依存の crate の警告を、起きたときに 1 行ずつ `log` に渡します（[run-log.md](run-log.md)）。ページにはファイルが無いので、残すのはホストです。

- `from` は、行を書いた部分の名前です（`start`・`hub`・`panic` と、`gpui::window` のような crate のモジュールの名前）。`text` は 1 つの文で、改行を含むことがあります
- 時刻は渡しません。ホストが、受け取ったときの時刻を付けます。長さの上限も、ホストが決めます
- アプリは、端末のトークンなどの秘密を `…` に置き換えてから渡します。会話・入力欄の文・返答の中身は渡しません。ホストも、書く前に、自分の知っている秘密を隠します
- `http` が失敗したわけの文と、`webSocket` の `failed` の `message` も、何が入るか分からないので渡しません。アプリの行は `not opened: no answer` だけになります（HTTP の状態があるときは `not opened: HTTP 503` など）
- アプリは、返りを待たず、投げられた例外を捨てます。panic の行は、`failed` の前に渡します。panic のあと、アプリは動きません。`failed` の文は、秘密を `…` にしておらず、標準ライブラリが引用した文も除いていないので、ログには `log` の行のほうを残します
- `log` は、`version` が 1 のまま、あとから足したものです（[4rtofl/Gasho.GPUI#1257](https://github.com/4rtofl/Gasho.GPUI/issues/1257)）。無いページでも、アプリは今までと同じに動きます。`version` がアプリの知らない番号のページでは、アプリは `log` を呼びません

## ホストを通さないもの

クリップボードは `navigator.clipboard`、リンクは `window.open`、画面が見えているかは `document.visibilityState` と `document.hasFocus()` を使います。どれも gpui_platform_web が直に使っています。WKWebView で動かない所は、ページの側で差し替えます。

## 端末のトークン

`config()`・`saveConfig()` の JSON と、`http`・`webSocket`・`shareFile` の `cookie` のヘッダーには、端末のトークンが入ります。ホストは、これらをログや記録に書きません。
