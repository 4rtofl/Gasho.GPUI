<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Gasho.GPUI の開発

1 つのコミットから、正規版の **Gasho**（`cargo build`）と、trial の機能を持つ **Gasho Canary**（`cargo build --features canary`）の 2 つのアプリを組みます。名前・ID・設定の置き場が違うので、1 台の機械で同時に動かせます。分け方は [canary.md](canary.md) にあります。

## 接続と設定の保存

アプリを開き、Gasho サーバーの URL（gasho-hub の既定ポートは 7742）、この端末の名前、登録コードを入力します。登録コードは、接続済みの端末の「端末」画面から発行できます。

アプリは gasho-hub の `/api/` と `/ws/client` に直接つなぎます。覚えた URL で gasho-hub が見つからない場合は、`/.well-known/gasho-hub` で接続先を探します。自動で切り替えるのは、同じホストの中と、`http` から `https` への変更だけです。ほかの URL へ移したときは、新しい URL で登録し直します。起動時に保存した登録を確認し、無効になっていれば登録画面に戻ります。最後に開いていた worktree とそのセッションは、次に起動したときに開き直します。その worktree が無くなっていたり、working server がつながっていなかったりするときは、ホームを開きます。ログアウト後も URL と会話の文字サイズ、サイドバーの状態（最後に開いていた worktree を含む）は残ります。

設定ファイルは次の場所に保存します。環境変数 `GASHO_GPUI_CONFIG` にパスを指定すると、そのファイルを使います。

- Linux は `$XDG_CONFIG_HOME/gasho/gpui.json`（未設定なら `~/.config/gasho/gpui.json`）
- macOS は `~/Library/Application Support/gasho/gpui.json`
- Windows は `%APPDATA%\gasho\gpui.json`

Gasho Canary は、同じフォルダーの `gpui-canary.json` に保存します。初めて開いたときに `gpui-canary.json` が無ければ、Gasho の `gpui.json` を写して始めます（[canary.md](canary.md)）。

Gasho Canary は、動いているあいだに起きたことを、ログのファイルに残します。場所と中身は [run-log.md](run-log.md) にあります。`GASHO_GPUI_CONFIG` を指定すると、ログもその隣に置きます。

## 開発

Rust は `rust-toolchain.toml` の版を使います。

```sh
cargo run                                              # Gasho を開く
cargo run --features canary                            # Gasho Canary を開く
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --locked --features canary -- -D warnings
cargo test --workspace --locked
cargo test --workspace --locked --features canary
```

