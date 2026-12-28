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

## The pages of a PDF, and why they are not shown

viewer-pdf-broken = ファイルを開けませんでした。PDF として読めません。壊れている可能性があります。
viewer-pdf-locked = パスワードが付いているので、開けません。
viewer-pdf-unknown-lock = この PDF の暗号化の方式には対応していないので、開けません。
# { $why }: viewer-page-timed-out or viewer-page-stopped.
viewer-page-not-shown = このページは表示できません。{ $why }
# Drawn for another zoom, which is still shown.
viewer-page-not-shown-zoomed = このページは、この倍率では表示できません。{ $why }
viewer-page-timed-out = 30 秒たっても描き終わらないので、止めました。
viewer-page-stopped = 描く処理が、途中で止まりました。
viewer-page-drawing = 描いています…
# On a page too small for the texts above, where a line is 50 pixels wide.
viewer-page-not-shown-short = 描けません
viewer-page-drawing-short = 描画中…

## Under the box, how large the pages are shown

viewer-zoom = 倍率
viewer-zoom-in = 拡大
viewer-zoom-out = 縮小
viewer-zoom-width = 幅に合わせる
viewer-zoom-width-tip = ページの幅を、枠の幅に合わせる

## Of an Excel file, and the table of a sheet of it

viewer-excel-locked = パスワードなどで保護されているので、開けません。
viewer-excel-broken = ファイルを開けませんでした。壊れているか、Excel のファイルではありません。
viewer-excel-too-wide = 使っているセルの範囲が広すぎるので、表示できません。「別のアプリで開く」で、Excel などで開いてください。
viewer-sheet-empty = このシートには、表示できるセルがありません。
viewer-sheet-not-read = このシートは読めませんでした。「別のアプリで開く」で開いてください。
viewer-sheet-timed-out = このシートは、30 秒たっても読み終わらないので、読むのを止めました。「別のアプリで開く」で開いてください。
# Under a table too large to show whole. { $count }: the rows shown, from the first.
viewer-table-cut = 大きいので、{ $count } 行めまで表示しています。
# The same, with the last of those rows not whole.
viewer-table-cut-in-row = 大きいので、{ $count } 行めの途中まで表示しています。

## Of a CSV or a TSV

# Which cell is picked, before its text. { $row }: its row in the file, the heading being 1. { $column }: the name of its column.
viewer-table-cell = { $row } 行め · { $column }

## Of a SQLite database, and the rows of a table of it

viewer-database-not-sqlite = ファイルを開けませんでした。暗号化されているか、SQLite のデータベースではありません。
viewer-database-broken = ファイルを開けませんでした。壊れているので、読み取れません。
viewer-database-no-tables = 表がありません。
viewer-database-table-unread = この表の行は、読み取れませんでした。
# Under the list of the tables. WAL is a mode of SQLite, which keeps what is written last in another file.
viewer-database-wal = WAL モードのデータベースです。書き込んだばかりの行は、まだ出ないことがあります。
# Beside the name of a table, in a narrow list: how many rows it has.
viewer-database-rows = { $count } 行
# The same of a broken table, which may have more that can't be read.
viewer-database-rows-or-more = { $count } 行以上
# Under the rows of a table.
viewer-database-rows-cut = 大きい値があるので、表示していない行があります。
viewer-database-rows-unread = 読み取れなかった行があります。
# In a cell, in place of its value. { $size }: such as 4.9 KB.
viewer-database-cell-unread = 読み取れません
viewer-database-cell-text = テキスト { $size }
viewer-database-cell-binary = バイナリ { $size }
