<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Gasho.GPUI

[Gasho](https://github.com/4rtofl/Gasho.Epic) のネイティブアプリです。[GPUI](https://www.gpui.rs/)（crates.io の `gpui`）で作ります。macOS・Linux・Windows で動かします。

## Gasho サーバーへのつなぎ方

アプリを開き、Gasho サーバーの URL（gasho-hub の既定ポートは 7742）、この端末の名前、登録コードを入力します。登録コードは、接続済みの端末の「端末」画面から発行できます。

### 接続したあとに使える画面

- **ホーム**では、権限の確認を待っているセッション、通知、トークン使用量などをカードで確認できます。
- **サイドバー**には、セッションがある worktree と、working server に登録したリポジトリの worktree が並びます。worktree を選ぶと最後に開いたセッションに戻れます。セッションがない worktree では、新しく起動するか、履歴から過去の会話を開き直せます。
  - ウィンドウの幅が 768px 以上では、Ctrl+B（macOS は ⌘B）やパレットの「サイドバーを畳む」「サイドバーを開く」で、横並びのサイドバーを畳んだり開いたりできます。
  - 768px 未満では、トップバーのボタンやパレットの「サイドバーを開く」で、サイドバーを画面に重ねて表示します。Ctrl+B（macOS は ⌘B）で開閉でき、広げると元の横並びに戻ります。
- **コマンドパレット**は Ctrl+K（macOS は ⌘K）で開きます。worktree やセッションを検索したり、リポジトリの登録や画面の切り替えなどの操作を呼び出したりできます。
- **Chat** では、フォルダーに属さないチャットを開けます。Just Chat を利用できる working server があると、サイドバーとコマンドパレットに表示されます。
- **セッション画面**では、タブで会話を切り替え、メッセージの送信や、権限の確認・質問・プランへの応答ができます。会話は Markdown で表示し、ツールの呼び出しと結果は必要なときに展開できます。
- **Git グラフとファイル**は、セッション画面で開けます。Git グラフではブランチやコミットの関係をたどれます。ファイルパネルではフォルダーの中を見て回り、テキストや画像を開けます。書き込み可能なテキストは編集して保存できます。
- **ターミナル**は、権限 `terminal` を持つ組み込みプラグイン（今は試験用の `plugins/gpui-terminal-test`）から、セッション画面のパネルに開きます。セッションのフォルダーのログインシェルを操作できます。gasho-hub と gasho-daemon が端末に対応している必要があります。
- **端末**では、登録済みのブラウザや working server を検索し、名前の変更や登録の取り消しができます。登録コードの発行、対応する gasho-hub と gasho-daemon の更新、この端末からのログアウトもここから行います。
- **プラグイン**では、gasho-hub に入っているプラグインの有効・無効、更新、削除、設定（gasho-hub が保存するもの）と、GashoPlugins のカタログからの検索・追加ができます。プラグインの画面や gasho-daemon 側の部品は、このアプリでは動かしません。
- **設定**では、この端末で使う会話の文字サイズと、新しい Claude Code セッションで使う既定のモデル・Effort を選べます。アプリ、gasho-hub、各 working server の gasho-daemon のバージョンをまとめてコピーできます。

### 接続と設定の保存

アプリは gasho-hub の `/api/` と `/ws/client` に直接つなぎます。覚えた URL で gasho-hub が見つからない場合は、`/.well-known/gasho-hub` で接続先を探します。起動時に保存した登録を確認し、無効になっていれば登録画面に戻ります。最後に開いていた worktree とそのセッションは、次に起動したときに開き直します。その worktree が無くなっていたり、working server がつながっていなかったりするときは、ホームを開きます。ログアウト後も URL と会話の文字サイズ、サイドバーの状態（最後に開いていた worktree を含む）は残ります。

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

### フォント

UI は、Web 版と同じ Gen Interface JP（Inter と Noto Sans JP を合わせたフォント。SIL OFL 1.1）で出します。[配布元](https://github.com/yamatoiizuka/gen-interface-jp)の v0.8.0（Web 版が使う npm の `gen-interface-jp` と同じ版）の `GenInterfaceJP-Regular.ttf`・`-Medium.ttf`・`-SemiBold.ttf` を `assets/fonts/` に置き、プログラムに埋めています（`src/ui/fonts.rs`）。使用許諾の文面は `assets/licenses/gen-interface-jp-OFL.txt` にあり、リリースのアーカイブにも入ります。

等幅の欄（`MONO`）の中のかな・漢字・全角の文字も、Gen Interface JP で出します。GPUI の代わりのフォント（fallbacks）では、アプリに足したフォントを指せないためです。

### アイコンと Windows の exe、macOS の Dock、Linux のタスクバー

アプリのアイコンは、Web 版のホーム画面のアイコンと同じ Noto Emoji の 🙏（SIL OFL 1.1）です。元の絵 `assets/icon/icon-512.png` は Gasho.Web の `apps/web/public/icons/icon-512.png` そのままで、Windows の `assets/icon/gasho.ico` は、それを手の所で切り詰め、16・32・48・256 px で描いたものです（作り方は `assets/windows/gasho.rc` にある）。使用許諾の文面は `assets/licenses/noto-emoji-OFL.txt` にあり、リリースのアーカイブにも入ります。

Windows では、`build.rs` が `assets/windows/gasho.rc` を `embed-resource` で exe にリンクします。ID 1 のアイコン（GPUI がウィンドウとタスクバーに使う）と、エクスプローラーのプロパティの「詳細」に出る版の情報（製品名 `Gasho`、版は `Cargo.toml` の `gasho-gpui` のもの）が入ります。リリースのビルド（`--release`）はコンソール窓を出さない GUI のアプリになり、`cargo run` の開発時は今までどおりコンソールに出します。macOS と Linux では、`build.rs` は何もしません。

macOS と Linux では、起動したときにアプリがアイコンを出します（`src/app_icon.rs`）。手の所で切り詰めた絵を、Linux 用の `assets/icon/icon-256.png` と、Apple のアイコンの余白（1024 の中に 824）に合わせて 205 px で真ん中に置いた macOS 用の `assets/icon/icon-mac-256.png` にしてあります（作り方は `REUSE.toml` の注にある）。

- macOS：`NSApplication` の `setApplicationIconImage:` で、Dock とアプリの切り替えのアイコンを `icon-mac-256.png` にします。`.app` の形では配らないので、Finder での実行ファイルのアイコンは標準のままです
- Linux：窓の `app_id`（Wayland）と `WM_CLASS`（X11）は `gasho-gpui` です。シェルがそれに合う `.desktop` からアイコンを引けるよう、`$XDG_DATA_HOME`（無ければ `~/.local/share`）の `applications/gasho-gpui.desktop`（`Exec` は今の実行ファイルの場所、`Icon=gasho-gpui`、`StartupWMClass=gasho-gpui`）と `icons/hicolor/256x256/apps/gasho-gpui.png` を書きます。どちらも、無いときと中身が違うとき（実行ファイルを動かしたときなど）だけ書きます。書けなくても、アプリはそのまま動きます。`.desktop` が入ると、アプリの一覧にも Gasho が出ます。消すときは、この 2 つのファイルを消します

### libc と mio を留めている理由

`Cargo.lock` では、libc を 0.2.189 に、mio を 1.2.4 に留めています。

- `gpui` が使う xattr 0.2 は libc の `ENOATTR` を使います。`ENOATTR` は libc 0.2.190 で消えたので、libc が 0.2.190 以上になると、Linux で build できなくなります
- mio 1.2.5 は libc 0.2.190 以上を求めます。mio を上げると、libc も一緒に上がります

`cargo update` のあとは、この 2 つが上がっていないかを確かめてください。

## 配り方

4rtofl/Gasho.Daemon と同じ形で、4rtofl/Gasho.Epic の main の submodule `Gasho.GPUI` が指すコミット（gitlink）から GitHub Releases に公開します（4rtofl/Gasho.Epic#232）。main に PR が入っても、Gasho.Epic の PR がマージされて gitlink が進むまでは公開しません。公開したリリースは、`https://gasho.4rtofl.org/gpui/` の Worker（[infra/install](infra/install/README.md)）が返します。`/gpui/latest.json` が最新のリリースの `manifest.json`、`/gpui/<版>/manifest.json` がその版のもの、`/gpui/<版>/<アーカイブ>` がその版のアーカイブです。

- `.github/workflows/release.yml` は `workflow_dispatch` で起動します（4rtofl/Gasho.Epic の `infra/release-trigger` の Worker が 15 分ごとに起動する。Actions の画面から手でも起動できる）。`scripts/release.ts` が gitlink を読み、版を決めます。gitlink が読めないときは止まります
- 版は main にコミットしません。gitlink のコミットにそのままタグ `gpui-v<版>` を付け、タグだけを push します。版はビルドの前に `Cargo.toml` と `Cargo.lock` の `gasho-gpui` に書き込むだけなので、main のソースの版は古いままです（タグが優先）。PR でも版を変えません
- 版の `x.y` は、4rtofl/Gasho.Epic の `versions.json` の系列に揃えます。最初のリリースと、系列が上がったときは `<系列>.0`。系列が同じなら、前のタグから gitlink のコミットまでに `src`・`Cargo.toml`・`Cargo.lock` などが変わったときだけ `z` を 1 上げます。系列が前のタグより古いときや、`versions.json` が読めないときは止まります
- 前のタグが gitlink のコミットの祖先でないとき（gitlink がタグより古いとき）は、何も公開せずに成功で終わります
- gitlink のコミットがこの仕組みより前のとき（その `scripts/release.ts` が `GASHO_GITLINK_URL` を読まないとき）も、何も公開せずに成功で終わります。plan のあとの job は gitlink のコミットのスクリプトを動かすので、古いものだと版を main にコミットしてしまうためです
- リリースの本文には、前のタグからの PR と、わかれば gitlink を進めた Gasho.Epic の PR とその Issue を書きます
- タグを push したのに公開できなかった版は、次の起動でその版だけを公開します
- マシンごとに、その OS のランナーで `scripts/native.ts` が `cargo build --release --locked` します。`scripts/pack.ts` が `dist/release/` に次のファイルを作り、`scripts/check-release.ts` が大きさ・SHA-256・中身を確かめます。`gasho-gpui.exe` は PE のヘッダーとリソースを読み、サブシステムが GUI であること、版の情報（製品名 `Gasho` と版）と ID 1 のアイコンがあることも確かめます
  - `gasho-gpui-darwin-arm64.tar.gz`・`gasho-gpui-linux-x64.tar.gz`（`gasho-gpui` と、同梱のフォントとアイコンの使用許諾 `licenses/gen-interface-jp-OFL.txt`・`licenses/noto-emoji-OFL.txt` が入る）
  - `gasho-gpui-windows-x64.zip`（`gasho-gpui.exe` と、同じ 2 つの使用許諾が入る）
  - `manifest.json`（版と、ファイルごとの名前・SHA-256・大きさ）
- アーカイブには provenance（artifact attestations）を付けます。`gh attestation verify <アーカイブ> -R 4rtofl/Gasho.GPUI` で確かめられます

要る設定は次の 1 つです（タグは `GITHUB_TOKEN` で push するので、deploy key は要りません）。

- Variable `GPUI_PRERELEASE`：`true` の間は pre-release として公開します

スクリプトは Node.js 24 だけで動きます（npm のパッケージは使いません）。

```sh
node --test scripts/*.test.ts     # スクリプトのテスト（CI の scripts）
node scripts/native.ts            # このマシンの分を native/ に build する
node scripts/pack.ts              # native/ の分から dist/release/ を作る
node scripts/check-release.ts     # dist/release/ を確かめる（3 つのマシンの分が要る）
node scripts/release.ts plan      # 次に公開する版を見る（gh が要る。GASHO_GITLINK_URL で gitlink を、GASHO_VERSIONS_URL で versions.json を差し替えられる）
```
