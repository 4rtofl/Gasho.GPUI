# Gasho.GPUI

[Gasho](https://github.com/4rtofl/Gasho.Epic) のネイティブアプリです。[GPUI](https://www.gpui.rs/)（crates.io の `gpui`）で作ります。macOS・Linux・Windows で動かします。

## Gasho サーバーへのつなぎ方

4rtofl/Gasho.GPUI#1 と 4rtofl/Gasho.Epic#4 で決めた、これから作る形です。今のアプリは窓を開くだけで、まだ Gasho サーバーにはつなぎません。

- 画面（gasho-web）と同じく、gasho-hub（既定は 7742）の `/api/` と `/ws/client` に直接つなぎます。端末は登録コードで pair し、受け取ったトークンを使います。gasho-daemon には直接つなぎません
- 覚えた URL につながらないとき、または答えたのが gasho-web（7740）だったときは、同じ所の `/.well-known/gasho-hub`（`{"hub":"http://<ホスト名>:7742"}`）を聞いて、覚えた URL を書き換えます。トークンはそのまま使い、pair はやり直しません
- つなぐ前に `/api/health` の `protocol` を見て、使える範囲（`src/hub.rs` の `PROTOCOLS`）に無ければつなぎません

protocol の型は、4rtofl/Gasho.Hub#1 で Rust の crate ができるまで、要るものだけを `src/hub.rs` に手で書きます。できたら置き換えます（4rtofl/Gasho.GPUI#2）。

## 開発

Rust は `rust-toolchain.toml` の版を使います。

```sh
cargo run                                              # アプリを開く
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Linux では、GPUI の build に次のライブラリーが要ります（Debian・Ubuntu の名前）。

```sh
sudo apt-get install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libfreetype-dev
```

`Cargo.lock` では、libc を 0.2.189、mio を 1.2.4 に留めています。`gpui` が使う xattr 0.2 は、libc 0.2.190 で消えた `ENOATTR` を使うので、それより新しい libc では Linux で build できません。mio 1.2.5 は libc 0.2.190 以上を求めます。`cargo update` のあとは、この 2 つが上がっていないかを確かめてください。

macOS では Xcode（Metal のシェーダーを build する）、Windows では Windows SDK が要ります。

## 配り方

ほかのリポジトリ（gasho-daemon・gasho-hub・gasho-web）と同じ形にします。仕組みはまだ作っていません。

- タグ `gpui-v<版>` を打ったら、マシンごとのファイル（darwin-arm64・linux-x64・windows-x64）を GitHub Releases に置く
- `https://gasho.4rtofl.org/gpui/` から、最新のリリースを入れられるようにする
