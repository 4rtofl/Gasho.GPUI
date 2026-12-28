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
