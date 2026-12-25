<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# アプリの自己更新

配ったアプリは、自分の新しいリリースを見つけ、押されたら自分を置き換えて開き直します（[4rtofl/Gasho.Epic#998](https://github.com/4rtofl/Gasho.Epic/issues/998)）。処理は `src/self_update.rs` とその下、帯は `src/ui/update_band.rs` にあります。ページの中で動く wasm32 のアプリ（[web-host.md](web-host.md)）と Android のアプリ（[android-host.md](android-host.md)）には、この機能はありません。

## 流れ

1. **調べる**：起動したときと 1 時間ごとに、最新のリリースの `manifest.json` を読みます。Gasho は `https://gasho.4rtofl.org/gpui/stable/latest.json`、Gasho Canary は `https://gasho.4rtofl.org/gpui/latest.json` です。Gasho のものは、4rtofl/Gasho.Epic の `stable.json` の `gpui` が指すリリースで、`gpui` が無いあいだは 404 です（[infra/install](../infra/install/README.md)）。今の版より新しければ帯を出します。同じ版・古い版・形の崩れた版と、自分の OS と形の項目が崩れているもの、読めなかったとき（404、オフライン）は何も出さず、次の回でまた調べます。ほかの項目の形は見ません
2. **落として確かめる**：「更新して開き直す」を押すと、アプリの横の `.gasho-gpui-update/`（Gasho Canary は `.gasho-gpui-canary-update/`）に落とします。大きさと SHA-256 を確かめてから展開し、中の実行ファイルに、どのアプリのどの版かを答えさせます（60 秒まで）。アーカイブの外を指すパスとリンクは断ります。どれかが合わなければ、置き換えずに帯で伝えます
3. **置き換える**：同じ実行ファイルを更新用のプロセスとして起動し、アプリは終わります。更新用のプロセスは、今の版を `.gasho-gpui-update/` の下に移し、新しい版を置いて起動します。macOS の `.app` は、まるごと入れ替えます
4. **見届ける**：新しい版は、ウィンドウを開いたら更新用のプロセスに知らせます。60 秒のうちに知らせが来ないとき、知らせてから 5 秒のうちに落ちたときは、前の版に戻して開き直します。前の版は、次に開いたアプリが消します

書きかけの文や保存していないファイルの変更があるときは、置き換える前に帯で尋ねます。見るのは、次のものです（`src/ui/update_band.rs` の `something_written`）。

- 入力欄の文と添付、ほかのセッションに残した下書き、送っている途中の文、送れたかが分からない文
- 許可のカードに書いた文（質問への自由記述の回答、計画の「直してほしいところ」、画面の操作を断る理由）
- プラグインの画面の入力欄。初めから入っている値のままなら尋ねません
- API のアカウントを足すフォーム（「API 接続を登録」）。開いていて、どれかの欄が埋まっているとき
- 保存していないファイルの変更

検索の欄、ほかのダイアログや設定の 1 行の欄（名前、フォルダー、URL、コード、プラグインの設定など）、文字を書かない選択（質問の選択肢、チェックボックスなど）は見ません。

開き直したアプリは、同じ設定ファイル（`GASHO_GPUI_CONFIG` も引き継ぐ）を読むので、同じ Gasho サーバーと、最後に開いていた worktree とセッションに戻ります。

更新は一度に 1 つだけです。`.gasho-gpui-update/` の `lock`（アプリが、落とし始めてから終わるまで）と `applying`（更新用のプロセスが、始めてから終わるまで）のロックで守ります。Gasho.Installer が入れた所では、Gasho.Installer が置き換えの間に持つロック（`gpui.lock` など）も取り、横の `version` を書き直します。

## 手で更新するとき

次のときは、アプリは自分を置き換えず、帯のボタンでリリースのページを開きます。

- パッケージマネージャーの置き場（Homebrew・Nix・Snap・Scoop など）にある
- アプリのあるフォルダーに書けない
- リリースに、その OS と形のアーカイブが無い
- macOS が `.app` を読み取り専用の写しから動かしている（App Translocation）。`.app` をアプリケーションフォルダに移して開き直すと、自分で更新できるようになります

## 版をまたいで守ること

前の版が次の版を起動するので、次の引数と答えの形は、変えると古い版からの更新が失敗します。

| 引数 | すること |
| --- | --- |
| `--self-update-identify` | `{"app":"gasho-gpui","version":"1.2.3"}` を標準出力に書いて終わる。ウィンドウは開かない |
| `--self-update-started <ファイル>` | ふつうに開き、ウィンドウが開いたら、そのファイルに上と同じ JSON を書く |
| `--self-update-back <版> <理由>` | 更新できずに戻った版として開き、帯で伝える。理由は `not-started` か `not-put` |

`--self-update-replace <ファイル>` は、同じ版どうしで使います。アーカイブの中の実行ファイルの名前（`gasho-gpui`・`gasho-gpui.exe`）と、`.app` が 1 つだけ一番上にあることも変えません。

`manifest.json` は、配布済みのすべての版が、あとのリリースのものも読みます。配った版の読み方は後から直せないので、次の形を守ります。

- 一番上に、`x.y.z` の `version` と、オブジェクトの `platforms` を置く。知らない欄は読み飛ばすので、足せます
- `platforms` のうち、アプリは自分の OS と形の項目（`linux-x64`・`windows-x64`・`darwin-arm64`・`darwin-arm64-app`）だけを確かめます。項目には、`.zip` か `.tar.gz` の `file`、`sha256`、`size` が要ります。ほかの項目は、拡張子や欄が違っても読み飛ばします
- ある OS の成果物の形（拡張子や欄）を変えるときは、今の名前の項目の中身を変えず、新しい名前の項目で足します
  - 今の名前の項目を無くすと、配布済みの版は、手での案内を出します
  - 今の名前のまま中身を知らない形に変えると、配布済みの版は、何も知らせなくなります

## 試す

`cargo test` の `tests/self_update.rs` が、3 つの OS で、起動しない版からの戻しまで確かめます。ウィンドウを開かない代わりのアプリ（`tests/self_update/app.rs`）を使います。

本物のアプリで試すときは、調べる先を `GASHO_GPUI_UPDATES` で決めて組みます。

- `release`：配布元。`scripts/native.ts` の release のビルドは、これで組みます
- `http://127.0.0.1:<ポート>/gpui`：手元の代わりの配布元。HTTPS でなくてよいのは、`127.0.0.1` だけです
- 無し：調べません。`cargo build` はこれです

署名の確かめを足すときは、`src/self_update/check.rs` の並びに関数を 1 つ足します（[4rtofl/Gasho.Epic#1333](https://github.com/4rtofl/Gasho.Epic/issues/1333)）。
