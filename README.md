# Gasho.GPUI

[Gasho](https://github.com/4rtofl/Gasho.Epic) のネイティブアプリです。[GPUI](https://www.gpui.rs/)（crates.io の `gpui`）で作ります。macOS・Linux・Windows で動かします。

## Gasho サーバーへのつなぎ方

4rtofl/Gasho.GPUI#1 と 4rtofl/Gasho.Epic#4 で決めた形です。今のアプリは、gasho-hub への pair・認証の確認・ログアウト、`/ws/client` から受けたマシンごとのセッション一覧の表示、セッションの詳細（トランスクリプトの表示・メッセージの送信・権限確認への応答）までできます。セッションの起動・中断・削除、ファイルの添付、画像の表示などはまだできません。

- 画面（gasho-web）と同じく、gasho-hub（既定は 7742）の `/api/` と `/ws/client` に直接つなぎます。gasho-daemon には直接つなぎません
- 端末は、サーバー URL・端末名・登録コードを入れて pair します。受け取ったトークン（Cookie `gasho_device`）を保存し、起動するたびに `/api/me` で確かめます。無効（401）になっていたら、pair をやり直します
- 覚えた URL につながらないときや、そこで答えたのが gasho-web（7740）だったときは、同じ所の `/.well-known/gasho-hub` を聞きます。答えの `hub`（`{"hub":"http://<ホスト名>:7742"}`）で、覚えた URL を書き換えます。このときトークンはそのまま使い、pair はやり直しません。聞くのは 1 回だけです
- つなぐ前に `/api/health` の `protocol` を見ます。使える範囲（`src/hub.rs` の `PROTOCOLS`）に無ければ、つなぎません
- 認証が通ったら `/ws/client`（`http` なら `ws`、`https` なら `wss`）を開きます。Cookie `gasho_device` を付け、`Origin` は付けません。受けた `snapshot`・`machine`・`machine.removed` で、マシンとセッションの一覧をその場で書き換えます。知らない `type` やセッションの状態は、読み飛ばすか「不明」として表示し、接続は切りません
- `snapshot` が `heartbeat: true` なら、30 秒ごとに `{"type":"ping"}` を送ります。10 秒のうちに `{"type":"pong"}` が返らなければ、切ってつなぎ直します
- つないだあとの画面は 2 つに分かれます。左には、サーバー URL・端末名・接続の状態・ログアウトと、マシンごとのセッション一覧を出します。確認待ちのセッションと、残っている権限確認の件数は、一覧で分かるようにします。右には、選んだセッションの詳細を出します
- 入力欄は、日本語の IME（変換中の文字には下線を引きます）、左右・Home・End によるカーソル移動、Shift を押したままの選択、コピー・カット・ペーストに対応します。IME で変換している間の Enter は、送信には使いません
- 一覧のセッションを押すと、右に詳細を開きます。`transcript.get`（`limit: 50`）で最後の 50 件を読み、そのあとは `transcript.append` で届いた分を末尾に足します。先頭に「過去の履歴を読み込む」があれば、`before` を付けてその前の 50 件を読みます。同じ `uuid` の項目は 1 つだけ表示します
- Gasho から起動したセッション（`managed: true`）には、下の欄から `session.input` を送れます（Enter か「送信」）。Shift+Enter で改行できます。そうでないセッションには送れません
- セッションの `permissionRequests` があれば、要求ごとに「許可」「常に許可」（`always` があるときだけ）「拒否」を出し、`permission.answer` を送ります
- 送った `session.input`・`permission.answer` は、同じ `requestId` の `command.result` が返るまでボタンを押せなくします。`ok: false` なら `error` を表示します
- 接続が切れている間は送りません。送る前に切れたものは、つなぎ直したあとに送りません。答えを待っていたものはエラーとして表示し、もう一度押せるようにします。詳細を開いたままつなぎ直したら、新しい `snapshot` を受けたときに `transcript.get` を送り直します
- 接続が切れたら、1 秒・2 秒・4 秒…（上限 30 秒）と待ってつなぎ直します。close コード 4401 かハンドシェイクの 401 が返ったら、つなぎ直さずに pair の画面へ戻ります
- ログアウトするとき、pair の画面へ戻るとき、ウィンドウを閉じるときは、`/ws/client` を先に閉じます

URL とトークンは次のファイルに保存します（Unix では、本人だけが読める 0600）。ログアウトするとトークンだけを消し、URL は残します。

- Linux: `$XDG_CONFIG_HOME/gasho/gpui.json`（無ければ `~/.config/gasho/gpui.json`）
- macOS: `~/Library/Application Support/gasho/gpui.json`
- Windows: `%APPDATA%\gasho\gpui.json`
- 環境変数 `GASHO_GPUI_CONFIG` にパスを入れると、そちらを使います

protocol の型は、4rtofl/Gasho.Hub#1 で Rust の crate ができるまで、要るものだけを `src/hub.rs` と `src/state.rs` に手で書きます。できたら置き換えます（4rtofl/Gasho.GPUI#2）。

## 開発

Rust は `rust-toolchain.toml` の版を使います。

```sh
cargo run                                              # アプリを開く
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Linux では GPUI の build に次のライブラリーが要ります（Debian・Ubuntu の名前）。

```sh
sudo apt-get install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libfreetype-dev
```

macOS では Xcode（Metal のシェーダーを build する）、Windows では Windows SDK が要ります。

### libc と mio を留めている理由

`Cargo.lock` では、libc を 0.2.189 に、mio を 1.2.4 に留めています。

- `gpui` が使う xattr 0.2 は libc の `ENOATTR` を使います。`ENOATTR` は libc 0.2.190 で消えたので、libc が 0.2.190 以上になると、Linux で build できなくなります
- mio 1.2.5 は libc 0.2.190 以上を求めます。mio を上げると、libc も一緒に上がります

`cargo update` のあとは、この 2 つが上がっていないかを確かめてください。

## 配り方

4rtofl/Gasho.Daemon と同じ形で、main から GitHub Releases に公開します。`https://gasho.4rtofl.org/gpui/` から最新のリリースを入れられるようにするのは、まだです。

- `.github/workflows/release.yml`（Actions の画面から手で起動する）が、`scripts/release.ts` で版を決めます。版は `Cargo.toml` と `Cargo.lock` の `gasho-gpui` に書いて main にコミットし、タグ `gpui-v<版>` を打ちます。PR では版を変えません
- 版の `x.y` は、4rtofl/Gasho.Epic の `versions.json` の系列に揃えます。最初のリリースと、系列が上がったときは `<系列>.0`。系列が同じなら、前のタグから `src`・`Cargo.toml`・`Cargo.lock` などが変わったときだけ `z` を 1 上げます。系列が前のタグより古いときや、`versions.json` が読めないときは止まります
- マシンごとに、その OS のランナーで `scripts/native.ts` が `cargo build --release --locked` します。`scripts/pack.ts` が `dist/release/` に次のファイルを作り、`scripts/check-release.ts` が大きさ・SHA-256・中身を確かめます
  - `gasho-gpui-darwin-arm64.tar.gz`・`gasho-gpui-linux-x64.tar.gz`（`gasho-gpui` だけが入る）
  - `gasho-gpui-windows-x64.zip`（`gasho-gpui.exe` だけが入る）
  - `manifest.json`（版と、ファイルごとの名前・SHA-256・大きさ）
- アーカイブには provenance（artifact attestations）を付けます。`gh attestation verify <アーカイブ> -R 4rtofl/Gasho.GPUI` で確かめられます

要る設定は次の 2 つです。

- Secret `RELEASE_DEPLOY_KEY`：書き込みのできる deploy key の秘密鍵。版のコミットとタグを main に push するのに使います
- Variable `GPUI_PRERELEASE`：`true` の間は pre-release として公開します

スクリプトは Node.js 24 だけで動きます（npm のパッケージは使いません）。

```sh
node --test scripts/*.test.ts     # スクリプトのテスト（CI の scripts）
node scripts/native.ts            # このマシンの分を native/ に build する
node scripts/pack.ts              # native/ の分から dist/release/ を作る
node scripts/check-release.ts     # dist/release/ を確かめる（3 つのマシンの分が要る）
node scripts/release.ts plan      # 次に公開する版を見る（gh が要る。GASHO_VERSIONS_URL で versions.json を差し替えられる）
```
