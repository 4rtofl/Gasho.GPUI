# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = 新聊天
chat-today = 今天
chat-yesterday = 昨天
chat-earlier = 更早
chat-none = 還沒有聊天。
chat-problem-of = { $name }：{ $problem }

## In place of a chat

chat-unavailable = 無法使用 Just Chat 的內建畫面。
chat-connecting = 正在等待連線到 Gasho 伺服器…
chat-missing = 找不到這個聊天。它可能已被刪除，或所在的工作伺服器目前離線。

## The first screen of a new chat

chat-start-with = 和 { $agent } 聊天
chat-starting = 啟動中…
chat-runs-on = 在 { $server } 上執行 ·{ " " }
chat-change-server = 在設定中變更

## The chat open

chat-saving-name = 儲存中…
chat-rename-tip = 重新命名
chat-delete-ends = 工作階段也會一併結束。
chat-offline = { $server } 目前離線。恢復連線後，就能從上次的地方繼續對話。
chat-not-started = 這個聊天的工作階段還沒啟動。
chat-start = 啟動
chat-not-reopened = 無法重新開啟這個聊天的對話。
chat-open-again = 重試
chat-start-another = 開始新聊天
chat-waiting-session = 正在等待工作階段…
chat-reopening = 正在重新開啟對話…
chat-keep-session = 將工作階段儲存到清單

## Why no chat can be started

chat-server-outdated = { $server } 的 gasho-daemon 無法啟動聊天。請更新 gasho-daemon。
chat-server-part-stopped = Just Chat 沒有在 { $server } 上執行。
chat-open-plugins = 開啟「外掛程式」畫面
chat-server-cannot = 無法在這台工作伺服器上啟動聊天。
chat-no-server = 沒有可以啟動聊天的工作伺服器。請將 gasho-daemon 更新到支援聊天的版本。
chat-daemon-cannot = 這個 gasho-daemon 無法啟動聊天。
chat-part-stopped = Just Chat 的 daemon 部分沒有在執行。
chat-agent-outdated = 這台工作伺服器的 gasho-daemon 無法啟動這個代理程式。
chat-agent-not-installed = 尚未安裝在這台工作伺服器上。
chat-agent-logged-out = 需要登入。
chat-agent-cannot = 無法在這台工作伺服器上啟動。
chat-agent-no-chats = 這台工作伺服器的 gasho-daemon 不支援與這個代理程式聊天。

## What went wrong

chat-unknown-reason = 原因不明。
chat-no-session-id = 沒有收到工作階段的 ID。
chat-session-missing = 找不到恢復的工作階段。
chat-session-ended = 聊天的工作階段已結束。
chat-session-not-ended = 無法結束工作階段：{ $error }
chat-session-not-kept = 無法將工作階段儲存到聊天清單：{ $error }
chat-launched-not-kept = 工作階段已啟動，但無法儲存到聊天清單：{ $error }
chat-resumed-not-kept = 對話已恢復，但無法儲存到聊天清單：{ $error }
chat-setting-not-kept = 無法儲存：{ $why }
chat-value-not-saved = 無法儲存這個值。
chat-answer-unread = 無法讀取 Just Chat 的回應。{ $error }

## What gasho-daemon's log of operations says was done

chat-log-create = 建立聊天
chat-log-attach = 儲存聊天的工作階段
chat-log-rename = 重新命名聊天
chat-log-delete = 刪除聊天

## Just Chat's settings

chat-settings-server = 工作伺服器
chat-settings-server-note = 新聊天會在這台工作伺服器上啟動。現有的聊天會繼續在當初建立時的工作伺服器上執行。
chat-settings-offline = { $server }（離線）
