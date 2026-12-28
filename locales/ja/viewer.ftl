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

## A sound

viewer-play = 再生
viewer-pause = 一時停止
# { $why }: one of the texts below.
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
# { $status }: the HTTP status. { $why }: as the Gasho server says it.
viewer-part-refused = ファイルを読めませんでした（{ $status }）
viewer-part-refused-why = ファイルを読めませんでした（{ $status }）: { $why }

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
