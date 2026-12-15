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

必須のチェックや、下の「手元で確かめる」のコマンドを変えたときは、このファイルを同じ PR で直します。[Gasho.Epic の CONTRIBUTING.md](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md) の必須のチェックの表も、同じ親の Issue の中で直します（[この決まりを変えるとき](https://github.com/4rtofl/Gasho.Epic/blob/main/CONTRIBUTING.md#この決まりを変えるとき)）。

## 手元で確かめる

PR を出す前に、次を流します。

Linux では、先に `sudo apt-get install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libfreetype-dev` が要ります。

```sh
cargo fmt --all --check
pipx run reuse==6.3.0 lint
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

### 前の会話を読み込んだときの表示位置

前の範囲を先頭に足したときに表示位置を合わせる処理（`src/ui/detail.rs` の `AnchorElement` と `prepend_anchor`）は、ウィンドウを描かない試験では確かめられません。この処理や会話の行の組み立てを変えたときは、上のコマンドに加えて、アプリで次を確かめます。

1. GPUI で、Claude Code 以外のエージェント（Codex など）のセッションのうち、数ページ分（50 件ずつ）の履歴がある会話を開きます。Claude Code のセッションはやりとりを 1 件ずつめくる画面になるので、会話全体をスクロールできるこれらのセッションで確かめます。
2. ウィンドウ全体の録画を、画面のリフレッシュレート以上のフレームレートで始めます。会話を少しずつ上にスクロールし、前の範囲が読み込まれるよう、操作のたびに少し待ちます。
3. 録画をコマ送りし、前の範囲が追加される直前と直後を比べます。会話欄の上端付近で見えていた同じ発言が、追加された最初のフレームから会話欄の上端に対して同じ高さにあることを確かめます。前の範囲が追加されたことは、そのあとさらに上へスクロールして確かめられます。
4. ページの境目にツールの呼び出しと結果がまたがる会話でも繰り返します。先頭に見えていた結果が、追加された呼び出しと同じ行にまとまる場合は、その後ろで追加の前後両方に見えている最初の行の高さを比べます。

## 著作権とライセンスの表示

全てのファイルに、[REUSE](https://reuse.software/) の形で著作権とライセンスを書きます。CI の `fmt` が `reuse lint` で確かめ、表示の無いファイルがあると落ちます。

- ファイルを足したら、先頭に表示を入れます: `pipx run reuse==6.3.0 annotate --copyright 4rtofl --year <今年> --license MPL-2.0 <ファイル>`
- コメントを書けないファイル（JSON・画像・lock ファイルなど）と、作ったまま置くファイル（生成物・テストの fixture）は、`REUSE.toml` に書きます
- 第三者が作ったもの（フォント・音・絵・取り込んだ部品のコード）は、元の著作者とライセンスで書き、そのライセンスの本文を `LICENSES/` に置きます（`pipx run reuse==6.3.0 download <SPDX の ID>`）
- `reuse` は libmagic でファイルの文字コードを読みます。macOS では、先に `brew install libmagic` を入れます
