<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# アプリの自己更新

配ったアプリは、自分の新しいリリースを見つけ、押されたら自分を置き換えて開き直します（[4rtofl/Gasho.Epic#998](https://github.com/4rtofl/Gasho.Epic/issues/998)）。知らせと操作は、端末の画面の「GPUI」のカードにあります（[4rtofl/Gasho.Epic#1752](https://github.com/4rtofl/Gasho.Epic/issues/1752)）。Gasho Canary では、設定の「端末」の Gasho App のカードにあります。処理は `crates/core/src/self_update.rs` とその下、カードの中身は `src/ui/app_update.rs` にあります。ページの中で動く wasm32 のアプリ（[web-host.md](web-host.md)）と Android のアプリ（[android-host.md](android-host.md)）には、この機能はありません。

## 流れ

1. **調べる**：起動したときと 1 時間ごとに、最新のリリースの `manifest.json` を読みます。Gasho は `https://gasho.4rtofl.org/gpui/stable/latest.json`、Gasho Canary は `https://gasho.4rtofl.org/gpui/latest.json` です。Gasho のものは、4rtofl/Gasho.Epic の `stable.json` の `gpui` が指すリリースで、`gpui` が無いあいだは 404 です（[infra/install](../infra/install/README.md)）。今の版より新しければ、カードに「<版> に更新」のボタンを、サイドバーの「端末」に「更新」の印を出します。同じ版・古い版・形の崩れた版と、自分の OS と形の項目が崩れているもの、読めなかったとき（404、オフライン）は何も出さず、次の回でまた調べます。ほかの項目の形は見ません
2. **落として確かめる**：「<版> に更新」を押し、確認で「更新する」を押すと、アプリの横の `.gasho-gpui-update/`（Gasho Canary は `.gasho-gpui-canary-update/`）に落とします。大きさと SHA-256 を確かめてから展開し、中の実行ファイルに、どのアプリのどの版かを答えさせます（60 秒まで）。アーカイブの外を指すパスとリンクは断ります。進み具合はカードに出します。どれかが合わなければ、置き換えずにカードで伝え、「もう一度」のボタンを出します
3. **置き換える**：同じ実行ファイルを更新用のプロセスとして起動し、アプリは終わります。更新用のプロセスは、今の版を `.gasho-gpui-update/` の下に移し、新しい版を置いて起動します。macOS の `.app` は、まるごと入れ替えます。AppImage から動いているアプリは、その AppImage のファイルを入れ替えます
   Windows の MSI で入れたアプリは、自分のファイルを置き換えると Windows Installer の記録とずれるので、次の版の MSI を Windows Installer（`msiexec /i`）に渡します（下の「MSI で入れたアプリ」）
4. **見届ける**：新しい版は、ウィンドウを開いたら更新用のプロセスに知らせます。60 秒のうちに知らせが来ないとき、知らせてから 5 秒のうちに落ちたときは、前の版に戻して開き直します。前の版は、次に開いたアプリが消します

書きかけの文や保存していないファイルの変更があるときは、置き換える前に止まり、カードに「開き直す」のボタンを出します。無ければ、準備ができしだい開き直します。見るのは、次のものです（`src/ui/app_update.rs` の `something_written`）。

- 入力欄の文と添付、ほかのセッションに残した下書き、送っている途中の文、送れたかが分からない文
- 許可のカードに書いた文（質問への自由記述の回答、計画の「直してほしいところ」、画面の操作を断る理由）
- プラグインの画面の入力欄。初めから入っている値のままなら尋ねません
- API のアカウントを足すフォーム（「API 接続を登録」）。開いていて、どれかの欄が埋まっているとき
- 保存していないファイルの変更
- ブラウザーのページに付けて、まだ送っていないコメント（Gasho Canary だけ）

検索の欄、ほかのダイアログや設定の 1 行の欄（名前、フォルダー、URL、コード、プラグインの設定など）、文字を書かない選択（質問の選択肢、チェックボックスなど）は見ません。

開き直したアプリは、同じ設定ファイル（`GASHO_GPUI_CONFIG` も引き継ぐ）を読むので、同じ Gasho サーバーと、最後に開いていた worktree とセッションに戻ります。

更新は一度に 1 つだけです。`.gasho-gpui-update/` の `lock`（アプリが、落とし始めてから終わるまで）と `applying`（更新用のプロセスが、始めてから終わるまで）のロックで守ります。Gasho.Installer が入れた所では、Gasho.Installer が置き換えの間に持つロック（`gpui.lock` など）も取り、横の `version` を書き直します。

## MSI で入れたアプリ

プログラムの隣の `installed-by` が `msi` のアプリ（4rtofl/Gasho.Epic#2169）は、`manifest.json` の `windows-x64-msi` で更新します（`crates/core/src/self_update/msi.rs`）。流れと知らせは上と同じで、次のところが違います。

- 落とす先は、アプリのフォルダーの隣の `%LOCALAPPDATA%\Programs\.gasho-gpui-canary-update\` です。アプリのフォルダーの中に残すと、取り除いたあとにフォルダーが残ります
- 確かめるときは、`msiexec /a` で何も入れずに中身を取り出し、中の実行ファイルに、どのアプリのどの版かを答えさせます
- 更新用のプロセスは、アプリの実行ファイルの写しから動きます。アプリが終わったら MSI を入れ、新しい版を開きます。入れるのに失敗したときは Windows Installer が前の版に戻すので、前の版を開き直して知らせます
- 入ったあとの新しい版がウィンドウを開けなくても、前の版には戻しません。前の版の MSI を入れ直すと、Windows Installer が古い版への入れ替えとして断るためです
- 同梱の gasho-daemon が、入っているものより新しければ、開いた新しい版がそれも更新します。動いているセッションは、gasho-daemon の更新の手順で続きます（[release.md](release.md)）

zip から展開したアプリは、これまでどおり `windows-x64` の zip で自分を置き換えます。

## 手で更新するとき

Linux で apt・dnf・pacman・Homebrew のパッケージから入れたアプリ（4rtofl/Gasho.Epic#2168）は、自分のファイルを置き換えず、カードに更新のコマンドを出します。何で入れたかは、プログラムの隣の `installed-by` で見ます（`crates/core/src/self_update/place.rs` の `Package`）。新しい版は、リリースでなく、リポジトリに出ている版（`https://gasho.4rtofl.org/gpui/packages/gasho-canary.json`）で調べます。リポジトリへの反映は 1 日 1 回なので、リリースで調べると、コマンドを流しても新しくならないことがあるためです。

| `installed-by` | 出すコマンド（Gasho Canary） |
| --- | --- |
| `apt` | `sudo apt update && sudo apt install --only-upgrade gasho-canary` |
| `dnf` | `sudo dnf upgrade --refresh gasho-canary` |
| `pacman` | `sudo pacman -Syu` |
| `brew` | `brew update && brew upgrade --cask gasho-canary` |

`installed-by` が `appimage <ID>` のときは、`APPIMAGE` が指すファイルを自分で置き換えます。環境変数はほかの AppImage から引き継いだものかもしれないので、`APPDIR` がプログラムのフォルダーで、`APPIMAGE` のファイルの初めの 2 MiB に同じ ID があるときだけにします。合わなければ、下と同じように手での案内を出します。

次のときは、アプリは自分を置き換えず、カードの「リリースを開く」でリリースのページを開きます。

- パッケージマネージャーの置き場（Homebrew・Nix・Snap・Scoop など）にあり、`installed-by` が無い
- アプリのあるフォルダーに書けない
- リリースに、その OS と形のアーカイブが無い
- macOS が `.app` を読み取り専用の写しから動かしている（App Translocation）。`.app` をアプリケーションフォルダに移して開き直すと、自分で更新できるようになります

## 版をまたいで守ること

前の版が次の版を起動するので、次の引数と答えの形は、変えると古い版からの更新が失敗します。

| 引数 | すること |
| --- | --- |
| `--self-update-identify` | `{"app":"gasho-gpui","version":"1.2.3"}` を標準出力に書いて終わる。ウィンドウは開かない |
| `--self-update-started <ファイル>` | ふつうに開き、ウィンドウが開いたら、そのファイルに上と同じ JSON を書く |
| `--self-update-back <版> <理由>` | 更新できずに戻った版として開き、カードで伝える。理由は `not-started` か `not-put` |

`--self-update-replace <ファイル>` は、同じ版どうしで使います。アーカイブの中の実行ファイルの名前（`gasho-gpui`・`gasho-gpui.exe`）と、`.app` が 1 つだけ一番上にあることも変えません。AppImage は展開せず、そのまま起動して `--self-update-identify` に答えさせます。

`manifest.json` は、配布済みのすべての版が、あとのリリースのものも読みます。配った版の読み方は後から直せないので、次の形を守ります。

- 一番上に、`x.y.z` の `version` と、オブジェクトの `platforms` を置く。知らない欄は読み飛ばすので、足せます
- `platforms` のうち、アプリは自分の OS と形の項目（`linux-x64`・`windows-x64`・`darwin-arm64`・`darwin-arm64-app`・`linux-x64-appimage`・`windows-x64-msi`）だけを確かめます。項目には、`.zip`・`.tar.gz`・`.AppImage`・`.msi` のどれかの `file`、`sha256`、`size` が要ります。ほかの項目は、拡張子や欄が違っても読み飛ばします
- ある OS の成果物の形（拡張子や欄）を変えるときは、今の名前の項目の中身を変えず、新しい名前の項目で足します
  - 今の名前の項目を無くすと、配布済みの版は、手での案内を出します
  - 今の名前のまま中身を知らない形に変えると、配布済みの版は、何も知らせなくなります

## 試す

`cargo test` の `tests/self_update.rs` が、3 つの OS で、起動しない版からの戻しまで確かめます。ウィンドウを開かない代わりのアプリ（`tests/self_update/app.rs`）を使います。

本物のアプリで試すときは、調べる先を `GASHO_GPUI_UPDATES` で決めて組みます。

- `release`：配布元。`scripts/native.ts` の release のビルドは、これで組みます
- `http://127.0.0.1:<ポート>/gpui`：手元の代わりの配布元。HTTPS でなくてよいのは、`127.0.0.1` だけです
- 無し：調べません。`cargo build` はこれです

署名の確かめを足すときは、`crates/core/src/self_update/check.rs` の並びに関数を 1 つ足します（[4rtofl/Gasho.Epic#1333](https://github.com/4rtofl/Gasho.Epic/issues/1333)）。
