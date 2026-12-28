# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The Viewer, a file open over the whole window (src/ui/file_viewer.rs, src/ui/file_viewer/).

## Its buttons, and what comes of them

# In the file panel, which cannot show the file itself.
viewer-open = ビューアーで開く
viewer-close = 閉じる（Esc）
viewer-open-elsewhere = 別のアプリで開く
viewer-open-elsewhere-tip = この端末に読み取り専用で保存して、OS が決めているアプリで開く
viewer-opening = 開いています…
# { $file }: where it is saved.
viewer-opened = 別のアプリに渡しました。開かないときは、保存したファイルを直接開いてください: { $file }
viewer-not-opened = 別のアプリで開けませんでした: { $error }
# Why it was not opened in another app, after the text above.
viewer-folder-not-made = 保存するフォルダーを作れませんでした: { $error }
viewer-save = 保存
viewer-save-tip = この端末に保存する
viewer-save-tip-busy = ほかのファイルを保存しています。終わったら、保存できます。
viewer-saving = 保存中…

## Under the box, before the file's size

# { $extension }: in capitals, such as ZIP.
viewer-kind = { $extension } ファイル
viewer-kind-unknown = ファイル

## In the box, in place of what is in the file

viewer-loading = 読み込み中…
viewer-empty = 空のファイルです。
viewer-offline = working server がオフラインなので、ファイルを読めません。つながってから、開き直してください。
viewer-too-large = 50MB を超える大きなファイルなので、中身は表示しません。「保存」を押すと、この端末に保存できます。
viewer-text-too-large = 大きすぎるので、中身は表示しません。テキストを表示できるのは 1MB までです。
viewer-not-shown = この形式の中身は表示できません。
# Of a file over 1 MB, which may be a text by any name.
viewer-not-shown-large = この形式の中身は表示できません（テキストのファイルなら、1MB まで表示できます）。
viewer-not-text = UTF-8 のテキストとして読めないので、中身は表示できません。文字コードが違うか、テキストではありません。
viewer-reader-stopped = ファイルを開けませんでした。中身を読み取る処理が、途中で止まりました。
viewer-timed-out = ファイルを開けませんでした。30 秒たっても中身を読み終わらないので、止めました。
# The Viewer was closed meanwhile.
viewer-given-up = ファイルを読むのをやめました。

## A JSON or a JSONL drawn as a tree (json_pane.rs)

# In the search field, while nothing is typed: it looks through the names and the values.
viewer-json-search = 名前と値を検索
viewer-json-not-found = 見つかりません
# To the one found before or after.
viewer-json-previous = 前へ
viewer-json-next = 次へ
# The way to a value, such as a.b[0].
viewer-json-copy-path = 道をコピー
viewer-json-copy-value = 値をコピー
viewer-json-copied = コピーしました
# In the row of a line of a JSONL.
viewer-json-line-broken = JSON として読めません
# Over its text.
viewer-json-broken = JSON の文法が間違っています（{ $line } 行目）。テキストで表示しています。
viewer-json-broken-large = JSON の文法が間違っています（{ $line } 行目）。テキストで表示できるのは、1MB までです。
viewer-json-too-many = 項目が 60 万個を超えるので、中身は表示しません。
viewer-json-too-large = 大きすぎるので、中身は表示しません。JSON を表示できるのは、10MB までです。

## A Jupyter Notebook drawn as its cells (notebook.rs, notebook_pane.rs)

# Over its text.
viewer-notebook-not-one = Jupyter Notebook の形になっていません。テキストで表示しています。
viewer-notebook-not-one-large = Jupyter Notebook の形になっていません。テキストで表示できるのは、1MB までです。
viewer-notebook-old = 古い形式（nbformat 3 以前）の Jupyter Notebook なので、セルに分けて表示できません。テキストで表示しています。
viewer-notebook-old-large = 古い形式（nbformat 3 以前）の Jupyter Notebook なので、セルに分けて表示できません。テキストで表示できるのは、1MB までです。
viewer-notebook-empty = セルがありません。
# Under the last cell drawn.
viewer-notebook-more-cells = 大きいので、残りの { $count } 個のセルは表示していません。
# In place of a cell, or of a result of its code.
viewer-notebook-large-cell = 大きいので、このセルは表示していません。
viewer-notebook-more-results = 多いので、残りの { $count } 個の結果は表示していません。
viewer-notebook-more-lines = 長いので、残りの { $count } 行は表示していません。
# Over its source. The same with “-pictures”: over its source too, with the pictures in it drawn under that.
viewer-notebook-html-cell = このセルは HTML なので、ここでは表示できません。
viewer-notebook-html-cell-pictures = このセルは HTML なので、ここでは画像だけを表示します。
viewer-notebook-html-attachment = この添付は HTML なので、ここでは表示できません。
viewer-notebook-html-attachment-pictures = この添付は HTML なので、ここでは画像だけを表示します。
viewer-notebook-html-result = この結果は HTML なので、ここでは表示できません。
viewer-notebook-html-result-pictures = この結果は HTML なので、ここでは画像だけを表示します。
# { $type }: its MIME type, such as image/tiff.
viewer-notebook-attachment-not-shown = この添付（{ $type }）は、ここでは表示できません。
viewer-notebook-result-not-shown = この結果（{ $type }）は、ここでは表示できません。
viewer-notebook-picture-too-large = 画像が大きすぎるので、表示できません。
viewer-notebook-picture-not-read = 画像を表示できませんでした。