GPUI は、crates.io の `gpui` 0.3.0 に、画面の並びを左右逆にする指定を足した [4rtofl/gpui](https://github.com/4rtofl/gpui) を使います。`Cargo.toml` の `[patch.crates-io]` で commit を指します（変えた中身は、その `FORK.md`）。

Linux では GPUI の build に次のライブラリーが要ります（Debian・Ubuntu の名前）。

```sh
sudo apt-get install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libfreetype-dev
```

macOS では Xcode（Metal のシェーダーを build する）、Windows では Windows SDK が要ります。

### フォント

UI は、Web 版と同じ Gen Interface JP（Inter と Noto Sans JP を合わせたフォント。SIL OFL 1.1）で出します。[配布元](https://github.com/yamatoiizuka/gen-interface-jp)の v0.8.0（Web 版が使う npm の `gen-interface-jp` と同じ版）の `GenInterfaceJP-Regular.ttf`・`-Medium.ttf`・`-SemiBold.ttf` を `assets/fonts/` に置き、プログラムに埋めています（`crates/ui-kit/src/fonts.rs`）。使用許諾の文面は `assets/licenses/gen-interface-jp-OFL.txt` にあり、リリースのアーカイブにも入ります。

等幅の欄（`MONO`）の中のかな・漢字・全角の文字も、Gen Interface JP で出します。GPUI の代わりのフォント（fallbacks）では、アプリに足したフォントを指せないためです。

Gasho Canary の Viewer は、フォントを埋め込んでいない PDF の日本語も、どの OS でも Gen Interface JP で描きます（`src/ui/file_viewer/pdf.rs`）。Gen Interface JP に無い字（ハングルなど）は □ になります。日本語・中国語・韓国語のほかの文字は、PDF を描くライブラリの hayro が持つ Foxit の書体で描きます。hayro が持つ Foxit の書体と Adobe の CMap（どちらも BSD-3-Clause）の使用許諾の文面は、`assets/licenses/foxit-fonts-BSD.txt` と `assets/licenses/adobe-cmaps-BSD.txt` にあり、リリースのアーカイブにも入ります。

フォントを埋め込んでいない PDF のうち、次のものは、hayro の作りのために正しく出ません。

- 縦書き：「ー」やかっこが、横書きの形のまま出ます
- 名前に Arial・Helvetica・Times・Courier を含むフォントの日本語：欧文の書体で描くので、別の字になるか、出ません。文字の種類が `Identity` のフォントは、名前に Sans・Serif・Mono を含むものも同じです
- 文字の種類が `Identity` で、どの文字かが PDF に書かれていない（`ToUnicode` が無い）もの：別の字になります。合字のように、1 つが 2 文字以上だと書かれている字も同じです
- 名前に Courier も Mono も無い等幅の欧文フォント（Consolas など）：等幅でない書体で描きます

フォントのほかでは、次のものが、hayro の作りのために出ません。

- 見た目（`AP`）が PDF に書かれていない、フォームの記入と注釈：何も出ません。未記入に見えます
- 縦か横が 65,536 画素以上の画像：JPEG なら画像だけが抜けます。ほかの形式なら、等倍以上に拡大すると、ページごと「表示できません」になります
- 切り抜きの枠（`CropBox`）の面積が 0 か、用紙（`MediaBox`）の外にあるページ：A4 の白紙になります
- 半透明の切り抜き（ソフトマスク）が 1 ページに 100 個を超える図：切り抜きごとに、描く大きさと同じだけのメモリーを使うので、上限の 1 GiB を超えると、ページごと「表示できません」になります。縮小すると出ることがあります

Word のファイルは PDF に変えてから描きます（`src/ui/file_viewer/word.rs`）。docx の文字は、ファイルが指す書体か、それに近い書体を、その端末に入っているものから選びます。日本語の書体が端末に無ければ、Gen Interface JP を使います。Word の記号の書体（Symbol・Wingdings・Wingdings 2・Wingdings 3・Webdings）が端末に無ければ、箇条書きの記号・チェック・矢印・ギリシャ文字など、よく使うものだけを Gen Interface JP の字で出し、ほかは □ にします（`src/ui/file_viewer/office.rs`）。macOS に付いている Symbol は、Word と違う番号に字を持つので、無いものとして扱います。端末に無い記号の書体が docx に埋め込まれていれば、それを使います（macOS の Symbol と、太字・斜体の記号を除く）。doc の文字は、どの OS でも Gen Interface JP です。そこに無い字（ハングル・☑ など）だけ、端末の書体で描きます。⚠・⬆ など、端末の書体に無い記号も、Gen Interface JP にあればその字で出します。Gen Interface JP にも無い ☐・☑・☒・➢ などは、Arial Unicode MS も DejaVu Sans も無い端末では、□・✓・✗・► のような似た字か、□ で出ることがあります。docx を PDF に変える docxide-pdf と、pptx を PDF に変える rpptx は jpeg-encoder を使い、その一部は Independent JPEG Group のソフトウェアを元にしています（this software is based in part on the work of the Independent JPEG Group）。使用許諾の文面は `assets/licenses/jpeg-encoder-IJG.txt` にあり、リリースのアーカイブにも入ります。

Word のファイルのうち、次のものは、読むのに使うライブラリの作りのために、出ないか、違って出ます。

- docx の段落番号のうち、漢数字（第一条）・イロハ・甲乙丙・半角のアイウなど：1, 2, 3 で出ます。①・全角の数字・全角のアイウは、そのまま出ます
- docx の絵文字（😀・✅ など）：端末の記号の書体に無いものは、四角になります
- docx の囲い文字：囲いだけが出て、中の文字は出ません。印を付けた □ は ☑ で出ます
- docx のフィールド（目次・相互参照・差し込みなど）の結果の中の、「記号と特殊文字」で入れた記号と、脚注の番号：出ません
- doc のフォームで、付けたチェックと、ドロップダウンで選んだ項目：出ません。未記入に見えます
- doc の変更履歴で消した、ルビと囲い文字：消していない文字と同じに出ます
- doc の、番号を自動で振るフィールド（`AUTONUM`・`LISTNUM` など）：番号が出ません
- Word 95 までの doc：日本語・中国語・韓国語のものは、開けないことがあります。ほかの言語のものは、段落番号が出ないことがあり、ヘブライ語・アラビア語のものは、英字の混ざる行で語の順が変わることがあります

PowerPoint のファイルも PDF に変えてから描きます（`src/ui/file_viewer/powerpoint.rs`）。pptx の文字は、ファイルが指す書体が端末にあれば、それで描きます。無ければ、日本語は Gen Interface JP で、Calibri や Arial などは、字の幅を合わせて作られた Carlito・Liberation などで描きます。中国語・韓国語など、Gen Interface JP に無い字は、端末に入っている書体（Malgun Gothic や Hiragino Sans GB など）で描き、⋅・ℝ・❯ などの記号は Segoe UI Symbol・Apple Symbols・Zapf Dingbats・DejaVu Sans のうち端末にあるもので描きます。端末にも無ければ □ になります。絵文字は、どの OS でも白黒の Noto Emoji（SIL OFL 1.1。`assets/fonts/NotoEmoji-Regular.ttf`、作り方は `REUSE.toml` にある）で描きます（⋅ などの記号と続けて書いてあるものは、その記号の書体で出ることがあります）。Carlito などの書体は、pptx を PDF に変える rpptx の `oxml-layout` が持ちます。Caladea が Apache-2.0、Carlito・Gelasio・Liberation・Selawik・Noto が SIL OFL 1.1 です。使用許諾の文面は `assets/licenses/` の `caladea-Apache.txt`・`carlito-OFL.txt`・`gelasio-OFL.txt`・`liberation-OFL.txt`・`selawik-OFL.txt`・`noto-OFL.txt` にあり、リリースのアーカイブにも入ります。ppt の文字は、どの OS でも Gen Interface JP で描き、それに無いハングルなどの字は、端末に入っている書体で描きます。

rpptx が出さないもの（グラフ・SmartArt・テーマの背景画像・背景やグループと同じ塗り・レイアウトが決めたプレースホルダーの塗りと線・多くのグラデーション・透けた画像の後ろの塗り・数式・PowerPoint 2007 で貼った Excel の表などの絵・Wingdings などの記号・𝑥 のような数学用の英字・リンクの色と下線・名前や色相で書いた色）と、rpptx が違う形で出すもの（かっこや立方体の部分ごとの塗りと線・上付きと下付きの文字の大きさ・文字枠の既定の書式・スタイルを決めていない表・結合したセルの罫線・色を書いていないセルの罫線・何も入っていないプレースホルダー・レイアウトに場所の無いプレースホルダー）は、rpptx に渡す前に、同じように見える図形や塗りに書き換えます（`src/ui/file_viewer/powerpoint/rewrites.rs`）。rpptx がファイルごと開けなくなる書き方（アニメーションと画面の切り替え・Keynote の表のスタイルなど）も、ここで消すか書き換えます。段組みの文を次の段へ送ること、縦書きの漢字やかなを立てること、文字の輪郭を描くこと、反転した図形の文を裏返さずに出すこと、細い線の矢印を見える大きさにすること、線を矢印の先の手前で止めること、端の丸い点線の間を空けることは、rpptx が行を組んだあとに行います（同じフォルダーの `texts.rs` と `shapes.rs`）。影・透けるグラデーション・中心から広がるグラデーション・模様の塗りは、PDF にそのまま書けないので、そのあとに画像にします（`paints.rs`）。Excel の表や数式を貼ると多くは EMF か WMF の画像になり、rpptx の PDF ではその文字と多くの塗りが消えるので、中の命令を読んで描きます（`metafiles.rs`）。次のものは、PowerPoint と違って出ます。

- グラフ：文字の幅は見積もりなので、項目名が PowerPoint より早く折り返すことがあります。下に並ぶ長い項目名は、何行かに折り返すか少し小さくし、それでも入らなければ斜めにして、終わりを「…」にします。日付の軸の名前は、一定の間隔でなく、点のある日に出します。3D のグラフは平面で、補助円グラフ付きの円グラフは 1 つの円で描きます。近似曲線・誤差範囲・データ テーブルと、折れ線の高低線・降下線・ローソク、積み上げ棒の区分線は出ません
- 株価・等高線・バブルのグラフ：「このグラフは表示できません。」と出ます
- 読めない形式の画像（SVG など）：枠と × を出します
- EMF と WMF の画像：中の線・塗り・文字・画像を 1 つずつ描き直します。グラデーションと、模様のブラシは 1 色で塗ります。領域の塗りや、別の画像で抜く画像など、使われることの少ない命令の分は出ません。GDI+ の命令だけで書いた部分も出ず、画像の全部がそうなら枠と × になります。点が 20 万を超えるものは、文字と多くの塗りが抜けるか、枠と × になります
- 中心から広がるグラデーションのうち、中心が図形の真ん中に無いもの：その方向へ真っすぐ変わる塗りにします
- タブ：段落に並べて決めたタブの位置は使わず、既定の間隔ごとの位置に置きます
- 段組み：四角形とプレースホルダーのほかの図形の文と、縦書きの文は、1 段で出ます
- 文字の影・変形（ワードアート）：出ません。文字の輪郭は、字の外側にだけ 1 色で出し、輪郭か字が透けるときは出しません。輪郭だけの文字は、輪郭の色で塗ります
- 薄い画像に色を重ねた塗り（PowerPoint 2007 のテーマの表紙など）：画像を出さず、重ねた色だけで塗ります
- 文字と表のセルのグラデーション：中ほどの色 1 色で塗ります。セルの画像の塗りは出ません
- 数式：1 行の文字で出ます。分数は「a/b」、上付きと下付きは小さい字、根号は「√」です。数式を知らないアプリのための画像がファイルにあれば、それを出します（表の中の数式は、画像があっても文字で出します）
- 影：塗りのある図形と、透ける所の無い画像にだけ付きます。線・文字・グループの影は出ません。立方体や円柱などを画像か透ける色で塗ったときは、正面などの 1 つの面の影だけが出ます
- ほかの効果（光彩・ぼかし・反射・面取り・3D 回転など）：出ません
- ActiveX の部品（ボタンや入力欄など）：出ません
- 透けるグラデーションの線：まっすぐな実線のほかは、下にあるものの代わりに白と混ぜた色で出ます
- 表のセルの斜めの罫線：出ません
- 行をまたぐセルのある表：文が元の高さに収まらないと、行が、要る高さより高くなることがあります
- レイアウトやマスターにある、背景と同じ塗りの図形：スライドが自分の背景を持つときも、レイアウトやマスターの背景で塗ります

### アイコンと Windows の exe、macOS の Dock、Linux のタスクバー

アプリのアイコンは、Web 版のホーム画面のアイコンと同じ Noto Emoji の 🙏（SIL OFL 1.1）です。元の絵 `assets/icon/icon-512.png` は Gasho.Web の `apps/web/public/icons/icon-512.png` そのままで、Windows の `assets/icon/gasho.ico` は、それを手の所で切り詰め、16・32・48・256 px で描いたものです（作り方は `assets/windows/gasho.rc` にある）。使用許諾の文面は `assets/licenses/noto-emoji-OFL.txt` にあり、リリースのアーカイブにも入ります。Gasho Canary のアイコン（`assets/icon-canary/`）は、同じ絵の色相を回した仮のものです（作り方は `REUSE.toml` にある）。`Gasho.app` と `Gasho Canary.app` のアイコン（それぞれのフォルダーの `gasho.icns`）も、同じ絵を 32〜512 px で描いて `scripts/icns.ts` でまとめたものです。

Windows では、`build.rs` が `assets/windows/gasho.rc` を `embed-resource` で exe にリンクします。ID 1 のアイコン（GPUI がウィンドウとタスクバーに使う）と、エクスプローラーのプロパティの「詳細」に出る版の情報（製品名 `Gasho`、Gasho Canary では `Gasho Canary`。版は `Cargo.toml` の `[workspace.package]` のもの）が入ります。Gasho Canary のアイコンは `assets/icon-canary/gasho.ico` です。リリースのビルド（`--release`）はコンソール窓を出さない GUI のアプリになり、`cargo run` の開発時は今までどおりコンソールに出します。macOS と Linux では、`build.rs` は何もしません。

Windows の通知に出る名前とアイコンは、exe のものではなく、通知の送り元の ID（AppUserModelID）ごとにレジストリから引かれます。アプリは、起動したときに `HKCU\Software\Classes\AppUserModelId\org.4rtofl.gasho-gpui`（Gasho Canary は `org.4rtofl.gasho-gpui-canary`）へ、名前（`DisplayName`）、アイコンの場所（`IconUri`）、通知センターで押されたときに呼ばれる class（`CustomActivator`）を書きます（`crates/core/src/notify/windows.rs`）。アイコンは `icon-256.png` を `%LOCALAPPDATA%\gasho\gasho-gpui.png`（`gasho-gpui-canary.png`）に書き出したものです。class は動いているアプリだけが受けるので、アプリを終えたあとに残った通知を押しても、アプリは起動しません。消すときは、この鍵とファイルを消します。

macOS と Linux では、起動したときにアプリがアイコンを出します（`crates/core/src/app_icon.rs`）。手の所で切り詰めた絵を、Linux 用の `assets/icon/icon-256.png` と、Apple のアイコンの余白（1024 の中に 824）に合わせて 205 px で真ん中に置いた macOS 用の `assets/icon/icon-mac-256.png` にしてあります（作り方は `REUSE.toml` の注にある）。

- macOS：`NSApplication` の `setApplicationIconImage:` で、Dock とアプリの切り替えのアイコンを `icon-mac-256.png` にします。リリースの `Gasho.app` と `Gasho Canary.app` は、Finder と、起動する前の Dock でも、中の `gasho.icns` のアイコンで出ます。裸の実行ファイル（tar.gz と `cargo build` のもの）の Finder でのアイコンは標準のままです
- Linux：窓の `app_id`（Wayland）と `WM_CLASS`（X11）は `gasho-gpui` です。シェルがそれに合う `.desktop` からアイコンを引けるよう、`$XDG_DATA_HOME`（無ければ `~/.local/share`）の `applications/gasho-gpui.desktop`（`Exec` は今の実行ファイルの場所、`Icon=gasho-gpui`、`StartupWMClass=gasho-gpui`）と `icons/hicolor/256x256/apps/gasho-gpui.png` を書きます。どちらも、無いときと中身が違うとき（実行ファイルを動かしたときなど）だけ書きます。書けなくても、アプリはそのまま動きます。通知にも、この PNG の場所を渡します（`crates/core/src/notify/xdg.rs`）。`.desktop` が入ると、アプリの一覧にも Gasho が出ます。消すときは、この 2 つのファイルを消します

### libc と mio を留めている理由

`Cargo.lock` では、libc を 0.2.189 に、mio を 1.2.4 に留めています。

- `gpui` が使う xattr 0.2 は libc の `ENOATTR` を使います。`ENOATTR` は libc 0.2.190 で消えたので、libc が 0.2.190 以上になると、Linux で build できなくなります
- mio 1.2.5 は libc 0.2.190 以上を求めます。mio を上げると、libc も一緒に上がります

`cargo update` のあとは、この 2 つが上がっていないかを確かめてください。

### oxml-layout と oxml-drawing の写しを置いている理由

`vendor/oxml-layout` は、rpptx が使う crate `oxml-layout` 0.16.0 の、`vendor/oxml-drawing` は `oxml-drawing` 0.16.0 の写しです。`Cargo.toml` の `[patch.crates-io]` で、crates.io のものの代わりに使います。

- `oxml-layout` 0.16.0 は、`icu_segmenter` を `=2.3.0` と指定しています。Gasho が直接使う `icu_normalizer` 2.4 は ICU の crate の 2.4 を求めるので、そのまま足すと、両方に合う版が無く、依存が決まりません（`cargo` がエラーで止まります）
- `oxml-layout` で変えたのは、写しの `Cargo.toml` の `icu_segmenter` の版（`=2.3.0` を `2.3` に）と、次の所だけです。`fonts/*.ttf` は、その crate の試験だけが読むので入れていません（プログラムに入るのは `fonts/*.ttf.zlib`）
  - `src/font.rs` の `fontdb::Source` の `match`：`fontdb` に `memmap` を付けると、crate の `system-fonts` を付けない限りコンパイルできません
  - `src/font.rs` の `face_style_adjustment`：可変の書体の太字でない文字を、書体の既定の太さでなく標準の太さ（400）で描きます（Noto Sans JP の既定は、いちばん細い 100）
  - 文の書体に無い字を描く書体の選び方（`src/font.rs` の `resolve_font_for_text`・`font_for_multilingual_span`・`font_covering`・`uncovered`・`BROAD_COVERAGE_FAMILIES`）：元のままだと、「①AWS」の「①」のように書体に無い字が 1 つあるだけで、隣の英字まで別の書体になります。写しでは、無い字だけを別の書体で描きます。その書体は、その資料の東アジアの書体、アプリの書体（Gen Interface JP）、ほかの書体の順に探し、無い字を全部持つものがあれば、それで揃えます。文の書体が端末に無く、代わりの書体に「ế」のような英字と並ぶ文字が無いときと、幅の合う代わりの書体が決まっていないときは、文の全体を 1 つの書体で描きます。異体字セレクター（人の名前の「葛󠄀」のように、字の形を選ぶ符号）や幅の無い空白のような、何も描かない字は、書体に無くても数えません
  - 両端揃えと均等割り付け（`src/line.rs` の `spread_rich_text`）：rpptx は、日本語やアラビア文字のある段落と、文の向きを指定した段落を左に寄せて描くので、行の字の間を広げます
  - 右から左に書く段落（`src/line.rs` の `mirror_line` と `spread_rich_text`）：rpptx は、字下げを左に付け、箇条書きの記号を文に接して置き、両端揃えの最後の行を左に寄せるので、右から置き直します
  - タブ（`src/font.rs` の `shape_multilingual_with_levels` と、`src/line.rs` の `break_multilingual_into_lines`）：元のままだと □ が出ます。写しでは、後ろの文字を、既定の間隔（`defTabSz`。無ければ 1 インチ）ごとの位置に置き、下線や蛍光ペンもそこまで引きます。間隔は、`src/ui/file_viewer/powerpoint/rewrites.rs` が、タブの後ろに、描かれない数字（U+E0030〜U+E0039）で書いて渡します。`next_tab` では、計算の誤差で、続けて打ったタブが同じ位置から進まなくなるのを防ぎます
  - 縦書きの漢字やかな（`src/font.rs` の `is_upright` と `shape_multilingual_with_levels`）：字の幅によらず、1 字分の長さを取ります。`src/ui/file_viewer/powerpoint/texts.rs` が、文の言語の後ろに `-x-upright`（半角の文字も立てる縦書きでは `-x-stacked`）と書いて渡します
  - 枠より長い語（`src/line.rs` の `split_wide_word`）：元のままだと、長い URL などが枠の外まで続きます。写しでは、字の境目で次の行に送ります。代わりの書体の幅の違いで最後の字だけが送られないように、はみ出しが 1 割までの語は送りません。幅を見積もって置くグラフの文字も、`src/ui/file_viewer/powerpoint/charts.rs` が文の言語の後ろに `-x-whole` と書いて渡し、送りません
  - 文字の無い行（`src/line.rs` の `break_multilingual_into_lines`）：タブだけの行の高さと下線の位置は、文字のある行と同じように、タブの書体と大きさで決めます。何も無い行の高さは前の行に、前に行が無ければ段落の最初の文字に合わせます
  - 直角ごとの回転（`src/transform.rs` の `rotate_about`）：元のままだと、180° 回した変換に計算の誤差が残ります。PDF を描く hayro は、傾きがちょうど 0 の文字だけを画素に合わせるので、逆さの文字がぼやけます
- `oxml-drawing` で変えたのは、名前のある図形（雲・吹き出し・歯車・曲がった矢印など）と、点を結んで描いた図形の、線と文字の場所の計算だけです
  - `src/geometry.rs` の `flatten_arc`：弧の角度は中心から見た角度ですが、元のままだと円の角度として計算するので、縦と横の長さが違うと、雲や月の形が崩れます。長さが 0 の弧があるだけで図形ごと消えることもなくします
  - `src/geometry.rs` の `QuadTo`：2 次の曲線（`quadBezTo`）を読みます。元のままだとその線が無くなり、しずくや、カーブしたリボンの形が崩れます
  - `src/geometry.rs` の `evaluate_guides`：`avLst` と `gdLst` に同じ名前の式があれば、後のものを使います。元のままだと計算が失敗し、図形が外枠の四角になります
  - `src/preset_shape_data.rs`：円弧の矢印の式に余分な項があり、元のままだと矢印が 1 つも出ないので、その項を消しました。部分円（`pie`）の文字の場所は、上と右が入れ替わっていて、元のままだと図形の外に出るので、直しました
- rpptx を上げるときは、同じ版の `oxml-layout` と `oxml-drawing` で写しを作り直します。どれも要らない版が出たら、写しと、`Cargo.toml` のその crate の `[patch.crates-io]` を消します
