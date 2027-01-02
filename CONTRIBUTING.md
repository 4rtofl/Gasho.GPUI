<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Gasho.GPUI への貢献

貢献の決まり（Issue の立て方、ブランチ、PR、レビューとマージ、リリース）は、Gasho のすべてのリポジトリで共通で、[Gasho.Epic の CONTRIBUTING.md](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md) にあります。ここには、このリポジトリだけのことを書きます。

## 必須のチェック

main のルールセットは、PR に次のチェックを求めます。すべて通らないと、マージできません。

- `fmt`（`reuse lint` と、画面の文の訳の検査も流す。下の「著作権とライセンスの表示」「画面の文」）
- `clippy (linux-x64)`
- `test (linux-x64)`
- `windows-x64`
- `epic-approved`（承認の要る Epic の sub PR を、その Epic の PR の承認まで main に入れない。下）

`clippy (linux-x64)`・`test (linux-x64)`・`windows-x64` は、Gasho（既定のビルド）と Gasho Canary（`--features canary`）の両方を clippy と test にかけます（[docs/canary.md](docs/canary.md)）。どちらも `--workspace` を付け、ワークスペースのすべての crate を確かめます。

画面に依らない試験は、`crates/core/tests/suite/` に足し、`mod` の行を `main.rs` に書きます（書き忘れると、その試験は走りません。CI の `scripts` が落ちて知らせます）。1 つのバイナリにまとまり、gpui はリンクしません。環境変数を書き換える試験だけは、`crates/core/tests/app_part.rs` のように、別のバイナリにします。根の `tests/` に置くのは、できたアプリを動かす試験（`self_update.rs`・`file_viewer.rs`）、リポジトリのすべてのソースを読む試験（`no_beta.rs`）だけです。偽の gasho-hub は `crates/test-support`（crate `gasho-gpui-test-support`）にあり、画面の試験からも使います。`dev-dependencies` だけに書き、アプリには入れません。

画面に依らないモジュールは、`src/` ではなく `crates/core/src/`（crate `gasho-gpui-core`）に足し、`pub mod` の行を `crates/core/src/lib.rs` に書きます。根の crate が元の名前のまま再輸出するので、画面と試験からは `gasho_gpui::…` で使えます。`gasho-gpui-core` は gpui を使いません（使うと `ael` が落ちます）。gasho-hub とやりとりする JSON の型は、その下の層の `crates/protocol/`（crate `gasho-gpui-protocol`）に置き、core が元の名前のまま再輸出します。型とその読み書きだけを持ち、画面に出す文・業務の判定・通信は core に残します。core・画面の crate・gpui は使いません（使うと CI の `scripts` と `ael` が落ちます）。試験は core の `crates/core/tests/suite/` に置きます。gpui の要るモジュールは `src/` に足し、`src/gasho_gpui.rs` に書きます。画面の部品の土台になるもの（動きの曲線 `motion`、入力欄の編集 `text_edit`、打った Markdown の見え方 `md_looks`）だけは、いちばん下の層の `crates/primitives/`（crate `gasho-gpui-primitives`）にあり、根の crate が名前を書いて再輸出します。gpui は使えますが、`gasho-gpui-core` は使いません（使うと CI の `scripts` と `ael` が落ちます）。その試験は `crates/primitives/tests/` に置きます。その上の `crates/ui-kit/`（crate `gasho-gpui-ui-kit`）には、どの画面も使う見た目（`theme`・`fonts`・`icons`・`anim`）と、文字の入力欄（`input`）、Markdown の表示と文字の選択（`markdown_view`・`rich_text`・`text_picks`）、キーで回る部品とその枠（`tab_stops`・`focus_ring`）、スクロールバー（`scrollbar`）、説明の吹き出し（`tooltip`）、ダイアログの枠と確認ダイアログ（`modal`・`confirm`）とその出方（`enter`）、画面の下の通知（`toast`）と画面の中の知らせ（`inline_notice`）、指で使う端末でのふるまい（`touch`）があり、`src/ui/mod.rs` から元の名前のまま使えます。これも `gasho-gpui-core` と画面を使いません（使うと同じように落ちます）。core や画面の要るもの（プラグインのテーマの読み、OS の「動きを減らす」の読み、使う言語の読む向きと文、読んだ Markdown を表示の値に変えるところ、指で使う端末の見分けなど）は `src/ui/theme/`・`src/ui/anim/`・`src/ui/reading.rs`・`src/ui/markdown_view/`・`src/ui/touch/` に置き、ui-kit には値を渡します。画面の試験が描かれたものを読むための口は、ui-kit の feature `test-support` に置き、`dev-dependencies` だけで入れます。feature `canary` は、根の `Cargo.toml` が同じ名前のものを渡し、protocol には core の `Cargo.toml` が渡します。渡し忘れて食い違うと、`src/gasho_gpui.rs` か `crates/core/src/lib.rs` がコンパイルで落ちます。

