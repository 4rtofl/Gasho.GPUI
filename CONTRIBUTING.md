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
- `darwin-arm64`
- `windows-x64`
- `epic-approved`（承認の要る Epic の sub PR を、その Epic の PR の承認まで main に入れない。下）

`clippy (linux-x64)`・`test (linux-x64)`・`darwin-arm64`・`windows-x64` は、Gasho（既定のビルド）と Gasho Canary（`--features canary`）の両方を clippy と test にかけます（[docs/canary.md](docs/canary.md)）。

`epic-approved` は CI の job ではなく、Gasho.Epic の bot が PR の head に付けるコミットのステータスです（[4rtofl/Gasho.Epic#894](https://github.com/4rtofl/Gasho.Epic/issues/894)）。承認の要る Epic（Epic の bot が、その Epic の PR に承認を求めるもの）の sub PR には pending が付き、その Epic の PR が承認されると、Epic の bot が success にします。それまでは、ほかのチェックが通っても、自動でも人の手でもマージできません。ほかの PR（承認の要らない Epic の sub PR と、sub PR でない PR）には、`.github/workflows/sub-pr-auto-merge.yml` から動く Gasho.Epic の sub PR の bot（Gasho Triage の App）が、すぐ success を付けます。fork からの PR には付かないので、マージできません（fork からは PR を出さない決まりと同じです）。どの Epic が承認を要るかと、付け方の詳しいことは、[Gasho.Epic の README の「承認の要る Epic の sub PR」](https://github.com/4rtofl/Gasho.Epic/blob/main/README.md#承認の要る-epic-の-sub-prepic-approved)にあります。

AEL の `ael`（`ael.yml`）は、必須のチェックに入っていません（下の「AEL」）。

必須のチェックや、下の「手元で確かめる」のコマンドを変えたときは、このファイルを同じ PR で直します。[Gasho.Epic の CONTRIBUTING.md](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md) の必須のチェックの表も、同じ親の Issue の中で直します（[この決まりを変えるとき](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md#この決まりを変えるとき)）。

## 手元で確かめる

PR を出す前に、次だけを流します。

```sh
cargo fmt --all --check
pipx run reuse==6.3.0 lint
node scripts/check-translations.ts   # 画面の文の訳（Node.js 24。下の「画面の文」）
node --test scripts/check-translations.test.ts   # 上の検査を変えたとき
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

## 画面の文

画面の文は、コードに書かず、`locales/<言語>/<画面>.ftl` に言語ごとに書きます（`src/i18n.rs`）。文を足す・変える PR には、**`locales/` にあるすべての言語の訳を入れます。** 足し方と訳し方は、エージェント向けのスキル [translate-texts](.agents/skills/translate-texts/SKILL.md) に、用語の訳は[用語集](locales/glossary.md)にあります（[4rtofl/Gasho.Epic#1309](https://github.com/4rtofl/Gasho.Epic/issues/1309)）。スキルは `.claude/skills/` と `.agents/skills/` に同じものを置くので、直すときは両方を直します。

CI の `fmt` が `scripts/check-translations.ts` で確かめ、次のどれかがあると落ちます。検査はビルドも AI の呼び出しもせず、訳の自然さは調べません。

- どれかの言語に訳が無い文、どこからも使っていない文
- 日本語の文を変えたあと、訳を直していない文
- 差し込み（`{ $name }`）の名前が、日本語と合わない訳
- `src/` に直接書いた日本語。コメント・試験・`eprintln!` の文は調べません

手元で `node scripts/check-translations.ts` を流すと、足りないものを出し、どの日本語から訳したかの記録（`locales/<言語>/translated-from.txt`）を書きます。記録は手で直さず、一緒にコミットします。日本語の誤字を直しただけで、訳がそのままで合うときは、`--still-fits <id>` を付けて流します。

### まだ移していないファイル

`locales/not-moved.txt` に並ぶファイルには、日本語の文がまだ直接書いてあります（[4rtofl/Gasho.Epic#1290](https://github.com/4rtofl/Gasho.Epic/issues/1290) で移します）。この一覧は減らすことだけでき、ファイルを足すと `fmt` が落ちます。そのため、次のようになります。

- **新しい `.rs` のファイルには、日本語の文を直接書けません。** 文は、初めから `locales/` に書きます
- 一覧のファイルを 2 つに分けるときや、名前を変えるときは、新しいファイルに入る文を `locales/` に移します
- 一覧のファイルから日本語が無くなったら、一覧から消します（手元で検査を流すと消えます）
- 日本語の文が、この検査を通らずに main に入っていたファイル（検査が入る前に CI を終えていた PR のものなど）だけは、一覧に足せます

## CI のキャッシュ

`ci.yml` の `clippy (linux-x64)`・`test (linux-x64)`・`darwin-arm64`・`windows-x64` は、`target/` を [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache) でキャッシュします。キャッシュを保存するのは main への push の CI だけで、PR の CI は main のキャッシュを読むだけです。リポジトリのキャッシュの上限は 10 GB で、1 つが 0.5〜1.7 GB あります。

main への push の CI では、この 4 つの job のあとに `cache-cleanup` が動き、main のキャッシュのうち、job ごとに最新の 1 つだけを残して、古いものを消します（`scripts/cache-cleanup.ts`。試験は `scripts/cache-cleanup.test.ts`）。job は、rust-cache のキーから末尾の 2 つのハッシュを除いた前置き（`v0-rust-test-linux-Linux-x64` など）で見分けます。main 以外の ref のキャッシュと、rust-cache 以外のキャッシュ（`setup-node` のものなど）は消しません。キャッシュを消せる権限（`actions: write`）は、この job にだけ付けます。PR の CI では `cache-cleanup` は skipped になり、何も消しません。

消すものを、消さずに確かめるには、`--dry-run` を付けて流します。

```sh
GITHUB_TOKEN=$(gh auth token) GITHUB_REPOSITORY=4rtofl/Gasho.GPUI node scripts/cache-cleanup.ts --dry-run
gh api repos/4rtofl/Gasho.GPUI/actions/caches -q '.actions_caches[] | [.key, .ref, .created_at] | @tsv'
```

## AEL

`.ael/` には、このリポジトリの設計を [AEL](https://ael.sh/docs/)（Agentic Engineering Language。[0xff-ai/ael](https://github.com/0xff-ai/ael)）の KCL で書いています（[4rtofl/Gasho.Epic#1200](https://github.com/4rtofl/Gasho.Epic/issues/1200)）。主なコンポーネントと、それが持つファイル（`impl.Bind` の `owns`）、禁じる依存（`forbids`）とその理由の Decision、守っている不変条件と、それを確かめる試験（`verified_by`）、確かめていないこと（`impl.Gap`）です。

- `system.k`：コンポーネントと、持つファイル・使う依存・禁じる依存
- `intent.k`：届けること（Requirement）・外からの枠（Constraint）・いつも守ること（Invariant）と、結んだ試験
- `reasoning.k`：決めた理由（Decision）と、確かめていない前提（Assumption）。Decision には、決めた Issue を書きます
- `ael.pins`：結んだ試験と記号のハッシュ。`ael pin` だけが作ります（下）

CI の `ael`（`.github/workflows/ael.yml`）は、`ael check` で、`.ael/` とコードを構文木で突き合わせます。LLM は呼びません。禁じた依存を破る import を足すと、理由の Decision を添えて落ちます。

- PR では、base の先端とのマージを `ael check --allow-spec-edit --incremental --base origin/<base> --strict` と `ael diff --base origin/<base> --fail-on-breaking HEAD` で確かめます。base に無かった指摘だけで落ちます。base に `.ael/kcl.mod` が無い PR（初めて `.ael/` を入れる PR）では、`ael diff` は表示だけにします（`[ael] ignore` が「足した ignore」と数えられて必ず落ちるため。初稿の受け入れは、Epic の PR の人のレビューで決めます）。`--allow-spec-edit` は、`.ael/` の変更をコードと一緒に確かめるためのもので、変更を受け入れることではありません
- main への push では、`ael check --strict` で全体を確かめます
- 使う版は、`ael.yml` の `AEL_VERSION` の 1 か所です。リリースの `ael-x86_64-unknown-linux-gnu.tar.gz` を、同じリリースの `SHA256SUMS` で確かめてから使い、合わなければ落ちます。版を上げるのは、それだけの PR にします
- 必須のチェックには、まだ入れていません。2 週の様子見のあとに、別の Issue で決めます

### `.ael/` を変える PR

`.ael/` の下（`ael.pins` を含む）を変える PR は、親の `bump:*` を問わず、人のレビュー（CODEOWNERS の `*` の行の人の Approve）に回ります。設計の境界や理由を変えることは、エージェントだけで決めません。`.ael/` に合わせるためにコードを曲げることも、コードに合わせるために `.ael/` の約束を弱めることもしません。合わないときは、`impl.Gap` か Decision に書き、PR の本文で知らせます。

### エージェントが触る前に

エージェントは、コードや `.ael/` を触る前に、AEL のスキル `ael-understand` に従って `.ael/` を読みます（変えるときは `ael-code`・`ael-edit`、作り直すときは `ael-init`）。スキルは `.claude/skills/` と `.agents/skills/` に、0xff-ai/ael の v0.3.0 の `skills/` のまま置いています（Apache-2.0。`REUSE.toml`）。

手元の機械では `ael` を動かしません（入れるかは利用者が決めます）。スキルが `ael map`・`ael contract <ファイル>` などを流す所では、`.ael/*.k` を直に読み、確かめは CI に任せます。落ちたら `gh run view <run> --log-failed` で読んで直します。試すときは、Draft の PR で CI を回します。

### `ael.pins` を作り直す

結んだ試験や記号（`verified_by`・`code`）を足す・変える・消すと、`ael.pins` の作り直しが要ります（`pin/needs-update` や `drift/verifier-modified` で落ちます）。`ael` の job は、確かめの結果にかかわらず、最後に `ael pin` を流し、作り直した `.ael/ael.pins` を Artifact `ael-pins` に上げます。それを受け取り、手元との差分を読んで（結び先が意図どおりか、関わりのない項目が変わっていないか）、コミットします。

```sh
dir=$(mktemp -d)
gh run download <run> -R 4rtofl/Gasho.GPUI -n ael-pins -D "$dir"
cp "$dir/ael.pins" .ael/ael.pins
git diff .ael/ael.pins
```

試験の中身を変えたために `drift/verifier-modified` で落ちたときは、試験が約束を弱めていないかを先に読みます。弱めていなければ、作り直した `ael.pins` をコミットします。この変更も、人のレビューに回ります。

## 著作権とライセンスの表示

全てのファイルに、[REUSE](https://reuse.software/) の形で著作権とライセンスを書きます。CI の `fmt` が `reuse lint` で確かめ、表示の無いファイルがあると落ちます。

- ファイルを足したら、先頭に表示を入れます: `pipx run reuse==6.3.0 annotate --copyright 4rtofl --year <今年> --license MPL-2.0 <ファイル>`
- コメントを書けないファイル（JSON・画像・lock ファイルなど）と、作ったまま置くファイル（生成物・テストの fixture）は、`REUSE.toml` に書きます
- 第三者が作ったもの（フォント・音・絵・取り込んだ部品のコード）は、元の著作者とライセンスで書き、そのライセンスの本文を `LICENSES/` に置きます（`pipx run reuse==6.3.0 download <SPDX の ID>`）
- `reuse` は libmagic でファイルの文字コードを読みます。macOS では、先に `brew install libmagic` を入れます
