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

## A 3D model

# Why it is not shown.
viewer-model-broken = ファイルが壊れているので、開けませんでした。
viewer-model-empty = 3D の形（面）が入っていないので、表示できません。
viewer-model-too-fine = 形が細かすぎるので、表示できません。
viewer-model-too-complex = 形が複雑すぎるので、表示できません。
viewer-model-version = glTF { $version } のファイルは表示できません（表示できるのは 2 です）。
# { $name }: an extension of glTF, such as KHR_draco_mesh_compression.
viewer-model-needs = { $name } を使うファイルには対応していないので、表示できません。
viewer-model-elsewhere = 中身の一部が別のファイルにあるので、表示できません。
# Under the box: how large the model is, in no unit the file tells, or in meters.
viewer-model-size = 縦 { $depth } × 横 { $width } × 高さ { $height }
viewer-model-size-meters = 縦 { $depth } × 横 { $width } × 高さ { $height } m
# { $up }: the axis, y or z.
viewer-model-size-tip = このファイルには、長さの単位も上の向きも書かれていない。3D プリントのソフトの多くは、単位を mm と読む。上の向きは { $up } として表示している
viewer-model-size-meters-tip = glTF の決まりで、長さを m と読んでいる。ソフトによっては、mm の数のまま書き出している
viewer-model-triangles = 三角形 { $count } 個
viewer-model-pictures-missing = 読めない絵柄は、色だけで表示しています。
# The buttons that turn the model to be seen from the front, from above and from the right.
viewer-model-front = 正面
viewer-model-front-tip = 正面の向きと、全体が収まる大きさに戻す
viewer-model-top = 上
viewer-model-top-tip = 上から見る向きにして、全体が収まる大きさに戻す
viewer-model-side = 横
viewer-model-side-tip = 右から見る向きにして、全体が収まる大きさに戻す
# Of one of these buttons that cannot be pressed.
viewer-model-flat-tip = 厚みの無い形なので、この向きからは見えない

## A font: what it says of itself, and its characters shown at several sizes

# { $name }: in Japanese. { $english }: in English.
viewer-font-name = { $name }（{ $english }）
viewer-font-no-name = 名前の記載なし
viewer-font-weight = 太さ
# Of a font that can be given any weight between two. { $shown }: the one its characters are shown in.
viewer-font-weights = { $min }〜{ $max }（見本は { $shown }）
# { $style }: what the font calls it, such as Bold. { $weight }: a number, such as 700.
viewer-font-style = { $style }（{ $weight }）
viewer-font-maker = 作った人
viewer-font-makers = { $designer }・{ $manufacturer }
viewer-font-license = ライセンス
# Of who made it, or its license, which the font does not say.
viewer-font-not-said = 記載なし
# In the empty field of the text it is shown with.
viewer-font-field = 見本にする文を入力
# { $kinds }: some of the four below, with the separator between them.
viewer-font-absent = { $kinds }は、このフォントに入っていません。
viewer-font-separator = ・
# Of the alphabet, from A to Z.
viewer-font-letters = 英字
viewer-font-digits = 数字
viewer-font-hiragana = ひらがな
viewer-font-kanji = 漢字
viewer-font-missing = □ は、このフォントに無い文字です。
viewer-font-colored = 色や画像で描く字は、正しく表示できません。
viewer-font-broken = ファイルを開けませんでした。壊れているか、フォントのファイルではありません。
viewer-font-only-images = 字の形が画像で入っているフォントは、表示できません。
viewer-font-too-detailed = 字の形が細かすぎるので、表示できません。
# Of the text typed in the field.
viewer-font-text-too-long = 字の形が細かいので、この長さの文は表示できません。文を短くすると表示できます。

## Of an electronic book

viewer-book-broken = ファイルを開けませんでした。壊れているか、EPUB のファイルではありません。
viewer-book-drm = この電子書籍には DRM が付いているので、開けません。DRM は、コピーを防ぐ仕組みです。
viewer-book-no-chapter = この章のファイルを読み取れないので、本文を表示できません。
viewer-book-empty-chapter = この章には、表示できる本文がありません。
# The three below are under the text of the chapter.
viewer-book-broken-chapter = この章のファイルが壊れているので、読み取れたところまでを表示しています。
viewer-book-long-chapter = この章は長いので、途中までを表示しています。
viewer-book-many-pictures = この章は画像が多いか、描くのに時間がかかるので、一部の画像を表示していません。
# In place of a picture in the text.
viewer-book-no-picture = 表示できない画像
# { $name }: what the book says is in the picture.
viewer-book-no-picture-named = 表示できない画像：{ $name }
# A chapter without a name, in the table of contents.
viewer-book-chapter = 章 { $number }
# The button that shows the table of contents in place of the text, in a narrow window, and the one back to the text.
viewer-book-contents = 目次
viewer-book-text = 本文
viewer-book-previous = 前の章
viewer-book-next = 次の章
viewer-book-smaller = 文字を小さくする
viewer-book-larger = 文字を大きくする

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

