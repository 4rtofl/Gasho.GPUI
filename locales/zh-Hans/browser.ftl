# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = 打开 IntegratedBrowser
browser-close = 关闭 IntegratedBrowser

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

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = 要清除 Cookie 和已保存的数据吗？
browser-data-note = 在“{ $session }”的浏览器中打开的网站将退出登录。
browser-data-clear-now = 清除
browser-data-clearing = 正在清除…
browser-data-not-open = 浏览器未打开。
