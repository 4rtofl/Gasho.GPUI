# Gasho.GPUI

[Gasho](https://github.com/4rtofl/Gasho.Epic) のネイティブアプリです。[GPUI](https://www.gpui.rs/)（crates.io の `gpui`）で作ります。macOS・Linux・Windows で動かします。

## Gasho サーバーへのつなぎ方

アプリを開き、Gasho サーバーの URL（gasho-hub の既定ポートは 7742）、この端末の名前、登録コードを入力します。登録コードは、接続済みの端末の「端末」画面から発行できます。

### 接続したあとに使える画面

- **ホーム**では、権限の確認を待っているセッション、通知、トークン使用量などをカードで確認できます。
- **サイドバー**には、セッションがある worktree と、working server に登録したリポジトリの worktree が並びます。worktree を選ぶと最後に開いたセッションに戻れます。セッションがない worktree では、新しく起動するか、履歴から過去の会話を開き直せます。
- **コマンドパレット**は Ctrl+K（macOS は ⌘K）で開きます。worktree やセッションを検索したり、リポジトリの登録や画面の切り替えなどの操作を呼び出したりできます。
- **セッション画面**では、タブで会話を切り替え、メッセージの送信や、権限の確認・質問・プランへの応答ができます。会話は Markdown で表示し、ツールの呼び出しと結果は必要なときに展開できます。
- **Git グラフとファイル**は、セッション画面で開けます。Git グラフではブランチやコミットの関係をたどれます。ファイルパネルではフォルダーの中を見て回り、テキストや画像を開けます。書き込み可能なテキストは編集して保存できます。
- **端末**では、登録済みのブラウザや working server を検索し、名前の変更や登録の取り消しができます。登録コードの発行、対応する gasho-hub と gasho-daemon の更新、この端末からのログアウトもここから行います。
- **設定**では、この端末で使う会話の文字サイズと、新しい Claude Code セッションで使う既定のモデル・Effort を選べます。アプリ、gasho-hub、各 working server の gasho-daemon のバージョンをまとめてコピーできます。

### 接続と設定の保存

アプリは gasho-hub の `/api/` と `/ws/client` に直接つなぎます。覚えた URL で gasho-hub が見つからない場合は、`/.well-known/gasho-hub` で接続先を探します。起動時に保存した登録を確認し、無効になっていれば登録画面に戻ります。ログアウト後も URL と会話の文字サイズは残ります。

設定ファイルは次の場所に保存します。環境変数 `GASHO_GPUI_CONFIG` にパスを指定すると、そのファイルを使います。

- Linux は `$XDG_CONFIG_HOME/gasho/gpui.json`（未設定なら `~/.config/gasho/gpui.json`）
- macOS は `~/Library/Application Support/gasho/gpui.json`
- Windows は `%APPDATA%\gasho\gpui.json`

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