## The buttons of an image of several frames, here, in the conversation and in the file panel
## (src/ui/animated_image.rs)

viewer-frames-play = 再生
viewer-frames-stop = 停止
viewer-frame-previous = 前のコマ
viewer-frame-next = 次のコマ

## A sound

viewer-play = 再生
viewer-pause = 一時停止
# { $why }: one of the texts below, or g2rusl-sound-no-answer (g2rusl.ftl).
viewer-sound-not-played = 再生できません。{ $why }
viewer-sound-broken = この音声は再生できません。ファイルが壊れているか、対応していない形式です。
viewer-sound-timed-out = 30 秒たっても音を読み終わらないので、止めました。
viewer-sound-reader-stopped = 音を読み取る処理が、途中で止まりました。
viewer-sound-no-device = 音を出す機器が見つかりません。
viewer-sound-device-busy = 音を出す機器を、ほかのアプリが使っています。
# { $error }: as the OS says it.
viewer-sound-device-failed = 音を出す機器を使えませんでした（{ $error }）。
# On Linux.
viewer-sound-no-library = 音を出すためのライブラリ（libasound.so.2）が、この端末にありません。

## Of an archive

# Under the box, after the archive's own size. { $size }: of its files once unpacked, such as 2.0 KB.
viewer-archive-facts = ファイル { $count } 件 · 展開すると { $size }
# Under the list, which leaves out the rows after these.
viewer-archive-cut = ファイルが多いので、{ $count } 行めまで表示しています。
viewer-archive-empty = ファイルが 1 つも入っていません。
# Of an archive or of a file in one, as those below.
viewer-archive-password = パスワードが付いているので、開けません。
viewer-archive-unsupported = 対応していない方式で圧縮されているので、開けません。
viewer-archive-too-much-memory = 開くのに使うメモリーが多すぎるので、開けません。
viewer-archive-split = 分割された圧縮ファイルの一部なので、開けません。
viewer-archive-broken = ファイルを開けませんでした。圧縮ファイルとして読めません。壊れている可能性があります。
viewer-archive-broken-file = 圧縮ファイルから取り出せませんでした。壊れている可能性があります。
viewer-archive-no-file = リンクなど、中身を持たないものなので、開けません。

## Of a mail

# Under the box, after the mail's own size.
viewer-mail-facts = 添付 { $count } 件
viewer-mail-no-subject = （件名なし）
# Before what they are of, in a narrow column.
viewer-mail-from = 差出人
viewer-mail-to = 宛先
viewer-mail-cc = Cc
viewer-mail-date = 日時
# The name given to an attachment that has none, also as it is saved. { $extension }: such as .png, or empty.
viewer-mail-unnamed = 添付 { $number }{ $extension }
# In place of the text, as the two after it.
viewer-mail-no-body = 本文に文字はありません。
viewer-mail-only-rtf = 本文は、対応していない形式（RTF）なので表示できません。
viewer-mail-sealed = 本文は、暗号化か電子署名の形式（S/MIME・PGP）なので表示できません。
# Under the text.
viewer-mail-cut = 本文が長いので、1MB までを表示しています。
viewer-mail-broken = ファイルを開けませんでした。メールとして読めません。壊れている可能性があります。
# Of an attachment, as those below.
viewer-mail-broken-file = メールから取り出せませんでした。壊れている可能性があります。
viewer-mail-no-contents = 中身がメールに入っていません。
viewer-mail-embedded = 本文に埋め込まれた図や表なので、取り出せません。

## Of a file held by another, as by an archive or a mail

viewer-image-broken = 画像を表示できませんでした。壊れている可能性があります。
viewer-image-too-large = 画像が大きすぎるので、表示しません。
# Why it was not saved.
viewer-inner-save-timed-out = 10 分たっても終わらないので、止めました。
viewer-inner-save-stopped = ファイルを取り出す処理が、途中で止まりました。

## A video

