---
# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0
name: translate-texts
description: Gasho.GPUI の画面に出す文（ボタン・見出し・説明・ツールチップ・エラー・通知・読み上げの名前など）を足す・変える・消すとき、画面や機能を作っていて文が 1 つでも要るとき、言語を足すときに使う。文は src/ と crates/core/src/ に書かず、locales/ のすべての言語に書く。scripts/check-translations.ts（CI の fmt）が落ちたときにも使う。
---

# 画面の文を足す・変える・訳す

画面の文は、`locales/<言語のタグ>/<画面>.ftl` に言語ごとに書き、コードからは `i18n::text("<id>")` で引きます（`crates/core/src/i18n.rs`）。`locales/` の下のフォルダー 1 つが、1 つの言語です。

文を足す・変える変更には、**すべての言語の訳を同じ PR に入れます。** 訳を頼まれていなくても、自分で訳します。揃っていないと、必須のチェック `fmt` が落ちます。

## 文を足す

1. `ls locales` で言語を確かめ、[用語集](../../../locales/glossary.md)を読みます
2. `locales/ja/<画面>.ftl` に、日本語の文を足します。id は、ファイルの名前から始めます（`settings.ftl` なら `settings-text-size`）。文だけではどこに出るかが分からないときは、上の行にコメントを英語で書きます
3. ほかのすべての言語の、同じ名前のファイルに、同じ id で訳を足します
4. コードから引きます。id は、変数で組み立てずにそのまま書きます

   ```rust
   i18n::text("conversation-copy")
   i18n::text_with("conversation-tools", [("count", calls.len().into())])
   ```

5. `node scripts/check-translations.ts` を流し、出た指摘を直します。どの日本語から訳したかを `locales/<言語>/translated-from.txt` に書くので、一緒にコミットします

新しい `.ftl` を作ったときは、`crates/core/src/i18n.rs` の `language!` にも足します。

どのファイルでも、`src/`・`crates/core/src/`・`crates/primitives/src/`・`crates/ui-kit/src/` に日本語を直接書くと検査が落ちます。利用者が打った文や gasho-hub から届いた文と比べる語のように、画面に出ない日本語だけは、`not_shown!( … )`（`crates/core/src/i18n.rs`）に入れます。

よく使う書き方は、`crates/core/src/i18n.rs` にあります。

- 文の途中に、名前やコードを別の見た目で描くとき：`i18n::around("<id>", "<差し込みの名前>", [ほかの差し込み])` が、その前と後ろの文を返します
- 並べるとき：「a、b」は `i18n::listed`、「a・b」は `i18n::dotted`
- 日付：`i18n::dates`。何分前・かかった時間は `usage::relative_time`・`usage::elapsed_time`
- 数：`{ $count }` に整数を渡すと 3 桁ごとに区切ります。区切らないときは `i18n::plain(n)` を渡します
- 入力欄が空のときの文：`Placeholder::Text("<id>")`（`src/ui/input.rs`）。言語を変えると、欄を作り直さずに変わります

言語はアプリを動かしたまま変わるので、引いた文を `static` や `LazyLock` に入れません。文の一致で動きを決めず、値や id で決めます。

## 文を変える・消す

- 日本語の文を変えたら、ほかのすべての言語の訳も直し、`node scripts/check-translations.ts` を流します
- 誤字を直しただけのように、訳がそのままで合うときは、訳を 1 つずつ読んで確かめてから `node scripts/check-translations.ts --still-fits <id>` を流します
- 使わなくなった文は、すべての言語から消します

## 訳し方

- 意味を訳します。日本語の語順や「〜します」の形に合わせず、その言語のアプリで普通に使う言い方にします
- 用語集の語は、用語集のとおりに訳します。載っていない用語を訳すときは、`locales/` の今の訳に合わせ、何度も使いそうなら用語集に足します
- 製品やコマンドの名前（Gasho・Claude Code・gasho-daemon・GitHub など）、ファイルの名前、キーの名前は訳しません
- 1 つの文は、1 つの id にします。文を切って、コードでつなぎません（語順は言語で変わります）。間に入る名前や数は `{ $name }` で差し込みます
- 差し込みの名前は、日本語と同じにします。置く場所は、言語に合わせて動かします
- 数で形の変わる言語では、その言語の形をすべて書きます。`*[other]` の形には、必ず数を入れます

  ```ftl
  conversation-tools = { $count ->
      [one] { $count } tool call
     *[other] { $count } tool calls
  }
  ```

- 文の始めか終わりに空白が要るときは、`{ " " }` と書きます
- ボタンや見出しは短くします。入る幅は日本語の文に合わせてあります

使える書き方は、`{ $name }`・`{ "文字" }`・上の数の形だけです。Fluent のほかの書き方（term・attribute・関数・ほかの文の参照）は、検査がエラーにします。

### 英語

- 文の始めだけを大文字にします（`Text size`）。ボタンは動詞で始めます（`Copy`）
- ボタンと見出しには、終わりのピリオドを付けません。説明とエラーの文には付けます
- 「〜できませんでした」は `Couldn’t …`、「〜できません」は `Can’t …` にします。アポストロフィーは `’`、引用符は `“ ”` を使います

### アラビア語・ヘブライ語

- 数の形は、アラビア語が `[one]`・`[two]`・`[few]`・`[many]`・`*[other]`、ヘブライ語が `[one]`・`[two]`・`*[other]` です。`[one]` と `[two]` は、数字を出さずに語で書いてかまいません（`جلسة واحدة`・`جلستان`）
- 使う人の性を決めない言い方にします。ボタンは動名詞にします（`حفظ`・`שמירה`）
- 記号は、アラビア語が `،` `؛` `؟` `«»`、ヘブライ語が `,` `?` `"…"` です。数字は 0〜9 のままです
- ラテン文字の名前の前に語を付けるときは、アラビア語が `بـ Gasho`、ヘブライ語が `ב-Gasho` です
- 画面は右から左に並ぶので、「A → B」の矢印は `←` にし、画面の「左」「右」は入れ替えます
- 差し込みの前後には、向きの印（目に見えない文字）が自動で付きます。文に直接書くラテン文字のうち、端に記号のあるもの（`/rename`・`Ctrl+]`・`~/.qwen/`）と、差し込みを記号でつなぐ時刻や番号は、そのままだと記号や数が反対の順に出るので、自分で挟みます

  ```ftl
  dialogs-session-rename-claude = … עם { "\u2066/rename\u2069" } …
  composer-schedule-at = { $date }، الساعة { "\u2066" }{ $hour }:{ $minute }{ "\u2069" }
  ```

## 言語を足す

1. `locales/` に、BCP 47 のタグの名前でフォルダーを作り、ほかの言語と同じファイルをすべて訳します
2. すべての言語の `language.ftl` に、`language-name-<タグ>`（その言語の名前）を足します
3. `crates/core/src/i18n.rs` に `language!` で足し、`crates/core/src/trial/canary.rs` の `LANGUAGES` に並べます
4. 用語集に、その言語の列を足します
5. 作業中に出る語を、`crates/core/src/working/phrases.txt` の終わりに足します。無いと、英語の語が出ます

検査は `locales/` のフォルダーを読むので、変えずに済みます。
