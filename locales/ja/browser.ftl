# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser を開く
browser-close = IntegratedBrowser を閉じる
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = IntegratedBrowser を開く（{ $agent } が操作しています）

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

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

# The button that starts picking the elements to comment on.
browser-comment-add = コメントを追加
# Ends the picking, over the same button.
browser-comment-end = 終える（Esc）
browser-comment-hint = コメントを書く
# The switch that sends each comment to the agent as it is written.
browser-comment-post-now = 即時投稿
# The bubble's button: sends the comment at once.
browser-comment-post = 投稿
# The bubble's button: puts the comment in the stack.
browser-comment-put = 追加
browser-comment-delete = 消す
# The connection was lost before it was known whether the comment was sent.
browser-comment-maybe-sent = 送れたか分かりません
# The stack: the list, beside the page, of the comments not sent yet.
browser-comments-show = コメントスタックを表示
browser-comments-hide = コメントスタックを閉じる
browser-comments-post-all = コメントをすべて投稿する
browser-comments-post-all-now = すべて投稿する
browser-comments-count = { $count } 件
browser-comments-none = コメントはありません。
# What failed, before 「: 」 and why.
browser-comments-not-sent = コメントを送れませんでした
# { $why }: a sentence.
browser-comments-not-sent-why = コメントを送れませんでした。{ $why }
browser-session-takes-none = このセッションには、いまは送れません。
browser-comments-answer-first = 質問か許可の確認に答えてから、投稿してください。
browser-comments-too-long = 一度に送れるのは { $max } 文字までです。コメントを減らすか、短くしてください。
# { $error }: why, a sentence.
browser-comment-post-now-not-kept = 即時投稿の設定を保存できませんでした。{ $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = 画面を撮って会話に添付
browser-console-attach = 会話に添付
browser-console-errors = Console（エラー { $count } 件）
browser-console-empty = まだ何も出ていません。
# The first line of the file. { $page }: the page's address.
browser-console-of = { $page } の Console（{ $count } 件）

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } が操作しています
browser-agent-held = あなたが操作しています。{ $agent } は待っています
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = 操作を代わる
# The button beside browser-agent-held.
browser-agent-give = { $agent } に返す

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = 「{ $name }」を指す
browser-cursor-click-of = 「{ $name }」を押す
browser-cursor-click = 押す
browser-cursor-type-of = 「{ $name }」に入力する
browser-cursor-type = 入力する
browser-cursor-key-of = 「{ $name }」でキーを押す
browser-cursor-key = キーを押す
browser-cursor-scroll-of = 「{ $name }」をスクロールする
browser-cursor-scroll = スクロールする
browser-cursor-navigate-of = 「{ $name }」を開く
browser-cursor-navigate = ページを開く
browser-cursor-read-of = 「{ $name }」を読む
browser-cursor-read = ページを読む
browser-cursor-console-of = 「{ $name }」の Console を読む
browser-cursor-console = Console を読む
browser-cursor-screenshot-of = 「{ $name }」を撮る
browser-cursor-screenshot = 画面を撮る

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = ブラウザーの許可
browser-ask = { $site } を操作する
# What senju-answer-session says under the pointer.
browser-ask-session-tip = このセッションのあいだ、{ $site } をブラウザーで開いて操作する

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = cookie と保存したデータを消しますか？
# { $session }: the name of a session.
browser-data-note = 「{ $session }」のブラウザーで開いたサイトから、ログアウトします。
browser-data-clear-now = 消す
browser-data-clearing = 消しています…
browser-data-not-open = ブラウザーが開いていません。