# In the conversation, over its first picture. { $name }: its file's.
viewer-video-press = { $name }（押すと再生）
viewer-full-screen = 全画面
viewer-full-screen-leave = 全画面をやめる
viewer-video-broken = この動画は再生できません。ファイルが壊れているか、対応していない形式です。
viewer-video-no-picture = このファイルには、映像がありません。
# { $what }: a codec's name, such as HEVC, here and below.
viewer-video-codec = この動画は再生できません。{ $what } の映像には対応していません。
viewer-video-codec-in-webm = この動画は再生できません。webm の中の { $what } の映像には対応していません。
# On Linux.
viewer-video-h264-not-here = この動画は再生できません。この OS では、H.264 の映像を再生できません。別のアプリでは、開けることがあります。
viewer-video-h264-no-media-foundation = この動画は再生できません。この Windows には、H.264 の映像を再生する機能（Media Foundation）がありません。
# { $what }: the number of macOS's error.
viewer-video-h264-refused = この動画は再生できません。macOS が、この H.264 の映像を再生できません（{ $what }）。
viewer-video-timed-out = 30 秒たっても動画を読み終わらないので、止めました。
viewer-video-reader-stopped = 動画を読み取る処理が、途中で止まりました。

## A video that plays without its sound

# { $why }: one of the texts of the device under 「A sound」.
viewer-video-silent = 音を出せません。{ $why }
viewer-video-sound-codec = 音は出ません。{ $what } の音には対応していません。
viewer-video-sound-unknown = 音は出ません。この形式の音には対応していません。
viewer-video-sound-aac = 音は出ません。この種類の AAC の音には対応していません。
viewer-video-sound-aac-channels = 音は出ません。3 チャンネル以上の AAC の音には対応していません。
viewer-video-sound-not-aac = 音は出ません。AAC でない音には対応していません。
viewer-video-sound-opus = 音は出ません。この Opus の音には対応していません。
viewer-video-sound-opus-channels = 音は出ません。3 チャンネル以上の Opus の音には対応していません。
viewer-video-sound-vorbis = 音は出ません。この Vorbis の音には対応していません。
viewer-video-sound-in-webm = 音は出ません。Opus でも Vorbis でもない音には対応していません。

## A part of a video's file that could not be read from the Gasho server (src/hub.rs)

viewer-part-whole = Gasho サーバーが、ファイルを途中から読ませませんでした
viewer-part-changed = ファイルが、読んでいる間に変わりました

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

## The pages of a Word file, and why they are not shown

viewer-word-broken = ファイルを開けませんでした。Word のファイルとして読めません。壊れているか、別の形式のファイルの可能性があります。
viewer-word-no-text = ファイルを開けませんでした。文字を読み取れません。壊れているか、画像だけのファイルの可能性があります。
viewer-word-95 = ファイルを開けませんでした。Word 95 で作られた日本語などのファイルは、文字を読み取れません。
# Under the pages of a .doc.
viewer-word-doc-note = 古い形式の Word ファイルなので、本文の文字と表だけを表示しています。元の見た目とは違います。

## The slides of a PowerPoint file, and why they are not shown

viewer-powerpoint-broken = ファイルを開けませんでした。PowerPoint のファイルとして読めません。壊れているか、別の形式のファイルの可能性があります。
viewer-powerpoint-empty = スライドが 1 枚もありません。
# Under the slides of a .ppt.
viewer-powerpoint-ppt-note = 古い形式の PowerPoint ファイルなので、スライドの文字だけを表示しています。元の見た目とは違います。

## On a chart of a slide: what PowerPoint itself puts there in this language, where the file does not say it

# In place of a chart.
viewer-chart-not-shown = このグラフは表示できません。
# In the place of a title that is not written yet, of a chart and of an axis.
viewer-chart-title = グラフ タイトル
viewer-chart-axis-title = 軸ラベル
# { $number }: which of the series of a chart it is, from 1, for one without a name.
viewer-chart-series = 系列{ $number }
# By an axis: what the numbers along it are counted in.
viewer-chart-hundreds = 百
viewer-chart-thousands = 千
viewer-chart-ten-thousands = 万
viewer-chart-hundred-thousands = 十万
viewer-chart-millions = 百万
viewer-chart-ten-millions = 千万
viewer-chart-hundred-millions = 億
viewer-chart-billions = 十億
viewer-chart-trillions = 兆

## Under the box, how large the pages are shown

viewer-zoom = 倍率
viewer-zoom-in = 拡大
viewer-zoom-out = 縮小
viewer-zoom-width = 幅に合わせる
viewer-zoom-width-tip = ページの幅を、枠の幅に合わせる
viewer-zoom-whole = 全体を表示
viewer-zoom-whole-tip = スライドの全体を、枠に入る大きさにする

## Under the box, to the slide beside the one shown

viewer-slide-previous = 前のスライド
viewer-slide-next = 次のスライド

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
