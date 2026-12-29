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

## A Mermaid drawn as a diagram, in a file or in the conversation (diagram_pane.rs, diagram_fence.rs, mermaid.rs)

# What a diagram of the conversation is called, also as the file it is saved in.
viewer-diagram-name = Mermaid の図
# In the file panel.
viewer-diagram-reading = 図にしています…
viewer-diagram-scale = 倍率
viewer-diagram-fit = 全体を表示
viewer-diagram-fit-tip = 図の全体が収まる大きさに戻す
viewer-diagram-large = 大きく見る
viewer-diagram-large-tip = ウィンドウ全体で見る
viewer-diagram-save = 画像で保存
viewer-diagram-save-tip = 図を PNG の画像で、この端末に保存する
# { $file }: where it is saved.
viewer-diagram-saved = 保存しました: { $file }
viewer-diagram-not-saved = 保存できませんでした: { $error }
# Why it was not saved, after the text above.
viewer-diagram-no-picture = 画像にできませんでした
viewer-diagram-no-dialog = 保存先ダイアログを開けませんでした: { $error }
# In place of the diagram.
viewer-diagram-not-painted = 図を描けませんでした。
# Over its text.
viewer-diagram-too-large = 大きすぎるので、図にできません。テキストで表示しています。
viewer-diagram-too-long = 図にするのに時間がかかりすぎるので、止めました。テキストで表示しています。
viewer-diagram-failed = 図にできませんでした。テキストで表示しています。
viewer-mermaid-no-kind = 先頭に図の種類（flowchart など）が無いので、図にできません。テキストで表示しています。
# { $kind }: as Mermaid names it, such as pie.
viewer-mermaid-other-kind = 図にできるのは、フローチャートとシーケンス図です。この図（{ $kind }）は、テキストで表示しています。
viewer-mermaid-not-yet = まだ対応していない書き方があるので、図にできません。テキストで表示しています。
viewer-mermaid-broken = Mermaid の文法が間違っています。テキストで表示しています。
viewer-mermaid-broken-at = Mermaid の文法が間違っています（{ $line } 行目）。テキストで表示しています。
# In place of what is in the file.
viewer-mermaid-too-large = 大きすぎるので、中身は表示しません。Mermaid の図を表示できるのは、1MB までです。

## Of an Excel file, and the table of a sheet of it

viewer-excel-locked = パスワードなどで保護されているので、開けません。
viewer-excel-broken = ファイルを開けませんでした。壊れているか、Excel のファイルではありません。
viewer-excel-too-wide = 使っているセルの範囲が広すぎるので、表示できません。「別のアプリで開く」で、Excel などで開いてください。
viewer-sheet-empty = このシートには、表示できるセルがありません。
viewer-sheet-not-read = このシートは読めませんでした。「別のアプリで開く」で開いてください。
viewer-sheet-timed-out = このシートは、30 秒たっても読み終わらないので、読むのを止めました。「別のアプリで開く」で開いてください。
# Under a table too large to show whole. { $count }: the rows shown, from the first.
viewer-table-cut = 大きいので、{ $count } 行めまで表示しています。
