<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Gasho と Gasho Canary

Gasho.GPUI は、1 つのコミットから 2 つのアプリを組みます（[4rtofl/Gasho.Epic#1016](https://github.com/4rtofl/Gasho.Epic/issues/1016)、[4rtofl/Gasho.GPUI#630](https://github.com/4rtofl/Gasho.GPUI/issues/630)）。

- **Gasho**：正規版です。`cargo build` で組みます。trial の機能は 1 つも持ちません
- **Gasho Canary**：試す人のための版です。cargo の feature `canary` を付けて組みます（`cargo build --features canary`）。trial の機能を持ちます

どちらで組むかは、組むときに決まります。アプリの中に Beta と Stable の切り替えや「Beta 機能」の画面はありません。gasho-hub の `features` の `beta`、`beta.set`、`server.channel.set` も送りません。gasho-hub が送る `beta` は読まずに捨てます。

## 2 つのアプリで違うもの

2 つは 1 台の機械に並べて入れ、同時に動かせます。名前・ID・設定の置き場が違うので、片方の設定や窓がもう片方とぶつかりません。どちらも同じ gasho-hub につなげます。

| | Gasho | Gasho Canary |
| --- | --- | --- |
| 名前（窓の題、通知、デスクトップのエントリー、Windows の製品名） | `Gasho` | `Gasho Canary` |
| 窓の `app_id`（Wayland）・`WM_CLASS`（X11）、デスクトップのエントリーとアイコンの名前 | `gasho-gpui` | `gasho-gpui-canary` |
| macOS の bundle id（`.app` の `CFBundleIdentifier` と署名の identifier。`Gasho.app` と `Gasho Canary.app` のもの。tar.gz の裸の `gasho-gpui` の署名の identifier は、どちらも `org.4rtofl.gasho-gpui`） | `org.4rtofl.gasho-gpui` | `org.4rtofl.gasho-gpui-canary` |
| Windows の通知の送り元の ID（AppUserModelID。`HKCU\Software\Classes\AppUserModelId` の下の鍵の名前） | `org.4rtofl.gasho-gpui` | `org.4rtofl.gasho-gpui-canary` |
| 設定ファイル（`gasho/` の下） | `gpui.json` | `gpui-canary.json` |
| 自分の新しいリリースを調べる先（[自己更新](self-update.md)） | `/gpui/stable/latest.json` | `/gpui/latest.json` |
| リリースのタグ | `gpui-stable-v<版>` | `gpui-v<版>` |
| 「GPUI アプリのリリースを開く」が開くページ（アプリが Gasho サーバーより古いときと、一覧を読めなかったとき） | タグが `gpui-stable-v<メジャー版>` で始まるリリースの一覧 | `releases/latest` |
| Linux のパッケージの名前と、入れたあとのコマンドの名前（いま配るのは Gasho Canary だけ） | `gasho` | `gasho-canary` |
| アイコン | `assets/icon/` | `assets/icon-canary/`（色相を回した仮の絵） |

値は `crates/core/src/edition.rs` にまとまっています。Windows の exe の名前とアイコンは、`build.rs` が `CARGO_FEATURE_CANARY` を見て選びます。

### Gasho Canary を初めて開いたとき

Gasho Canary は、自分の設定ファイル（`gpui-canary.json`）がまだ無く、同じフォルダーに Gasho の `gpui.json` があれば、それを写して始めます（`config::inherit`）。同じ gasho-hub に、同じ端末の登録のままつながります。写すのは 1 度だけで、そのあとは自分のファイルだけを使います。Gasho の `gpui.json` は変えません。`GASHO_GPUI_CONFIG` でファイルを指したときは写しません。

同じ端末の登録で 2 つのアプリがつながると、gasho-hub は両方の接続を受け付け、どちらにも snapshot と更新を送ります。ただし、次の 2 つは端末ごとにまとまります。

- どちらかのアプリが前に出ていれば、もう片方が裏にあっても、その端末には Web Push の通知が飛びません
- 操作の記録の「誰が」は同じ端末名になり、Gasho と Gasho Canary の区別はつきません

### Linux のデスクトップのエントリー

Gasho Canary は、`gasho-gpui-canary.desktop` とそのアイコンを置きます。前のリリース（1 つのアプリだったころ）が置いた `gasho-gpui.desktop` が、Gasho Canary と同じ実行ファイルを指しているときは、それとそのアイコンを消します（`app_icon::remove_replaced`）。別の場所に入れた Gasho のエントリーは残します。

apt・dnf・pacman・Homebrew のパッケージは、自分のエントリーを持つので、そこから動くアプリは置きません。前に置いたエントリーの実行ファイルがもう無ければ、それとアイコンを消します（`app_icon::remove_gone`）。残すと、同じ名前のパッケージのエントリーより先に使われ、何も開かなくなるためです。AppImage のエントリーは、AppImage のファイルを指します。エントリーには `TryExec` があるので、実行ファイルを消すと、メニューに出なくなります。

apt・dnf・pacman のエントリーは `/usr/share` にあり、アプリの置くものと同じ名前なので、メニューには利用者のフォルダーのほうだけが出ます。パッケージのエントリーがあるマシンでは、tar.gz や AppImage から動くアプリは、自分を指すエントリーとアイコンを消し、新しく置きません（`app_icon::make_way`）。別の場所のアプリを指すものは残します。パッケージを取り除いたあとは、次に開いたときに置き直します。

Homebrew のエントリーとアイコンは、アプリの置くものと同じ `~/.local/share` にあるので、`gasho-gpui-canary-homebrew` という別の名前にしています（`scripts/app.ts` の `homebrewId`）。Homebrew は、置き先にファイルがあると入れるのをやめるためです。tar.gz や AppImage のアプリも残っているあいだは、メニューに 2 つ出て、それぞれのアプリを開きます。

## trial の機能の分け方

trial の機能（gasho-hub の Beta の機能だったもの）は、Gasho Canary だけが持ちます。分け方は 2 つあります。

1. **Canary だけのモジュール**：機能が丸ごと 1 つのモジュールにまとまるものは、そのモジュールを `#[cfg(feature = "canary")]` で Gasho Canary だけに組みます。Stable の画面のファイルは、`src/ui/trial.rs` の関数（`src/ui/trial/stable.rs` と `src/ui/trial/canary.rs`）を呼ぶだけで、どちらのアプリかを見ません
2. **ビルドで決まる定数**：画面のあちこちに枝が散っている機能は、`crates/core/src/trial.rs` の定数（`crates/core/src/trial/stable.rs` では `false`、`crates/core/src/trial/canary.rs` では `true`）で分けます。ソースは共通のファイルに残します。各機能の判定（正規版にする・廃止する）の PR で、Canary だけのファイルへ移すか、消します

| 機能 | 分け方 | Gasho Canary にあるもの |
| --- | --- | --- |
| scheduled-messages | Canary だけのモジュール（`ui/scheduled.rs`・`ui/dialogs/schedule.rs`） | 入力欄の「＋」の「メッセージを予約」と、予約したメッセージの一覧 |
| session-account-switch | Canary だけのモジュール（`ui/dialogs/switch_account.rs`） | 入力欄の「＋」の「アカウントを切り替え」 |
| tab-shortcuts | Canary だけのモジュール（`ui/shortcuts.rs`） | Ctrl+Tab・⌘1〜⌘9 でタブを移る、⌘N・⌘, のキー |
| tab-question-bubble | Canary だけのモジュール（`ui/question_bubble.rs`・`question_bubbles.rs`） | 質問を待つセッションのタブの下の「✋質問」 |
| add-repo | Canary だけのモジュール（`ui/sidebar/add_repo.rs`） | サイドバーの「リポジトリを追加」のボタンとパネル（登録・clone・読めないリポジトリの登録の解除）と、worktree の行のメニューの「登録を外す…」。「リポジトリの登録」のダイアログは開かない |
| week-pace | Canary だけのモジュール（`ui/week_pace.rs`） | セッションのフッターの詳しい表示の、週の上限の棒の縦線（今が週のどこか）と「現在：7日中3日目」 |
| more-images | Canary だけのモジュール（`ui/more_images/`）と、定数 `MORE_IMAGES` | ファイルのパネル・Claude が送ったファイル・添付の AVIF・ICO（いちばん大きい絵）・TIFF（1 ページめとページ数）・HEIC の表示。TIFF は、macOS では OS の機能（ImageIO）で、ほかの OS では GPUI で読むので、読める種類は macOS のほうが多い。HEIC を読むのは macOS だけで、ほかの OS では、表示できないわけを出す。ページで動くアプリ（wasm32）では、AVIF も同じ |
| animated-images | Canary だけのモジュール（`ui/animated_image.rs`） | 2 コマ以上の GIF と WebP を会話の中で動かす。大きく見る表示とファイルのパネルの、停止・コマ送り・「3 / 24」 |
| text-encoding | Canary だけのモジュール（`ui/files_panel/encoding.rs`） | ファイルのパネルで、Shift_JIS・EUC-JP・UTF-16 のテキストを出し、文字コードの名前を押すと選び直せる（`file.get` の `encoding`。`canReadFileEncodings` を言う gasho-daemon にだけ送る）。UTF-8 でないファイルは見るだけ |
| code-highlight | Canary だけのモジュール（`ui/highlight.rs`） | ファイルのパネルと会話のコードの、言語ごとの色分け |
| file-viewer | Canary だけのモジュール（`ui/file_viewer.rs`・`ui/file_viewer/`） | ファイルのパネル・Claude が送ったファイル・会話の添付の、画像のほかのファイルを、窓全体の Viewer で開く。中身を読み解く処理は、同じ実行ファイルを `--read-file` で起動した別のプロセスで動かす。JSON と JSONL は、項目を開閉できる木の形で見せる。ファイルのパネルでも同じ木を見せ、gasho-daemon が送った文字（1MB まで）をアプリの中で読む。Mermaid のフローチャートとシーケンス図は、`.mmd` のファイルと、会話や Markdown の中の `mermaid` のブロックを図で見せ、PNG で保存できる。図の文はどこでも別のプロセスで読む。Jupyter Notebook（ipynb）は、セルに分けて、Markdown・コード・結果（文字・画像・エラー）を見せる。ファイルのパネルでも同じ形で見せ、gasho-daemon が送った文字（1MB まで）をアプリの中で読む。圧縮ファイル（zip・tar.gz・7z）は、中のファイルの一覧を見せ、押したファイルを `--take-file` で起動した別のプロセスで取り出して、同じ Viewer で開くか保存する。3D モデル（stl・obj・glb）は、アプリが CPU で画像に描いて出し、向きと大きさを変えるたびに描き直す。PDF（`hayro`。Gasho Canary のビルドにだけ入る）は、そのプロセスを開いている間動かし続け、見えているページの近くだけを、表示の倍率で描かせる。電子書籍（EPUB）は、目次と、選んだ章の本文と画像を出す（`ui/file_viewer/book.rs`・`ui/file_viewer/epub/`）。Excel のファイル（xlsx・xls）は、シートごとに表で見せる。CSV と TSV は、1 行めを見出しにした表で見せ、見出しを押すと並べ替わる。ファイルのパネルでも同じ表を見せ、gasho-daemon が送った文字（1MB まで）をアプリの中で読む。SQLite のデータベース（db・sqlite・sqlite3）は、表の一覧と、選んだ表の行を見せる。行は 1,000 行ずつ、見えている所の近くだけを読む。Word のファイルも、そのプロセスで PDF に変えて同じように見せる。docx（`docxide-pdf`）は Word に近い見た目で出し、doc（`docboss-doc`）は文字と表だけを出して、元の見た目と違うことを枠の下に書く。PowerPoint のファイルも PDF に変え、スライドを 1 枚ずつ見せて、← → と前後のボタンで移る。pptx（`rpptx`）は PowerPoint に近い見た目で出し、ppt はスライドごとの文字だけを出して、同じように枠の下に書く。フォント（ttf・otf・woff2）は、名前・太さ・作った人・ライセンスの記載と、字の見本を見せる。フォントは gpui に登録せず、読み取った輪郭を図形として描く。メール（eml・msg）は、件名・差出人・宛先・日時・本文と添付の一覧を見せ、添付は圧縮ファイルの中のファイルと同じように開くか保存する。HTML のメールは文字だけにし、外の画像は読みに行かない。音声のファイル（mp3・wav・m4a・flac）は、波形を出して再生する。m4a のうち、HE-AAC と 3 チャンネル以上の AAC は再生できない。Linux では、再生するときに `libasound.so.2` を読み込む（無くても、アプリは起動する）。動画のファイル（mp4・mov・webm）は、全部を読み終える前に再生を始め、Claude が送ったものは会話の中に最初の画面と長さを出す。H.264 の映像は OS の機能（macOS の VideoToolbox と Windows の Media Foundation）で復号するので、Linux では再生せず、「別のアプリで開く」を出す。ページで動く Gasho Canary（[web-host.md](web-host.md)）は、別のプロセスを起動できないので持たない |
| header-toolbar | Canary だけのモジュール（`ui/session_header.rs` と `ui/session_header/`） | セッションの上のヘッダーを、高さ 44px の 1 行にする（リポジトリとブランチ・文字のある状態のバッジ・最終更新と費用・パネルを開くボタン）。ボタンはアイコンだけで、名前と説明は吹き出しに出す。プラグインがまとまり（plugin API 2.3 の `sessionPanelGroups`）に入れたパネルは、1 つのボタンにまとめて一覧から開く。端末・フォルダー・既定でないアカウントは、リポジトリとブランチの吹き出しに出し、セッションの名前と PR のリンクは出さない。Gasho のヘッダーは今と同じ（`session_tabs::render_header`） |
| header-island | Canary だけのモジュール（`ui/session_header/island.rs`・`ui/settings/island.rs`） | 設定の「表示」の「ヘッダーを Dynamic Island にする」をオンにすると、セッションの上のヘッダーの行をなくし、会話の上の中央に egpui の Dynamic Island を重ねる。ふだんはエージェントの印と「＋」だけで、ポインターを乗せると開き、離して 250ms でたたむ。「＋」を押して開くと「×」まで開いたままになる。まとめたボタン・複数のリポジトリ・狭いときの「…」は、島が一覧に変わる。端末ごとの設定（`islandHeader`）で、最初はオフ。Gasho は値を保つだけで、設定にもヘッダーにも出さない |
| theme-setting | Canary だけのモジュール（`ui/settings/themes.rs`・`ui/theme/builtin.rs`） | 設定の「表示」の「テーマ」（Gasho（標準）・ライト・ayu Dark・VS Code Dark 2026・Tokyo Night・Discord）。テーマのプラグインの値は画面の色に当てない |
| display-language | Canary だけのモジュール（`ui/settings/language.rs`）・選べる言語の並び `LANGUAGES` | 設定の「言語」（toki pona を含む 33 言語と、OS の設定に合わせる）。アラビア語とヘブライ語では、画面の並びが左右逆になる。画面の文は `locales/<言語>/` の訳のファイルから引き、中国語の字は OS のフォントで出す。ページで動く Gasho Canary（[web-host.md](web-host.md)）は、OS のフォントを使えないので、字を持つフォントが無いヒンディー語・ベンガル語・タイ語（`NOT_ON_WEB`）を除いた 30 言語にする。Gasho はいつも日本語 |
| sidebar-tiles | Canary だけのモジュール（`ui/sidebar/tiles.rs`・`ui/settings/item_look.rs`） | サイドバーの上の項目を、アイコンだけのタイルで出す設定（設定 › サイドバーの「サイドバーの項目の表示」）と、そのタイル |
| integrated-browser | Canary だけのモジュール（`browser`・crate `gasho-gpui-protocol` の `browser`・`ui/browser_panel.rs`・`ui/dialogs/browser_data.rs`）、`asks_for_browser`・定数 `INTEGRATED_BROWSER` | セッションのヘッダーの地球のボタンと、会話の横のパネルに出る、working server で動くブラウザー。ページの要素に付けるコメントと、会話に添付するページの画像と Console、エージェントが操作しているあいだのカーソルと、操作を代わる・返すボタンもここにある。指で使う端末（iPhone・Android）には、サイトを開く許可のカードのほかは出さない。セッションの起動でブラウザーの道具を頼むのは `asks_for_browser`（`session.launch` の `browser`。`canLaunchBrowser` を言う gasho-daemon にだけ送る）、サイトを開く許可のカードは定数 `INTEGRATED_BROWSER` |
| g2rusl | Canary だけのモジュール（`ui/g2rusl.rs`・`reply_visual/cards.rs`）と `asks_for_g2rusl`・crate `g2rusl`・`cpal` | 返答の札（`[g2:…]`）の場所に描く、動かせるカード（`session.launch` の `g2rusl`。`canLaunchG2rusl` を言う gasho-daemon にだけ送る）。Gasho では札の行のまま。カードの音は `ui/sound_output.rs` が鳴らす。macOS と Windows は crate `cpal` で、Linux は鳴らすときに `libasound.so.2` を読み込んで鳴らす（無くても、アプリは起動する）。ページの中（wasm32）では鳴らさず、機器が無いときと同じ文を出す。カードの立体は CPU で絵にして（`reply_visual/model.rs`）、会話の上に重ねる |
| g2rusl（回答を簡略化） | Canary だけのモジュール（`ui/simplify.rs`） | 入力欄のツールの一覧の、区切り線の下、オーケストレーションの上に出す「回答を簡略化」（`session.input` の `simplify`）。working server の `features` は見ず、`operations` に `simplify` のあるエージェントのセッションにだけ出す |
| server-setup | Canary だけのモジュール（`server_setup`・`ui/trial/server_setup.rs`・`ui/trial/server_setup/`） | 登録も設定も無く、gasho-daemon の直接の通り道（direct-connect）も開いていない端末で初めて開いたときの、サーバーセットアップ（4rtofl/Gasho.Epic#2166）。SSH でマシンを足し、選んだ 1 台に gasho-hub を、各マシンに gasho-daemon を入れて、アプリも登録する。登録は、中継サーバーのマシンの `gasho-hub devices` に載っていることを SSH で確かめてから完了にし、載っていなければ取り消す（gasho-daemon は止める）。中継サーバーに Tailscale でつなぐときは、gasho-hub を新しく入れる前に、`hub.env` へ `GASHO_ALLOW_NETS=lan,tailscale` を書く。すでに動いている gasho-hub は、更新も起動し直しもせずにそのまま使う。`GASHO_ALLOW_NETS` がすでにあれば変えず、つなぐのを断られたら、書き足す設定を画面に出す（4rtofl/Gasho.Epic#2245）。続けて、エージェント・Git・GitHub CLI を入れ、ログインする（`setup.*`。`canSetUpTools` を言う gasho-daemon にだけ送る）。SSH は、この機械の `ssh` を動かし、`ssh` が聞くことは、`SSH_ASKPASS` で起動した同じ実行ファイルが受けて、動いているアプリに聞く。つないだマシンは、設定の隣の `gpui-canary.machines.json` にだけ残す。Windows のマシンには、SSH では gasho-daemon を入れない。中継サーバーに選ぶと、GitHub のリリースの `gasho-hub-windows-x64.exe` を利用者が入れる案内を出し、そのマシンの gasho-hub が答えることを SSH で確かめてから先へ進む（4rtofl/Gasho.Epic#2169）。Gasho と、ページ（[web-host.md](web-host.md)）と Android（[android-host.md](android-host.md)）で動く Gasho Canary は、今までどおり登録の画面から始まる。足したマシンの接続先は、設定の「端末」（devices-in-settings）でも使う |
| quick-setup | Canary の macOS・Linux・Windows だけのモジュール（core の `server_setup/this_machine.rs` と、OS ごとの `server_setup/this_machine/`、`ui/trial/server_setup/quick.rs`。Gasho には無く、Android とページの Gasho Canary は `no_quick.rs`） | 「セットアップの方法」で選ぶ、1 台だけで使い始めるクイックセットアップ（4rtofl/Gasho.Epic#2167）。登録コードもアドレスも聞かず、このマシンの gasho-daemon の直接の通り道（direct-connect）を開いてつなぎ、エージェント・Git・GitHub CLI を入れる。用意する順番は、①通り道が開いていればそのままつなぐ、②中継サーバーに登録済みなら、登録を変えずに、その中継サーバーの登録の画面へ進む、③入っていれば `gasho-daemon direct enable`（止まっていれば常駐を起動し直す）、④入っていないか、`direct` を知らない古い版なら、アプリに同梱の版（4rtofl/Gasho.Epic#2168。入っている版より新しいときだけ）か、配布元の install.sh（Windows は install.ps1）で入れてから ③、⑤通り道が開くのを 30 秒まで待つ。開かなければ、わけと「もう一度」を出す。常駐には、ログインシェルの PATH（Windows はアプリの PATH）を渡す。登録していないアプリが、止まっている gasho-daemon（`direct.json` が有効で、通り道が無い）を見つけたときは、起動し直すボタンを出す。あとからサーバーセットアップで中継サーバーを作ると、このマシンも一緒に登録して、見出しと設定を引き継ぐ。Windows でも、管理者の権限は要らない（4rtofl/Gasho.Epic#2169）。MSI で入れたアプリは、開いたときとサインインのときにも、同梱の gasho-daemon を入れるか、新しくする（`server_setup/msi.rs`、[release.md](release.md)） |
| update-together | Canary だけのモジュール（`trial/update_together.rs`・`ui/trial/update_together.rs`・`ui/app_update/together.rs`） | 「すべて更新」が、Gasho サーバー・working server・Senju・このアプリの全部を同時に更新し、終わるまでウィンドウ全体を覆うパネルで操作を止める（4rtofl/Gasho.Epic#1979）。マシンごとの更新と、このアプリだけの更新も、同じパネルで進める。確かめのダイアログとパネルは、マシンごとに 1 行にまとめる。Senju のカードの「→ バージョン」と「…」の「バージョン に更新」（`senju.update`）は、`SenjuInfo.update` を言う gasho-senju と `latest.senju` を言う gasho-hub でだけ出す。Gasho は、今と同じに Gasho サーバーと working server を順に更新する |
| orchestration | Canary だけのモジュール（`trial/orchestration.rs`・`trial/orchestration/settings.rs`・`trial/orchestration/handoff.rs`・`trial/orchestration/subtasks.rs`・`trial/orchestration/trust.rs`・`ui/launcher/orchestration.rs`・`ui/settings/orchestration.rs`・`ui/settings/orchestration/limits.rs`・`ui/composer/handoff.rs`・`ui/composer/trust.rs`・`ui/rerouted.rs`・`ui/trial/subtasks.rs`・`ui/trial/subtasks/`・`ui/session_tabs/subtask_tab.rs`） | 新しいセッションの開始画面の「オーケストレーション」の切り替えと、司令塔のモデルの選択（`session.launch` の `orchestration` と `model`）。切り替えは `canLaunchOrchestration` を言う gasho-daemon でだけ、Qwen Code のほかのエージェントに出す（gasho-daemon は Qwen Code を司令塔にしない）。Claude Code のほかのモデルは `canLaunchAgentModel` を言う gasho-daemon でだけ出す。サイドバーとタブの「＋」のメニューの「オーケストレーションで起動…」は、そのフォルダーで、切り替えをオンにした開始画面を開く。設定の「オーケストレーション」で、既定の司令塔・役割を受け持つモデルと Effort・モデルの特徴を変える（`orchestration.set`）。`ServerInfo.orchestration` を言う gasho-hub と `orchestrationDefaults` を言う gasho-daemon がつながっているときだけ変えられ、無ければ更新が要ることを出す。司令塔を決めていないときは、`orchestrationDefaults` の `commander` を、開始画面がはじめに選ぶ。`orchestrationDefaults` に `limits` があるときは、設定に「利用枠が少ないとき」の割合を出し、利用枠が少なくなった司令塔の会話（`SessionInfo.handoff`）の入力欄の枠の上に、引き継ぐモデルを選ぶカードを出す（`session.handoff`）。返事を待つあいだに別の会話へ移っていたときは、失敗の理由と `warning` を、セッションの名前を添えて画面の上に出す。任せた作業のフォルダーが Claude Code で信頼されていないときは（`SessionInfo.trustRequests`）、同じ枠の上に、フォルダーのパスと Claude Code の注意書きを全部見せて、信頼して始めるかを確かめるカードを、確認ごとに出す（`session.trustFolder`）。Canary だけが `app.features` で `session.trustFolder` を言い、言うアプリが無いあいだ、gasho-daemon は確かめを待たずにその作業を失敗にする。カードのどちらのボタンも主のボタンにせず、自動でフォーカスもしない。答えたカードは、子の起動が終わるまで残す。注意書きが変わって尋ね直されたときは、新しいカードにそう出し、カードが無くなったあとの失敗の理由と `warning` は、子の名前を添えて画面の上に出す（4rtofl/Gasho.Epic#2185）。別のモデルに替わった Worker の会話（`SessionInfo.rerouted`）では、見出しの下に、替えたモデルと理由を出す。`orchestration_delegate` で任された子（`SessionInfo.subtask`）は、司令塔と同じ worktree のタブの列に通常のタブでは出さず（固定した子と、司令塔の無い子は出す）、司令塔の会話の「任せた作業」の欄に出す。通常のタブで出さない子の「応答が終わりました」と「入力を待っています」の通知は、サイドバーの鐘と Home に出さず、既読にする（権限の確認・質問・計画の承認・エラーは出す）。欄の「開く」で、子の会話を右のパネルに開き、そこで質問や許可に答え、「止める」（`session.interrupt`）と「全画面で開く」ができる。パネルに開いている子の通知は、メインの画面で開いたセッションと同じに既読にする。子が答えを待っているあいだは、どれも既読にしない。作業中と確認待ちの子は、自分の worktree の子も含めて、固定したタブと同じ短い形で、司令塔のタブのすぐ右に出す（4rtofl/Gasho.Epic#2083）。確認待ちの子を先に、そのあと起動した順に 3 つまで並べ、残りは「+5」のようにまとめて、押すと一覧を出す。押した子の会話は、司令塔の会話の右のパネルに開く。全画面で開いている、司令塔と同じ worktree の子は、終わっていても 3 つの中に出す（4rtofl/Gasho.Epic#2072）。どれも司令塔のタブと一緒に動き、子だけではドラッグできず、覚えるタブの順に入らない。タブを移るキーと、セッションを消したあとに開くタブは、見えている並びの順に選び、全画面で開いていない子は数えない。この短いタブの子を消したときは、司令塔を開く。司令塔の返答が終わると、使ったスキルの上の「任せたエージェント」に、そのターンで任せた子と `orchestration_collect` で結果を受け取った子を並べ、そこから同じパネルに開く（4rtofl/Gasho.Epic#2071）。ターンの途中と、会話の全体を出す画面では、任せた所の行（「3 件を任せた」）から開く |
| settings-modal | Canary だけのモジュール（`ui/settings/modal.rs` と `ui/settings/modal/`）。各項目のカードの枠は、`ui/trial.rs` の定数 `SETTINGS_MODAL` で外す | 設定を、開く前の画面の上に Modal で開く（狭い窓と指で使う端末では画面いっぱい）。エージェントごとの分類は、「既定」の 1 つの画面にまとめ、モデルは API の価格の出る一覧から選ぶ |
| devices-in-settings | Canary だけのモジュール（`trial/machines.rs`・`ui/settings/machines.rs`・`ui/trial/server_setup/over.rs`）と、定数 `DEVICES_IN_SETTINGS` | 端末の画面を、設定の分類「端末」にする（4rtofl/Gasho.Epic#2165）。サイドバーの「端末」と、設定の「バージョン」は無くし、更新があるときの札は「設定」に出す。上に Gasho App、その下に、マシンを 1 台 1 行で並べる。同じマシンの gasho-daemon・gasho-senju・gasho-hub は、それぞれが送る印（`host.mark`）でまとめる。印を送らない古いものは、別の行になる。行を押すとマシンのページが開き、エージェント・Git・GitHub CLI の導入とログイン（`setup.*`）、画面の操作、接続とバージョンを出す。SSH で足したマシンのホスト名と「Daemon を起動し直す」は、足したアプリでだけ出す。接続先もパスワードも gasho-hub に送らず、パスワードは残さない。指で使う端末・ページ・Android には「マシンを追加する」を出さない。この画面と更新のパネルでは、Gasho サーバーを「中継サーバー」、working server を「マシン」と呼ぶ（Gasho と共有の文は変えず、core の `devices_text` がこの画面の文に替える）。Gasho は、今までどおりサイドバーの「端末」の画面を使う |
| monitor | Canary だけのモジュール（`trial/monitor.rs`・`ui/settings/monitor.rs`・`ui/trial/monitor.rs`。通信の型は `crates/protocol/src/monitor.rs`） | 設定の「モニタ」（「端末」の下）。選んだ working server の CPU・メモリ・GPU・ディスク・ネットワークの値と、5 分間の推移を出す。gasho-daemon が読めない項目は、その節に「読めません」と出す（GPU が無いマシンには「GPU はありません」）。見ているあいだだけ `monitor.watch` を送り、送れなければ 1 秒ごとにやり直す。10 秒のあいだ値が来なければ、更新が止まっていると出す。`canMonitor` を言う gasho-daemon にだけ送り、つながっているのに言わないものでは、更新すると見られることを出す（切れているあいだは、どの gasho-daemon でも `canMonitor` が付かないので、オフラインと出す）。gasho-daemon に直接つないだとき（direct-connect）も、同じ形で送り、同じに出す |
| sidebar-items | 定数 `SIDEBAR_ITEMS` | サイドバーの項目の並べ替え・隠す・「その他のツール」 |
| unified-accounts | 定数 `UNIFIED_ACCOUNTS` | working server ごとにまとめたアカウントの一覧 |
| prompt-tools | 定数 `PROMPT_TOOLS` | 入力欄のツールのボタン（Ultracode と Fast） |
| prompt-tools（どのエージェントでも） | Canary だけのモジュール（`ui/agent_tools.rs`） | ツールのボタンを Claude Code 以外のセッションにも出し、Codex の Fast（`AgentModel.fast` のモデルだけ）・Plan・ゴール・オーケストレーションを足す（`session.input` の `fast`・`plan`・`goal`・`orchestration`）。working server の `features` と、エージェントの `operations` の両方にあるものだけを出す。ゴールは次の 1 通だけに付き、選んでいるあいだはメッセージを予約できない。オーケストレーションは、チャット・Reaction の会話・任された子には出さない |
| worktree-remove-background | 定数 `WORKTREE_REMOVE_BACKGROUND` | worktree の削除を裏で進める |
| session-tab-pin | 定数 `SESSION_TAB_PIN` | タブの固定 |
| senju | 定数 `SENJU` | Senju の画面と、画面のツールの質問のカード |
| reactions | 定数 `REACTIONS` | 「自動処理」に代わる Reactions |
| reply-data-table | `asks_for_tables`・定数 `DATA_TABLES` | 表を `data-table` で書かせ（`session.launch` の `tables`。`canLaunchTables` を言う gasho-daemon にだけ送る）、表として描く |
| qwen-code | 定数 `OTHER_AGENTS`・`offers_agent` | Qwen Code のセッション |
| chat-attachments | 定数 `CHAT_ATTACHMENTS` | Just Chat の入力欄へのファイルの添付 |
| ctrl-enter-send | 定数 `CTRL_ENTER_SEND` | 設定の「一般」の「Ctrl+Enter で送信する」 |
| touch | 定数 `TOUCH` | 指で使う端末（iPhone・Android）で、画面を見えている範囲に収め、長押しでメニューを開き、入力欄に触れたときだけキーボードを出す。改行キーはいつも改行するので、「Ctrl+Enter で送信する」は出さない。指で使う端末でなければ、Canary でも今と同じ |
| github-ref-cards | 定数 `GITHUB_REF_CARDS` | 返答の Issue・PR の番号のリンクと、ポインターを置くと出るカード |
| session-stopped-reaction | `stopped_trigger`・`stopped_conditions`・`stopped_event`・定数 `STOPPED_FOLDER` | セッションが質問で止まったとき・ターンを終えたときに動く Reaction の、きっかけ・条件・フォルダー・起動の記録の文。Gasho では「この版の Gasho では読めないきっかけ」になる |
| run-log | Canary だけのモジュール（`runlog.rs` と `runlog/`。Gasho では、何もしない `runlog/none.rs` を組む）と crate `gasho-log` | 起動・切断の理由・panic・依存の crate の警告を残す実行ログ（[run-log.md](run-log.md)） |
| gassho-mode | Canary だけのモジュール（`ui/gassho.rs`・`ui/gassho/`）と、送るかどうかを決める `trial::gassho_mode` | 設定の「端末」の「Gasho App」の 🙏 を 1〜3 秒の間隔で 3 回押すと、🙏 が画面の中央に来る。長押し（Space・Enter でもよい）して離すと拍手をして、合掌モードを切り替える。Esc・「×」・ほかのウィンドウに移ったとき・設定を閉じたときは、切り替えずに閉じる。オンのあいだは、カードに「オフにする」を出す。`features` と、セッションのエージェントの `operations` の両方に `gasshoMode` があるときだけ、`session.input` と `session.launch` に `gasshoMode` を、オフのときも載せる。端末ごとの設定（`gasshoMode`）で、最初はオフ。Gasho は値を保つだけで、何も送らず、何も出さない。拍手の音は `ui/sound_output.rs` が鳴らし、機器が無いとき・ページの中（wasm32）・Android では、音なしで切り替える |
| worker-notices | Canary だけのモジュール（`ui/settings/worker_notices.rs`）と、除いてよい通知かを決める `trial::can_be_muted` | 設定の「通知」の「この端末に通知する」の「worker・子の通知」（4rtofl/Gasho.Epic#2278）。オフにすると、ほかのセッションが起動したセッション（`launchedBy` のあるもの）の「完了」と「入力待ち」をデスクトップ通知に出さない。自分が起動したセッションが一覧に残っているものは、司令塔として出す。「確認待ち」と「エラー」は、オフでも種類の設定のとおりに出す。Web Push・ホームの一覧・未読の数・ベルは変えない。端末ごとの設定（`notify.workersMuted`）で、最初はオン。Gasho は値を保つだけで、スイッチを出さず、今までどおり通知する |
| slash-commands | Canary だけのモジュール（`ui/slash_commands.rs`） | 入力欄に打った `/model`・`/effort`・`/ultracode`・`/fast`・`/usage`（`/cost`・`/stats`）を、gasho-daemon に送らずに、入力欄のボタンや使用量の詳細を押したのと同じに動かす。Gasho では今までどおり送り、gasho-daemon が断る |
| cvp-model-label | 定数 `CVP_MODEL_LABEL` | Cyber Verification Program のセッションのモデル名の後ろの「CVP」と、アカウントの一覧の行の「CVP」 |
| wasm-plugins | Canary だけのモジュール（`plugin_tree` と `plugin_tree/`・`unified_diff`・`plugin_views`・`plugin_host`・`plugin_drafts`・`session_list`・`ui/plugin_view.rs` と `ui/plugin_view/`・`ui/sidebar/plugin_list.rs`・`ui/plugin_tree_view.rs` と `ui/plugin_tree_view/`・`ui/dialogs/plugin_button.rs`、app の部分の `app_part`・`ui/plugin_view/app.rs`。依存の gasho-wasm-host（wasmtime）も feature `canary` だけで入る）・定数 `BOUNDED`（`crates/core/src/markdown.rs`。計算だけのファイルは `trial` を読まない） | plugin API 2 のプラグインの view（回答の文字を選んだときの吹き出し、セッションの右のパネルとそれを開く上のボタン、worktree のタブ、API 2.2 のプラグインがセッションの上に足すものと、worktree ごとに並べるタブ、サイドバーから開くページとその右のパネル、プラグインの詳細の中の設定、ホームのタイル、いちばん新しい返答のカードの終わり、会話の終わり）と、サイドバーの worktree の一覧に代わる、プラグインの分け方のセッションの一覧と、アプリで動かす app の部分（wasmtime）。ページで動く Gasho Canary（[web-host.md](web-host.md)）には wasmtime が無いので、app の部分だけを入れず、view は daemon の部分か hub の部分の木で描く。設定の「会話の文字の大きさ」は、view の読む文字にも効く。プラグインが出す文と画像のための上限（Markdown の 1 行の印は 100、入れ子は 32 段、画像はデコードして 256 MB）は、同じ読み方をする返答にもかかる |
| direct-connect | Canary の macOS・Linux・Windows だけのモジュール（core の `direct.rs` と、OS ごとのソケットの `daemon_socket/`、`ui/trial/direct.rs`。Gasho と Android・ページは、core と `ui/trial/` の `no_direct.rs`） | 登録していないアプリが、同じマシンの gasho-daemon の直接の通り道（`direct.sock`。Windows では、このファイルに名前を書いた名前付きパイプで、ファイルとパイプの持ち主がこの利用者のときだけ）につながり、登録コードを聞かずにセッションの一覧を出す。設定の「端末」では、このマシンを 1 行で出し、ほかの端末の一覧の代わりに「このマシンに直接接続」のカードを出す。マシンと端末を足すボタンは出さない。gasho-daemon が対応していれば（`canTerminal`・`latest` を送る）、会話の見出しからフォルダーのターミナルを開け、「端末」で gasho-daemon を更新でき、前の版に戻せる（4rtofl/Gasho.Epic#2244）。ターミナルに、プラグインは要らない。カードからは、持っている中継サーバーの登録の画面か、中継サーバーを作るサーバーセットアップ（server-setup）へ進む。どちらで登録しても、この機械の gasho-daemon も一緒に登録して、見出しと設定を引き継ぐ。通り道が無いとき・登録済みのときは Gasho と同じ（登録も設定も無ければ、server-setup が出る） |

gasho-daemon は、どちらのアプリにも同じ `can*` を送ります。Gasho が出さないものは、Gasho の側で出しません（Qwen Code は、gasho-daemon が見つければいつも知らせるので、Gasho は一覧から外します）。

## 組み方と試験

```sh
cargo build                       # Gasho
cargo build --features canary     # Gasho Canary
```

CI は、`ci.yml` の `clippy (linux-x64)`・`test (linux-x64)`・`windows-x64` と、`macos.yml`（main への push で流れる）の `darwin-arm64` のそれぞれで、Gasho と Gasho Canary の両方を clippy と test にかけます。チェックの名前は変わりません。試験のうち、片方のアプリだけのものは `#[cfg(feature = "canary")]` か `#[cfg(not(feature = "canary"))]` で分け、同じ窓を 2 つのアプリで描いて違いを確かめる試験は `src/ui/trial/tests.rs` にあります。

`build.yml` は、Artifact `build-linux-x64`（Gasho）と `build-linux-x64-canary`（Gasho Canary）を作ります。

リリースは、アプリごとに別です（[release.md](release.md)）。

- Gasho Canary：`release.yml` が 15 分ごとに出します（タグ `gpui-v<版>`、`GASHO_NATIVE_FEATURES=canary`）。2 つのアプリに分ける前のリリースでは Beta の機能をみなが使えたので、同じ名前のファイルを Gasho に替えると、使っていた機能が消えます。そのため、これまでのタグとファイルの名前は Gasho Canary が使います
- Gasho：人が Gasho Canary の版を選び、`stable.yml` で切り出します（タグ `gpui-stable-v<版>`）

macOS では、裸の `gasho-gpui` の tar.gz のほかに、`Gasho Canary.app` か `Gasho.app` の zip も出します（`scripts/app.ts`）。Gasho Canary のリリースには、dmg と Linux のパッケージも入り、1 日 1 回、apt・dnf・pacman のリポジトリと Homebrew の tap に反映します（[release.md](release.md)）。`scripts/check-release.ts` は、もう片方のアプリのものが混じったリリースを通しません。
