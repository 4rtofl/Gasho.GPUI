<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Gasho.GPUI への貢献

貢献の決まり（Issue の立て方、ブランチ、PR、レビューとマージ、リリース）は、Gasho のすべてのリポジトリで共通で、[Gasho.Epic の CONTRIBUTING.md](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md) にあります。ここには、このリポジトリだけのことを書きます。

## 必須のチェック

main のルールセットは、PR に次のチェックを求めます。すべて通らないと、マージできません。

- `fmt`（`reuse lint` も流す。下の「著作権とライセンスの表示」）
- `clippy (linux-x64)`
- `test (linux-x64)`
- `darwin-arm64`
- `windows-x64`
- `epic-approved`（承認の要る Epic の sub PR を、その Epic の PR の承認まで main に入れない。下）

`clippy (linux-x64)`・`test (linux-x64)`・`darwin-arm64`・`windows-x64` は、Gasho（既定のビルド）と Gasho Canary（`--features canary`）の両方を clippy と test にかけます（[docs/canary.md](docs/canary.md)）。

`epic-approved` は CI の job ではなく、Gasho.Epic の bot が PR の head に付けるコミットのステータスです（[4rtofl/Gasho.Epic#894](https://github.com/4rtofl/Gasho.Epic/issues/894)）。承認の要る Epic（Epic の bot が、その Epic の PR に承認を求めるもの）の sub PR には pending が付き、その Epic の PR が承認されると、Epic の bot が success にします。それまでは、ほかのチェックが通っても、自動でも人の手でもマージできません。ほかの PR（承認の要らない Epic の sub PR と、sub PR でない PR）には、`.github/workflows/sub-pr-auto-merge.yml` から動く Gasho.Epic の sub PR の bot（Gasho Triage の App）が、すぐ success を付けます。fork からの PR には付かないので、マージできません（fork からは PR を出さない決まりと同じです）。どの Epic が承認を要るかと、付け方の詳しいことは、[Gasho.Epic の README の「承認の要る Epic の sub PR」](https://github.com/4rtofl/Gasho.Epic/blob/main/README.md#承認の要る-epic-の-sub-prepic-approved)にあります。

必須のチェックや、下の「手元で確かめる」のコマンドを変えたときは、このファイルを同じ PR で直します。[Gasho.Epic の CONTRIBUTING.md](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md) の必須のチェックの表も、同じ親の Issue の中で直します（[この決まりを変えるとき](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md#この決まりを変えるとき)）。

## 手元で確かめる

PR を出す前に、次だけを流します。

```sh
cargo fmt --all --check
pipx run reuse==6.3.0 lint
(cd infra/install && npm test)   # infra/install の Worker を変えたとき（Node.js 24。CI の install-worker と同じ）
```

`cargo build`・`cargo clippy`・`cargo test` は手元で流しません。clippy と test は PR の CI（`ci.yml`）に任せ、落ちたら `gh run view <run> --log-failed` で読んで直します。試す前にマージされたくないときは、Draft の PR で CI を回します。sub PR の自動マージは Draft を対象にせず、CI は Draft でも走ります。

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

`build.yml` を変えた PR では、`pull_request` でも走ります（その PR の run から同じように受け取れます）。Artifact は Ubuntu 24.04（glibc 2.39）で作るので、それより古い glibc の機械では動きません。動かすには、Ubuntu なら `libxkbcommon-x11-0` が要ります（`sudo apt-get install libxkbcommon-x11-0`）。画面を撮るコンテナ `gasho-senju-spike:xvfb` には、もう入っています。

### 前の会話を読み込んだときの表示位置

前の範囲を先頭に足したときに表示位置を合わせる処理（`src/ui/detail.rs` の `AnchorElement` と `prepend_anchor`）は、ウィンドウを描かない試験では確かめられません。この処理や会話の行の組み立てを変えたときは、上のコマンドに加えて、アプリで次を確かめます。

1. GPUI で、Claude Code 以外のエージェント（Codex など）のセッションのうち、数ページ分（50 件ずつ）の履歴がある会話を開きます。Claude Code のセッションはやりとりを 1 件ずつめくる画面になるので、会話全体をスクロールできるこれらのセッションで確かめます。
2. ウィンドウ全体の録画を、画面のリフレッシュレート以上のフレームレートで始めます。会話を少しずつ上にスクロールし、前の範囲が読み込まれるよう、操作のたびに少し待ちます。
3. 録画をコマ送りし、前の範囲が追加される直前と直後を比べます。会話欄の上端付近で見えていた同じ発言が、追加された最初のフレームから会話欄の上端に対して同じ高さにあることを確かめます。前の範囲が追加されたことは、そのあとさらに上へスクロールして確かめられます。
4. ページの境目にツールの呼び出しと結果がまたがる会話でも繰り返します。先頭に見えていた結果が、追加された呼び出しと同じ行にまとまる場合は、その後ろで追加の前後両方に見えている最初の行の高さを比べます。

## CI のキャッシュ

`ci.yml` の `clippy (linux-x64)`・`test (linux-x64)`・`darwin-arm64`・`windows-x64` は、`target/` を [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache) でキャッシュします。キャッシュを保存するのは main への push の CI だけで、PR の CI は main のキャッシュを読むだけです。リポジトリのキャッシュの上限は 10 GB で、1 つが 0.5〜1.7 GB あります。

main への push の CI では、この 4 つの job のあとに `cache-cleanup` が動き、main のキャッシュのうち、job ごとに最新の 1 つだけを残して、古いものを消します（`scripts/cache-cleanup.ts`。試験は `scripts/cache-cleanup.test.ts`）。job は、rust-cache のキーから末尾の 2 つのハッシュを除いた前置き（`v0-rust-test-linux-Linux-x64` など）で見分けます。main 以外の ref のキャッシュと、rust-cache 以外のキャッシュ（`setup-node` のものなど）は消しません。キャッシュを消せる権限（`actions: write`）は、この job にだけ付けます。PR の CI では `cache-cleanup` は skipped になり、何も消しません。

消すものを、消さずに確かめるには、`--dry-run` を付けて流します。

```sh
GITHUB_TOKEN=$(gh auth token) GITHUB_REPOSITORY=4rtofl/Gasho.GPUI node scripts/cache-cleanup.ts --dry-run
gh api repos/4rtofl/Gasho.GPUI/actions/caches -q '.actions_caches[] | [.key, .ref, .created_at] | @tsv'
```

## 著作権とライセンスの表示

全てのファイルに、[REUSE](https://reuse.software/) の形で著作権とライセンスを書きます。CI の `fmt` が `reuse lint` で確かめ、表示の無いファイルがあると落ちます。

- ファイルを足したら、先頭に表示を入れます: `pipx run reuse==6.3.0 annotate --copyright 4rtofl --year <今年> --license MPL-2.0 <ファイル>`
- コメントを書けないファイル（JSON・画像・lock ファイルなど）と、作ったまま置くファイル（生成物・テストの fixture）は、`REUSE.toml` に書きます
- 第三者が作ったもの（フォント・音・絵・取り込んだ部品のコード）は、元の著作者とライセンスで書き、そのライセンスの本文を `LICENSES/` に置きます（`pipx run reuse==6.3.0 download <SPDX の ID>`）
- `reuse` は libmagic でファイルの文字コードを読みます。macOS では、先に `brew install libmagic` を入れます
