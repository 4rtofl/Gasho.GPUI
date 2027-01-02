# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = 開啟 IntegratedBrowser
browser-close = 關閉 IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = 開啟 IntegratedBrowser（{ $agent } 正在控制）

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = 新分頁
browser-close-tab = 關閉分頁
browser-widen = 展開到對話區域
browser-put-beside = 放回對話旁邊
browser-go-forward = 下一頁
browser-stop-loading = 停止
browser-more-actions = 更多
browser-address-hint = 網址或連接埠號碼

## The menu

browser-page-width = 頁面寬度
browser-width-of-panel = 面板寬度
browser-width-of-tablet = 平板電腦
browser-width-of-phone = 手機
browser-open-in-default = 在預設瀏覽器中開啟
browser-clear-site-data = 清除 Cookie 和已儲存的資料

## The pages offered

browser-ports = 使用中的連接埠
browser-ports-of = { $server } 上使用中的連接埠
browser-recent-pages = 最近開啟的頁面

## Why there is no page

browser-starting = 正在開啟瀏覽器…
browser-not-opened = 無法開啟瀏覽器
browser-no-chromium = 尚未安裝 Chromium
browser-needs-chromium = 若要使用瀏覽器，必須將 Chromium 下載到 { $server }。
browser-fetch-chromium = 下載 Chromium
browser-fetching-chromium = 正在下載 Chromium
browser-unreachable = 無法連線到 { $place }
browser-port-unused = { $server } 上沒有程式在監聽這個連接埠。
browser-open-place = 開啟 { $place }
browser-reconnecting = 正在重新連線到 Gasho 伺服器…
browser-server-unknown = 沒有這台工作伺服器的資訊。
browser-old-daemon = 這台工作伺服器的 gasho-daemon 版本太舊，無法開啟瀏覽器。請更新 gasho-daemon。
browser-session-gone = 這個工作階段不在工作伺服器上。

## Errors

browser-only-web = 只能開啟 http 和 https 網址。
browser-address-unreadable = 無法辨識這個網址。
browser-address-too-long = 這個網址太長。
browser-not-copied = 無法複製。{ $error }
browser-copied-in-part = 選取的文字較長，因此只複製了前 100,000 個字元。
browser-paste-too-long = 要貼上的文字太長（上限為 64 KB）。

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = 只顯示前 { $count } 個選項

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = 新增留言
browser-comment-end = 結束（Esc）
browser-comment-hint = 撰寫留言
browser-comment-post-now = 立即發佈
browser-comment-post = 發佈
browser-comment-put = 新增
browser-comment-delete = 刪除
browser-comment-maybe-sent = 可能未傳送
browser-comments-show = 顯示留言清單
browser-comments-hide = 關閉留言清單
browser-comments-post-all = 發佈所有留言
browser-comments-post-all-now = 全部發佈
browser-comments-count = { $count } 則留言
browser-comments-none = 沒有留言。
browser-comments-not-sent = 無法傳送留言
browser-comments-not-sent-why = 無法傳送留言。{ $why }
browser-session-takes-none = 目前無法傳送內容到這個工作階段。
browser-comments-answer-first = 請先回答問題或權限要求，再發佈。
browser-comments-too-long = 一次最多可傳送 { $max } 個字元。請減少或縮短留言。
browser-comment-post-now-not-kept = 無法儲存「立即發佈」設定。{ $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = 擷取畫面並附加到對話
browser-console-attach = 附加到對話
browser-console-errors = 主控台（{ $count } 個錯誤）
browser-console-empty = 目前沒有內容。

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } 正在控制
browser-agent-held = 你正在控制。{ $agent } 正在等待
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = 接手控制
# The button beside browser-agent-held.
browser-agent-give = 交還給 { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = 指向「{ $name }」
browser-cursor-click-of = 點按「{ $name }」
browser-cursor-click = 點按
browser-cursor-type-of = 在「{ $name }」中輸入
browser-cursor-type = 輸入
browser-cursor-key-of = 在「{ $name }」中按下按鍵
browser-cursor-key = 按下按鍵
browser-cursor-scroll-of = 捲動「{ $name }」
browser-cursor-scroll = 捲動
browser-cursor-navigate-of = 開啟「{ $name }」
browser-cursor-navigate = 開啟頁面
browser-cursor-read-of = 讀取「{ $name }」
browser-cursor-read = 讀取頁面
browser-cursor-console-of = 讀取「{ $name }」的主控台
browser-cursor-console = 讀取主控台
browser-cursor-screenshot-of = 擷取「{ $name }」
browser-cursor-screenshot = 擷取螢幕畫面

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = 瀏覽器使用權限
browser-ask = 控制 { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = 在這個工作階段期間，在瀏覽器中開啟並控制 { $site }

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = 要清除 Cookie 和已儲存的資料嗎？
browser-data-note = 在「{ $session }」的瀏覽器中開啟的網站將會登出。
browser-data-clear-now = 清除
browser-data-clearing = 清除中…
browser-data-not-open = 瀏覽器未開啟。