macOS の確かめは、PR では流れません。main への push とリリースの前に流します（下の「macOS の確かめ」）。

`epic-approved` は CI の job ではなく、Gasho.Epic の bot が PR の head に付けるコミットのステータスです（[4rtofl/Gasho.Epic#894](https://github.com/4rtofl/Gasho.Epic/issues/894)）。承認の要る Epic（Epic の bot が、その Epic の PR に承認を求めるもの）の sub PR には pending が付き、その Epic の PR が承認されると、Epic の bot が success にします。それまでは、ほかのチェックが通っても、自動でも人の手でもマージできません。ほかの PR（承認の要らない Epic の sub PR と、sub PR でない PR）には、`.github/workflows/sub-pr-auto-merge.yml` から動く Gasho.Epic の sub PR の bot（Gasho Triage の App）が、すぐ success を付けます。fork からの PR には付かないので、マージできません（fork からは PR を出さない決まりと同じです）。どの Epic が承認を要るかと、付け方の詳しいことは、[Gasho.Epic の README の「承認の要る Epic の sub PR」](https://github.com/4rtofl/Gasho.Epic/blob/main/README.md#承認の要る-epic-の-sub-prepic-approved)にあります。

Gasho（Stable）の `stable` ブランチのルールセットは、`epic-approved` のほかの 4 つを、同じように求めます。`ci.yml` は、どのブランチへの PR でも走ります。`stable` への PR は、main に入った急ぎの直しの cherry-pick だけで、自動ではマージされず、人がマージします（[docs/release.md の「Gasho（Stable）を出す」](docs/release.md#gashostableを出す)）。

linux-x64 は、リリースと同じ ubuntu:22.04 のコンテナで組みます。`test (linux-x64)` は、Gasho Canary の dev ビルドをリリースと同じアーカイブにして、要る glibc の版（2.35 まで）も `scripts/check-release.ts` で確かめます。そのアーカイブの `gasho-gpui` を、`launch (ubuntu-22.04)`・`launch (ubuntu-24.04)` が、それぞれの Ubuntu の素のコンテナで起動し、偽の gasho-hub につなぎ、窓を開き、動き続けることを確かめます（`scripts/check-launch.ts`）。`launch` の 2 つは、必須のチェックに入っていません。

Linux のパッケージ（AppImage・deb・rpm・pacman・Homebrew 用の tar.gz）を変える PR では、`packages.yml` も流れます。リリースと同じように組み、Ubuntu 22.04・24.04・Fedora・Arch Linux のコンテナで、入れる・開く・取り除くを確かめます（`scripts/check-install.ts`、[docs/release.md](docs/release.md)）。必須のチェックに入っていません。ほかのブランチでは `gh workflow run packages.yml -R 4rtofl/Gasho.GPUI --ref <ブランチ>` で流します。

Windows の MSI を変える PR では、`msi.yml` も流れます。dev ビルドと最新の gasho-daemon で MSI を組み、管理者でない使い捨ての利用者で、入れる・使う・更新する・取り除くを確かめます（`scripts/check-msi.ts`、[docs/release.md](docs/release.md)）。必須のチェックに入っていません。

AEL の `ael`（`ael.yml`）は、必須のチェックに入っていません（下の「AEL」）。

必須のチェックや、下の「手元で確かめる」のコマンドを変えたときは、このファイルを同じ PR で直します。[Gasho.Epic の CONTRIBUTING.md](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md) の必須のチェックの表も、同じ親の Issue の中で直します（[この決まりを変えるとき](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md#この決まりを変えるとき)）。

### 重い確かめを省く PR

main への PR で、変えたファイルがすべて次の一覧に入るときは、ビルドと試験を省きます（[4rtofl/Gasho.Epic#2221](https://github.com/4rtofl/Gasho.Epic/issues/2221)）。どれも、製品のビルドにも、省く試験にも使わないファイルです。一覧の正は、`scripts/skip-heavy.ts` です。

- 根の `*.md`（`README.md`・`CONTRIBUTING.md`・`AGENTS.md` など）と `REUSE.toml`
- `docs/`・`infra/`・`LICENSES/`・`.ael/`・`.agents/`・`.claude/`・`.github/ISSUE_TEMPLATE/`
- `.github/chusai.json` と、PR を確かめない workflow（`chusai.yml`・`sub-pr-auto-merge.yml`・`darwin-check.yml`・`macos.yml`・`macos-gate.yml`・`release.yml`・`release-build.yml`・`stable.yml`）

| | 省く PR | ほかの PR |
|---|---|---|
| `clippy (linux-x64)`・`test (linux-x64)`・`windows-x64`・`launch` | 同じ名前で付き、手順を流さずに成功する。`windows-x64` も Ubuntu のランナーで終わり、Windows のランナーを待たない | すべて流れる |
| `clippy (wasm32)`・`app (Chromium)`・`clippy (android-arm64)` | skipped になる | すべて流れる |
| `fmt`（`reuse lint` も）・`scripts`・`install-worker`・`ael` | 流れる | 流れる |

- 一覧に無いファイルを 1 つでも変えた・消した・一覧の中へ名前を変えた PR では、すべて流れます。変えたファイルを決められないときと、判定が落ちたときも同じです
- main への push と、main のほかのブランチ（`stable` など）への PR では、判定をせず、すべて流れます。ほかの PR に積んだ PR で省くと、下の PR が main に入らないまま base を main に変えたとき、下のコードを確かめていない成功が残るためです（base を変えても、CI は流れ直しません）
- 判定は、`ci.yml`・`wasm.yml`・`android.yml` の job `judge` が、PR のマージのコミットとその 1 つめの親（main の側）を比べて決めます。使うのは main の側の `scripts/skip-heavy.ts` なので、一覧を変えた PR は、変える前の一覧で判定されます。わけは、`judge` のログと、run の Summary に出ます
- 一覧に足すのは、`include_str!`・ファイルを読む呼び出し・workflow を検索し、ビルドからも、省く試験からも読まれないと確かめたものだけです。迷うものは入れません。`scripts/` と、PR を確かめる workflow（`ci.yml`・`wasm.yml`・`android.yml`・`ael.yml`・`build.yml`）は入れません。一覧のファイルを読む試験は、いつも流れる `scripts` か `install-worker` に置きます
- `clippy (linux-x64)` などの job に手順を足すときは、`if` に `needs.judge.outputs.skip != 'true'` を付けます（付け忘れると、`scripts/skip-heavy.test.ts` が落ちます）

## 手元で確かめる

PR を出す前に、次だけを流します。

```sh
cargo fmt --all --check
pipx run reuse==6.3.0 lint
node scripts/check-translations.ts   # 画面の文の訳（Node.js 24。下の「画面の文」）
node --test scripts/check-translations.test.ts   # 上の検査を変えたとき
(cd infra/install && npm test)   # infra/install の Worker を変えたとき（Node.js 24。CI の install-worker と同じ）
```

`cargo build`・`cargo clippy`・`cargo test` は手元で流しません。clippy と test は PR の CI（`ci.yml`。[製品コードに触れない PR では省く](#重い確かめを省く-pr)）に任せ、落ちたら `gh run view <run> --log-failed` で読んで直します。試す前にマージされたくないときは、Draft の PR で CI を回します。sub PR の自動マージは Draft を対象にせず、CI は Draft でも走ります。macOS だけは PR では流れないので、macOS に関わる変更は、下の「macOS の確かめ」のとおりブランチを選んで流します。

### macOS の確かめ

macOS のランナーが少なく、PR が空き待ちで止まるので、macOS の clippy・test・試しの署名・起動の確かめは、PR では流しません（[4rtofl/Gasho.Epic#1549](https://github.com/4rtofl/Gasho.Epic/issues/1549)）。`.github/workflows/macos.yml` が、main への push で流します。API や PR の画面に出るチェックの名前は `macOS / darwin-arm64` です。

- macOS に関わる変更（`#[cfg(target_os = "macos")]` のコード、Metal、署名、`.app` の組み立てなど）をした PR では、マージの前に、ブランチを選んで手で流します。必須のチェックではないので、結果は自分で確かめます

  ```sh
  gh workflow run macos.yml -R 4rtofl/Gasho.GPUI --ref feat/123-example
  ```

- main では、動いている run と、ランナーの空きを待っている run を止めません。そのあいだに push が続くと、次に控えるのは最新のコミットの 1 つだけになり、ほかは取り消されます。そのため、macOS の結果が無いコミットもあります
- main で落ちたら、`gh run view <run> --log-failed` で読み、直す PR を出します。たまたま落ちたもの（ネットワークなど）は、`gh run rerun <run> --failed` で流し直します
- リリースは、出すコミットの macOS の確かめが通っているときだけ公開します。結果は、リリースの `plan` の job が `scripts/macos-ci.ts` で読んで決めます
  - 通っている：そのまま公開へ進みます
  - 待っている・動いている：その回は公開せず、次の起動（15 分ごと）で見直します。Gasho（Stable）の `stable.yml` は人が動かすものなので、何も変えずに失敗し、終わってから人がもう一度動かします
  - 落ちている：リリースは失敗で終わります。流し直して通るか、直しが入るまで公開しません
  - 結果が無い：このときだけ、リリースの中で同じ確かめ（`.github/workflows/macos-gate.yml` から `darwin-check.yml`）を流し、通れば公開します。結果はコミットのステータス `macOS (release)` に残し、次のリリースで同じコミットを流し直しません。たまたま落ちたときは、そのリリースの run を `gh run rerun <run> --failed` で流し直します

### バイナリを受け取る

できたバイナリが要るとき（画面を撮る、動きを確かめる）は、手元でビルドせず、GitHub Actions の `build.yml` にブランチの linux-x64 の release ビルドを作らせ、Artifact `build-linux-x64`（Gasho）か `build-linux-x64-canary`（Gasho Canary）を受け取ります。どちらの Artifact にも `gasho-gpui` だけが入り、7 日で消えます。ブランチは push してから流します。

```sh
branch=feat/123-example
gh workflow run build.yml -R 4rtofl/Gasho.GPUI --ref "$branch"
sleep 5  # 流した run が一覧に出るまで待つ
run=$(gh run list -R 4rtofl/Gasho.GPUI -w build.yml -b "$branch" -e workflow_dispatch -L 1 --json databaseId -q '.[0].databaseId')
gh run watch "$run" -R 4rtofl/Gasho.GPUI --exit-status
gh run download "$run" -R 4rtofl/Gasho.GPUI -n build-linux-x64 -D build-linux-x64
chmod +x build-linux-x64/gasho-gpui  # Artifact では実行の権限が落ちる
# Gasho Canary は -n build-linux-x64-canary
```

自己更新を試すときは、`-f version=<x.y.z>`（この版として組む）と `-f updates=http://127.0.0.1:<ポート>/gpui`（ここに新しい版を聞く）を付けて流します（[docs/self-update.md](docs/self-update.md)）。

`build.yml` を変えた PR では、`pull_request` でも走ります（その PR の run から同じように受け取れます）。Artifact は、リリースと同じ ubuntu:22.04 のコンテナ（glibc 2.35）で作るので、それより古い glibc の機械では動きません。動かすには、Ubuntu なら `libxkbcommon-x11-0` が要ります（`sudo apt-get install libxkbcommon-x11-0`）。画面を撮るコンテナ `gasho-senju-spike:xvfb` には、もう入っています。

### ページで動くアプリ（wasm32）

Gasho Canary は、ページで動く wasm32 のアプリにも組みます。iPhone のアプリ（Gasho.iOS）が WKWebView で表示します。アプリがページに頼むことは [docs/web-host.md](docs/web-host.md) にあります。

次の 1 つのコマンドで、`dist/web/`（`--out` で変えられる）に `gasho-gpui.js` と `gasho-gpui_bg.wasm` ができます。wasm-bindgen と wasm-opt は、台本が決まった版を取り、SHA-256 を確かめて使います。

```sh
node scripts/web.ts
```

手元では流しません。PR と main への push の `.github/workflows/wasm.yml` が、次を確かめます。必須のチェックには入っていないので、結果は自分で確かめます。

- `clippy (wasm32)`：警告なしで組めること（`node scripts/web.ts clippy`）。ページで動かすと止まる `std::time::Instant`・`std::time::SystemTime`・`std::thread::spawn` なども、ここで落ちます。`gasho-gpui`・`gasho-gpui-core`・`gasho-gpui-primitives`・`gasho-gpui-protocol`・`gasho-gpui-ui-kit` を見ます。時計は `web_time` のものを使います
- `app (Chromium)`：組んだものを、iPhone の大きさ（402×874）の Chromium で開き、偽の gasho-hub に登録・接続・つなぎ直しをさせ、プラグインの daemon の部分の画面を出すことと、ブラウザーの言語と選んだ言語で画面が出ること（`scripts/check-web.ts`）

組んだものは Artifact `web`、画面の画像は Artifact `web-shots` にあります。

```sh
gh run download <run> -R 4rtofl/Gasho.GPUI -n web-shots -D web-shots
node scripts/check-web.ts --web web --size 440x956 --scale 3 --only sessions   # Artifact web を、別の大きさで撮る
```

ページで動くアプリは、機械のフォントを使えません。Gen Interface JP に加えて、等幅の Liberation Mono と、記号のための DejaVu Sans を同梱します（`crates/ui-kit/src/fonts.rs`）。絵文字・ハングル・簡体字だけは、ブラウザーのフォントが補います。どのフォントにも無い記号を画面に足すと、`the_fonts_of_the_web_have_every_symbol_the_app_draws` が、訳の文に足すと、`the_fonts_of_the_web_have_every_letter_of_the_languages_offered_there` が落ちます。

egpui 0.3.10 は `std::time::Instant` を使い、wasm32 では動きません。`scripts/web.ts` は、組むときだけ、`web_time` の `Instant` に書き換えた写しを使います。egpui の版を上げたら、この書き換えがまだ要るかを確かめ、`scripts/web.ts` の版を合わせます。wasm-bindgen の版を上げたときも、同じ所の版と SHA-256 を合わせます（`scripts/web.test.ts` が、版の食い違いで落ちます）。

### Android のアプリが使う lib

画面は lib（`src/ui`。入口は `src/app.rs`）にあり、デスクトップとページの bin（`src/main.rs`）と、Android のアプリ（Gasho.Android）が呼びます。Android のアプリに頼むことは [docs/android-host.md](docs/android-host.md) にあります。

手元では組みません。PR と main への push の `.github/workflows/android.yml` の `clippy (android-arm64)` が、Gasho Canary の lib を、CI の機械の NDK で、Android 向け（`aarch64-linux-android`）に警告なしで組めることを確かめます。必須のチェックには入っていないので、結果は自分で確かめます。Android だけの分かれ目（通知と設定の保存）は、Linux などの `cargo test` でも、偽の殻を渡して確かめます（`crates/core/src/android_host/tests.rs`）。

### 前の会話を読み込んだときの表示位置

前の範囲を先頭に足したときに表示位置を合わせる処理（`src/ui/detail.rs` の `AnchorElement` と `prepend_anchor`）は、ウィンドウを描かない試験では確かめられません。この処理や会話の行の組み立てを変えたときは、上のコマンドに加えて、アプリで次を確かめます。

1. GPUI で、Claude Code 以外のエージェント（Codex など）のセッションのうち、数ページ分（50 件ずつ）の履歴がある会話を開きます。Claude Code のセッションはやりとりを 1 件ずつめくる画面になるので、会話全体をスクロールできるこれらのセッションで確かめます。
2. ウィンドウ全体の録画を、画面のリフレッシュレート以上のフレームレートで始めます。会話を少しずつ上にスクロールし、前の範囲が読み込まれるよう、操作のたびに少し待ちます。
3. 録画をコマ送りし、前の範囲が追加される直前と直後を比べます。会話欄の上端付近で見えていた同じ発言が、追加された最初のフレームから会話欄の上端に対して同じ高さにあることを確かめます。前の範囲が追加されたことは、そのあとさらに上へスクロールして確かめられます。
4. ページの境目にツールの呼び出しと結果がまたがる会話でも繰り返します。先頭に見えていた結果が、追加された呼び出しと同じ行にまとまる場合は、その後ろで追加の前後両方に見えている最初の行の高さを比べます。

## 画面の文

画面の文は、コードに書かず、`locales/<言語>/<画面>.ftl` に言語ごとに書きます（`crates/core/src/i18n.rs`）。文を足す・変える PR には、**`locales/` にあるすべての言語の訳を入れます。** 足し方と訳し方は、エージェント向けのスキル [translate-texts](.agents/skills/translate-texts/SKILL.md) に、用語の訳は[用語集](locales/glossary.md)にあります（[4rtofl/Gasho.Epic#1309](https://github.com/4rtofl/Gasho.Epic/issues/1309)）。スキルは `.claude/skills/` と `.agents/skills/` に同じものを置くので、直すときは両方を直します。

CI の `fmt` が `scripts/check-translations.ts` で確かめ、次のどれかがあると落ちます。検査はビルドも AI の呼び出しもせず、訳の自然さは調べません。

- どれかの言語に訳が無い文、どこからも使っていない文
- 日本語の文を変えたあと、訳を直していない文
- 差し込み（`{ $name }`）の名前が、日本語と合わない訳
- 使える単語を用語集に並べた言語（toki pona。[locales/tok/glossary.md](locales/tok/glossary.md)）で、そこに無い単語を使った訳
- `src/`・`crates/core/src/`・`crates/primitives/src/`・`crates/protocol/src/`・`crates/ui-kit/src/` に直接書いた日本語。コメント・試験・`eprintln!` の文と、`not_shown!`（`crates/core/src/i18n.rs`）の中は調べません。`not_shown!` に入れるのは、利用者が打った文や gasho-hub から届いた文と比べる語のように、画面に出ない日本語だけです

手元で `node scripts/check-translations.ts` を流すと、足りないものを出し、どの日本語から訳したかの記録（`locales/<言語>/translated-from.txt`）を書きます。記録は手で直さず、一緒にコミットします。日本語の誤字を直しただけで、訳がそのままで合うときは、`--still-fits <id>` を付けて流します。

## CI のキャッシュ

`ci.yml` の `clippy (linux-x64)`・`test (linux-x64)`・`windows-x64` と、`macos.yml` の `macOS / darwin-arm64` は、`target/` を [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache) でキャッシュします。キャッシュを保存するのは main への push の CI だけで、PR の CI は main のキャッシュを読むだけです。リポジトリのキャッシュの上限は 10 GB で、1 つが 0.4〜1.7 GB あります。

`ci.yml` の `clippy (linux-x64)`・`test (linux-x64)`・`windows-x64` は、ビルドを短くしてキャッシュを小さくするために、次の設定を job の `env` に置きます（[4rtofl/Gasho.Epic#1792](https://github.com/4rtofl/Gasho.Epic/issues/1792)。試験は `scripts/ci-workflow.test.ts`）。リリースのビルドと手元のビルドを変えないよう、`Cargo.toml` や `.cargo/` には書きません。

- `CARGO_PROFILE_DEV_DEBUG: line-tables-only`：dev と、それを引き継ぐ test の profile のデバッグ情報を、ファイルと行番号だけにします。落ちた試験のバックトレースには、今までどおり行番号が出ます
- `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER: rust-lld.exe`：`windows-x64` だけ、Visual Studio の `link.exe` の代わりに、Rust に付いてくる lld でリンクします。Linux の Rust は、もともと lld でリンクします。リリースの Windows のビルドは、今までどおり `link.exe` です
- `CARGO_CI_DEPS_OPT_LEVEL: 1`：`test (linux-x64)` だけ、依存の crate を `opt-level = 1` で組みます（[4rtofl/Gasho.Epic#2003](https://github.com/4rtofl/Gasho.Epic/issues/2003)）。workspace の crate は、今までどおり最適化なしです。`windows-x64` は、試験の実行がほとんど短くならず、一から組む回が長くなるので、入れていません。Cargo は、package ごとの profile を環境変数からは読まないので、job の step が、ランナーの Cargo のホーム（`$CARGO_HOME/config.toml`）に `[profile.dev.package."*"]` を書きます。この変数は Cargo の設定ではなく、rust-cache のキーに値を入れるために `env` に置いています

rust-cache のキーには、`CARGO`・`RUST` などで始まる環境変数の値が入ります。これらの設定を変えた PR の CI は、main のキャッシュを読めず、すべて組み直すので長くかかります。マージのあと、main への push の CI が保存すると、元に戻ります。前と後の時間を比べるときは、キャッシュの一致した実行（ログの `full match: true`）どうしを比べます。

main への push の CI では、`ci.yml` でも `macos.yml` でも、これらの job のあとに `cache-cleanup` が動き、main のキャッシュのうち、job ごとに最新の 1 つだけを残して、古いものを消します（`scripts/cache-cleanup.ts`。試験は `scripts/cache-cleanup.test.ts`）。job は、rust-cache のキーから末尾の 2 つのハッシュを除いた前置き（`v0-rust-test-linux-Linux-x64` など）で見分けます。main 以外の ref のキャッシュと、rust-cache 以外のキャッシュ（`setup-node` のものなど）は消しません。キャッシュを消せる権限（`actions: write`）は、`cache-cleanup` の job にだけ付けます。PR の CI では `cache-cleanup` は skipped になり、何も消しません。

消すものを、消さずに確かめるには、`--dry-run` を付けて流します。

```sh
GITHUB_TOKEN=$(gh auth token) GITHUB_REPOSITORY=4rtofl/Gasho.GPUI node scripts/cache-cleanup.ts --dry-run
gh api repos/4rtofl/Gasho.GPUI/actions/caches -q '.actions_caches[] | [.key, .ref, .created_at] | @tsv'
```

## AEL

`.ael/` には、このリポジトリの設計を [AEL](https://ael.sh/docs/)（Agentic Engineering Language。[0xff-ai/ael](https://github.com/0xff-ai/ael)）の KCL で書いています（[4rtofl/Gasho.Epic#1200](https://github.com/4rtofl/Gasho.Epic/issues/1200)）。CI で確かめるのは、依存の向きだけです（[4rtofl/Gasho.Epic#2052](https://github.com/4rtofl/Gasho.Epic/issues/2052)）。ふるまいは、完了の条件ごとの試験で確かめます。

- `system.k`：コンポーネントと、持つファイル（`impl.Bind` の `owns`）・使う依存・禁じる依存（`forbids`）
- `intent.k`：届けること（Requirement）・外からの枠（Constraint）・いつも守ること（Invariant）と、確かめていないこと（`impl.Gap`）。試験とは結びません（`verified_by`・`code` は書きません）
- `reasoning.k`：決めた理由（Decision）と、確かめていない前提（Assumption）。Decision には、決めた Issue を書きます
- `changes/`：今のコードが破っている境界と、直すまで見送る検査（Waiver）

CI の `ael`（`.github/workflows/ael.yml`）は、`ael check` で、`.ael/` とコードを構文木で突き合わせます。LLM は呼びません。

- 禁じた依存（`forbids`）を破る import を足すと、理由の Decision を添えて落ちます。`forbids` を緩めずに、コードの依存の向きを直します
- ソースのファイルを足したら、受け持つコンポーネントの `owns` に入れます。どの `owns` にも当たらないファイルがあると落ちます（試験のフォルダー `tests/` のファイルは要りません）
- ファイルを消す・動かすときは、`owns` も同じ PR で直します。当たるファイルの無い `owns` が残ると落ちます
- 試験の中身を変えても、`.ael/` は直しません
- PR では、checkout したマージのコミットを、その 1 つめの親（`HEAD^1`。マージのコミットを作ったときの base）と比べ、`ael check --allow-spec-edit --incremental --base <HEAD^1 のコミット> --strict` で確かめます。base に無かった指摘だけで落ちます。base のブランチの今の先端とは比べないので、CI を待つあいだに base が進んでも、結果は変わりません（[4rtofl/Gasho.Epic#1456](https://github.com/4rtofl/Gasho.Epic/issues/1456)）。`--allow-spec-edit` は、`.ael/` の変更をコードと一緒に確かめるためのもので、変更を受け入れることではありません
- main への push では、`ael check --strict` で全体を確かめます
- 使う版は、`ael.yml` の `AEL_VERSION` の 1 か所です。リリースの `ael-x86_64-unknown-linux-gnu.tar.gz` を、同じリリースの `SHA256SUMS` で確かめてから使い、合わなければ落ちます。版を上げるのは、それだけの PR にします
- 必須のチェックではありません。落ちても PR は止まりません

### `.ael/` を変える PR

`.ael/` の変更が、親の `bump:*` を問わず人のレビュー（Gasho.Epic の CODEOWNERS の `*` の行の人の Approve）に回るのは、禁じる依存を緩めるときだけです。`forbids` の項目を減らす、`forbids` を持つコンポーネントを消す、Waiver を足す・広げる、検査から外すファイル（`kcl.mod` の `ignore`）を増やす、のどれかです。緩めるかどうかを判断できない変更も回ります。`owns` にファイルを足すだけの変更や、`forbids` を増やす変更は、親の `bump:*` のとおりに扱います。決まりの全体は、[Gasho.Epic の CONTRIBUTING.md](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md) の「AEL」にあります。

`.ael/` に合わせるためにコードを曲げることも、コードに合わせるために `.ael/` の約束を弱めることもしません。合わないときは、`impl.Gap` か Decision に書き、PR の本文で知らせます。

### エージェントが触る前に

エージェントは、コードや `.ael/` を触る前に、AEL のスキル `ael-understand` に従って `.ael/` を読みます（変えるときは `ael-code`・`ael-edit`、作り直すときは `ael-init`）。スキルは `.claude/skills/` と `.agents/skills/` に、0xff-ai/ael の v0.3.0 の `skills/` のまま置いています（Apache-2.0。`REUSE.toml`）。スキルが `verified_by`・`ael pin`・`ael diff` を勧める所は、このリポジトリでは使いません。

手元の機械では `ael` を動かしません（入れるかは利用者が決めます）。スキルが `ael map`・`ael contract <ファイル>` などを流す所では、`.ael/*.k` を直に読み、確かめは CI に任せます。落ちたら `gh run view <run> --log-failed` で読んで直します。試すときは、Draft の PR で CI を回します。

## 著作権とライセンスの表示

全てのファイルに、[REUSE](https://reuse.software/) の形で著作権とライセンスを書きます。CI の `fmt` が `reuse lint` で確かめ、表示の無いファイルがあると落ちます。

- ファイルを足したら、先頭に表示を入れます: `pipx run reuse==6.3.0 annotate --copyright 4rtofl --year <今年> --license MPL-2.0 <ファイル>`
- コメントを書けないファイル（JSON・画像・lock ファイルなど）と、作ったまま置くファイル（生成物・テストの fixture）は、`REUSE.toml` に書きます
- 第三者が作ったもの（フォント・音・絵・取り込んだ部品のコード）は、元の著作者とライセンスで書き、そのライセンスの本文を `LICENSES/` に置きます（`pipx run reuse==6.3.0 download <SPDX の ID>`）
- `reuse` は libmagic でファイルの文字コードを読みます。macOS では、先に `brew install libmagic` を入れます
