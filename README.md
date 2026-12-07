# Gasho.GPUI

[Gasho](https://github.com/4rtofl/Gasho.Epic) のネイティブアプリです。[GPUI](https://www.gpui.rs/)（crates.io の `gpui`）で作ります。macOS・Linux・Windows で動かします。

## Gasho サーバーへのつなぎ方

4rtofl/Gasho.GPUI#1 と 4rtofl/Gasho.Epic#4 で決めた形です。今のアプリは、gasho-hub への pair・認証の確認・ログアウトと、`/ws/client` から受けたマシンごとのセッション一覧の表示までできます。セッションを開く・入力を送るなどはまだできません。

- 画面（gasho-web）と同じく、gasho-hub（既定は 7742）の `/api/` と `/ws/client` に直接つなぎます。gasho-daemon には直接つなぎません
- 端末は、サーバー URL・端末名・登録コードを入れて pair します。受け取ったトークン（Cookie `gasho_device`）を保存し、起動するたびに `/api/me` で確かめます。無効（401）になっていたら、pair をやり直します
- 覚えた URL につながらないときや、そこで答えたのが gasho-web（7740）だったときは、同じ所の `/.well-known/gasho-hub` を聞きます。答えの `hub`（`{"hub":"http://<ホスト名>:7742"}`）で、覚えた URL を書き換えます。このときトークンはそのまま使い、pair はやり直しません。聞くのは 1 回だけです
- つなぐ前に `/api/health` の `protocol` を見ます。使える範囲（`src/hub.rs` の `PROTOCOLS`）に無ければ、つなぎません
- 認証が通ったら `/ws/client`（`http` なら `ws`、`https` なら `wss`）を開きます。Cookie `gasho_device` を付け、`Origin` は付けません。受けた `snapshot`・`machine`・`machine.removed` で、マシンとセッションの一覧をその場で書き換えます。知らない `type` やセッションの状態は、読み飛ばすか「不明」として表示し、接続は切りません
- `snapshot` が `heartbeat: true` なら、30 秒ごとに `{"type":"ping"}` を送ります。10 秒のうちに `{"type":"pong"}` が返らなければ、切ってつなぎ直します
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

ほかのリポジトリ（gasho-daemon・gasho-hub・gasho-web）と同じ形にします。仕組みはまだ作っていません。

- タグ `gpui-v<版>` を打ったら、マシンごとのファイル（darwin-arm64・linux-x64・windows-x64）を GitHub Releases に置く
- `https://gasho.4rtofl.org/gpui/` から、最新のリリースを入れられるようにする
