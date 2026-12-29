# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = ファイル
files-new = 新しいファイル
files-new-tip = このフォルダーに新しいファイルを作る
files-edit = 編集
files-edit-tip = このファイルを編集する
files-edit-read-only = このファイルには書き込めません（読み取り専用）
# Discards the unsaved edits, once asked.
files-stop-editing = やめる
files-save-tip = 保存する（Ctrl+S・⌘S）

## A new file

files-new-name = 新しいファイルの名前（このフォルダーに作ります）
files-create = 作る
files-creating = 作っています…
files-not-created = 作れませんでした。
# Under the name, while it cannot be a file’s.
files-name-missing = ファイルの名前を入れてください。
files-name-spaces = ファイルの名前の前後に空白は使えません。
files-name-not-allowed = この名前は使えません。
files-name-slash = 名前に / は使えません。ほかのフォルダーに作るときは、そのフォルダーを開いてから作ってください。
files-name-control = ファイルの名前に改行や制御文字は使えません。
files-name-long = ファイルの名前が長すぎます。

## The files of a folder

files-empty-folder = このフォルダーは空です。
files-truncated = 名前の順に、最初の { $count } 件を表示しています。
# { $time }: a time of day.
files-read-at = { $time } に読み込み
# At the right of a file’s name, why it cannot be opened.
files-outside = フォルダーの外
files-outside-tip = セッションのフォルダーの外を指すリンクは開けません。
files-broken-link = リンク切れ
files-cannot-open = 開けません
# At the right of a file’s name: it is being edited.
files-unsaved = 未保存

## A file

# { $time }: how long ago, such as 5 minutes ago.
files-changed = 更新 { $time }
files-lines = { $count } 行
files-crlf = 改行が CRLF のファイルです。保存するときも CRLF にします。
files-read-only = 読み取り専用
files-unsaved-changes = 未保存の変更があります
# { $time }: a time of day.
files-saved = 保存しました（{ $time }）
# Two buttons side by side: the file as it is to look, and as it is written.
files-view = 表示
files-source = テキスト
files-wrap = 折り返す
files-wrap-tip = 長い行を折り返す
files-too-large = 大きすぎるので表示しません（{ $size }）。表示できるのは、テキストは 1MB、画像は 5MB までです。
files-not-text = テキストのファイルではない（バイナリか、UTF-8 以外の文字コードの）ので、表示しません。
files-empty-file = 空のファイルです。

## The encoding a file is read in (src/ui/files_panel/encoding.rs)

# In the field where the encoding a file is read in is picked, beside names such as Shift_JIS: Gasho tells it itself.
files-encoding-auto = 自動
# Of a file whose text is not UTF-8.
files-view-only = 見るだけ
files-view-only-tip = 編集と保存ができるのは、UTF-8 で正しく読めるファイルだけです
# Over "CRLF", for a file that is only looked at.
files-crlf-view-only = 改行が CRLF のファイルです。
# In place of the text, while it is read in the one picked.
files-loading = 読み込み中…
# "The field above" is where the encoding is picked.
files-line-too-long = 1 行が長すぎるので、表示しません。文字コードが違うときは、上の欄で選び直せます。
files-not-text-in-encoding = テキストとして読めないので、表示しません。上の欄で文字コードを選び直すと、読めることがあります。

## Saving a file

files-not-saved = 保存できませんでした。
# The connection was lost while a file was being created or saved.
files-conflict = このファイルは、編集を始めたあとで変更されています（Claude が書き換えたのかもしれません）。上書きして保存すると、その変更は消えます。
# The same, as it is said after it was not saved for that.
files-conflict-refused = 保存しませんでした。このファイルは、編集を始めたあとで変更されています（Claude が書き換えたのかもしれません）。上書きして保存すると、その変更は消えます。
files-overwrite = 上書きして保存
files-discard-and-reload = 編集を捨てて読み込み直す
# Questions, which OK and Cancel answer.
files-discard-and-reload-question = 編集した内容を捨てて、いまのファイルを読み込み直しますか？
files-discard-question = 保存していない変更を捨てて、編集をやめますか？
# What Chromium asks before a page with something unsaved is left.
files-leave-title = このサイトを離れますか？
files-leave-detail = 行った変更が保存されない可能性があります。
files-leave = 離れる
# Whether it is shown as text, and whether its lines wrap.
files-view-not-kept = ファイルの表示のしかたを保存できませんでした。{ $error }

## A picture

files-image-loading = 画像を読み込み中…
# { $type }: such as image/heic.
files-image-format = この画像形式は表示できません（{ $type }）。
files-image-unreadable = 画像のデータを読み取れませんでした。
files-image-not-decoded = 画像をデコードできませんでした。{ $error }
files-image-not-read = 画像として読めなかったので、表示しません。
files-image-too-large = 大きすぎるので表示しません（{ $size }）。表示できる画像は 5MB までです。
files-image-previous = 前の画像（←）
files-image-next = 次の画像（→）
# On a percentage, such as 50%.
files-image-scale = 倍率
files-image-fit = 全体を表示
files-image-fit-tip = 画像の全体が収まる大きさに戻す

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = セッションに戻る
files-panel-width-not-kept = パネルの幅を保存できませんでした。{ $error }
# { $name }: a working server.
files-session-not-found = このセッションは見つかりません。終了したか、{ $name } の gasho-daemon が接続していません。
files-session-not-found-unnamed = このセッションは見つかりません。終了したか、この working server の gasho-daemon が接続していません。

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = ターミナル
files-terminal-end = シェルを終了
files-terminal-opening = 開いています…
files-terminal-reopen = 開き直す
files-terminal-reconnecting = Gasho サーバーにつなぎ直しています…
files-terminal-exited = シェルが終了しました。
# { $code }: a number, such as 130.
files-terminal-exited-code = シェルが終了しました（終了コード { $code }）。
files-terminal-exited-error = ターミナルが終了しました：{ $error }
files-terminal-not-opened = ターミナルを開けませんでした。
# Why it cannot be opened. { $plugin }: the name of a plugin.
files-terminal-hub-old = この gasho-hub はターミナルに対応していません。gasho-hub を更新してください。
files-terminal-not-permitted = { $plugin } には、ターミナルを開く権限がありません（gasho-plugin.json の permissions）。
files-terminal-server-unknown = この working server のことが分かりません。
files-terminal-daemon-old = この working server の gasho-daemon は古いため、ターミナルを開けません。gasho-daemon を更新してください。
files-terminal-no-session = このセッションは working server にありません。
