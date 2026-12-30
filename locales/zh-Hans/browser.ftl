# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = 打开 IntegratedBrowser
browser-close = 关闭 IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = 打开 IntegratedBrowser（{ $agent } 正在控制）

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = 新建标签页
browser-close-tab = 关闭标签页
browser-widen = 展开到对话区域
browser-put-beside = 放回对话旁边
browser-go-forward = 前进
browser-stop-loading = 停止
browser-more-actions = 更多
browser-address-hint = 网址或端口号

## The menu

browser-page-width = 页面宽度
browser-width-of-panel = 面板宽度
browser-width-of-tablet = 平板电脑
browser-width-of-phone = 手机
browser-open-in-default = 在默认浏览器中打开
browser-clear-site-data = 清除 Cookie 和已保存的数据

## The pages offered

browser-ports = 正在使用的端口
browser-ports-of = { $server } 上正在使用的端口
browser-recent-pages = 最近打开的页面

## Why there is no page

browser-starting = 正在打开浏览器…
browser-not-opened = 无法打开浏览器
browser-no-chromium = 未安装 Chromium
browser-needs-chromium = 要使用浏览器，需要将 Chromium 下载到 { $server }。
browser-fetch-chromium = 下载 Chromium
browser-fetching-chromium = 正在下载 Chromium
browser-unreachable = 无法连接到 { $place }
browser-port-unused = { $server } 上没有程序在监听此端口。
browser-open-place = 打开 { $place }
browser-reconnecting = 正在重新连接 Gasho 服务器…
browser-server-unknown = 没有此工作服务器的信息。
browser-old-daemon = 此工作服务器上的 gasho-daemon 版本过旧，无法打开浏览器。请更新 gasho-daemon。
browser-session-gone = 此会话不在工作服务器上。

## Errors

browser-only-web = 只能打开 http 和 https 地址。
browser-address-unreadable = 无法识别此地址。
browser-address-too-long = 此地址过长。
browser-not-copied = 复制失败。{ $error }
browser-copied-in-part = 所选文字较长，仅复制了前 100,000 个字符。
browser-paste-too-long = 要粘贴的文字过长（最多 64 KB）。

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = 仅显示前 { $count } 个选项

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = 添加评论
browser-comment-end = 结束（Esc）
browser-comment-hint = 写评论
browser-comment-post-now = 立即发布
browser-comment-post = 发布
browser-comment-put = 添加
browser-comment-delete = 删除
browser-comment-maybe-sent = 可能未发送
browser-comments-show = 显示评论列表
browser-comments-hide = 关闭评论列表
browser-comments-post-all = 发布所有评论
browser-comments-post-all-now = 全部发布
browser-comments-count = { $count } 条评论
browser-comments-none = 没有评论。
browser-comments-not-sent = 无法发送评论
browser-comments-not-sent-why = 无法发送评论。{ $why }
browser-session-takes-none = 目前无法向此会话发送内容。
browser-comments-answer-first = 请先答复提问或权限请求，然后再发布。
browser-comments-too-long = 一次最多发送 { $max } 个字符。请减少或缩短评论。
browser-comment-post-now-not-kept = 无法保存“立即发布”设置。{ $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = 截图并添加到对话
browser-console-attach = 添加到对话
browser-console-errors = 控制台（{ $count } 个错误）
browser-console-empty = 暂无内容。

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } 正在控制
browser-agent-held = 你正在控制。{ $agent } 正在等待
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = 接管控制
# The button beside browser-agent-held.
browser-agent-give = 交还给 { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = 指向“{ $name }”
browser-cursor-click-of = 点击“{ $name }”
browser-cursor-click = 点击
browser-cursor-type-of = 在“{ $name }”中输入
browser-cursor-type = 输入
browser-cursor-key-of = 在“{ $name }”中按键
browser-cursor-key = 按键
browser-cursor-scroll-of = 滚动“{ $name }”
browser-cursor-scroll = 滚动
browser-cursor-navigate-of = 打开“{ $name }”
browser-cursor-navigate = 打开页面
browser-cursor-read-of = 读取“{ $name }”
browser-cursor-read = 读取页面
browser-cursor-console-of = 读取“{ $name }”的控制台
browser-cursor-console = 读取控制台
browser-cursor-screenshot-of = 截取“{ $name }”
browser-cursor-screenshot = 截取屏幕

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = 浏览器权限
browser-ask = 控制 { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = 在此会话结束前，允许在浏览器中打开并控制 { $site }

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = 要清除 Cookie 和已保存的数据吗？
browser-data-note = 在“{ $session }”的浏览器中打开的网站将退出登录。
browser-data-clear-now = 清除
browser-data-clearing = 正在清除…
browser-data-not-open = 浏览器未打开。
