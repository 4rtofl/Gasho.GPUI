# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser を開く
browser-close = IntegratedBrowser を閉じる

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = 新しいタブ
browser-close-tab = タブを閉じる
# Makes the panel as wide as the conversation and itself together, over the conversation.
browser-widen = 会話の場所まで広げる
browser-put-beside = 会話の横に戻す
# To the page after this one, beside common-back.
browser-go-forward = 進む
# Stops reading the page.
browser-stop-loading = 止める
# The button of the menu with the page's width and what is done with the page.
browser-more-actions = その他
browser-address-hint = URL か、ポートの番号

## The menu 「その他」

browser-page-width = ページの幅
# As wide as the panel is.
browser-width-of-panel = パネルの幅
browser-width-of-tablet = タブレット
browser-width-of-phone = スマートフォン
browser-open-in-default = 既定のブラウザーで開く
browser-clear-site-data = cookie と保存したデータを消す

## The pages offered

browser-ports = 待ち受けているポート
# { $server }: a working server.
browser-ports-of = { $server } で待ち受けているポート
browser-recent-pages = 最近開いたページ

## Why there is no page

browser-starting = ブラウザーを開いています…
browser-not-opened = ブラウザーを開けませんでした
browser-no-chromium = Chromium がありません
# { $server }: a working server.
browser-needs-chromium = ブラウザーを使うには、{ $server } に Chromium を取ってくる必要があります。
browser-fetch-chromium = Chromium を取ってくる
browser-fetching-chromium = Chromium を取ってきています
# { $place }: a host, with its port where the address has one.
browser-unreachable = { $place } につながりません
# { $server }: a working server.
browser-port-unused = { $server } でこのポートを待ち受けているプログラムがありません。
# { $place }: a host with its port.
browser-open-place = { $place } を開く
browser-reconnecting = Gasho サーバーにつなぎ直しています…
browser-server-unknown = この working server のことが分かりません。
browser-old-daemon = この working server の gasho-daemon は古いため、ブラウザーを開けません。gasho-daemon を更新してください。
browser-session-gone = このセッションは working server にありません。

## Errors

browser-only-web = 開けるのは、http か https のアドレスだけです。
browser-address-unreadable = アドレスを読み取れません。
browser-address-too-long = アドレスが長すぎます。
# { $error }: why, a sentence.
browser-not-copied = コピーできませんでした。{ $error }
browser-copied-in-part = 選んだ文字が長いため、はじめの 100,000 文字だけをコピーしました。
browser-paste-too-long = 貼り付ける文字が長すぎます（64 KB まで）。

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = はじめの { $count } 件だけを出しています

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = cookie と保存したデータを消しますか？
# { $session }: the name of a session.
browser-data-note = 「{ $session }」のブラウザーで開いたサイトから、ログアウトします。
browser-data-clear-now = 消す
browser-data-clearing = 消しています…
browser-data-not-open = ブラウザーが開いていません。
