# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The images gpui does not read by itself, an AVIF, an ICO, a TIFF and a HEIC (src/ui/more_images/), in the conversation,
### the file panel and the message box.

## Why one is not shown. Those with no full stop also follow a file's name.

images-broken = 画像を読めませんでした（壊れているか、対応していない画像です）
images-too-large = 大きすぎるので表示しません（表示できるのは 10MB まで）
# In the web's app.
images-avif-not-on-web = このアプリでは表示できません（AVIF はデスクトップ版だけ）
images-heic-not-on-web = このアプリでは表示できません（HEIC は macOS のデスクトップ版だけ）
# On Linux and Windows.
images-heic-not-on-os = この OS では表示できません（HEIC は macOS だけ）
images-avif-not-on-macos = この macOS では表示できません（AVIF は macOS 13 から）
# { $why }: one of those above, on its own.
images-why = { $why }。
# { $name }: a file's name or path. { $why }: one of those above, on its own.
images-named-why = { $name }：{ $why }
images-not-read = 画像を読めませんでした。
images-old-daemon = この working server の gasho-daemon は古いため、この画像を表示できません。gasho-daemon を更新してください。

## Beside the size of one that is shown

# The first page of a file that has { $pages }.
images-page = 1 / { $pages } ページ
# { $width }, { $height }: its own size.
images-shrunk = 縮めて表示（元は { $width } × { $height } px）
images-page-shrunk = 1 / { $pages } ページ・縮めて表示（元は { $width } × { $height } px）

## The tooltips of one in the conversation. { $note }: one of the three above.

images-sent-tip = { $file }（{ $note }。押すと大きく表示）
images-attached-tip = { $file }（{ $note }。押すと表示）
