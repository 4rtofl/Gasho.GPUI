# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = 新聊天
chat-today = 今天
chat-yesterday = 昨天
chat-earlier = 更早
chat-none = 还没有聊天。
chat-problem-of = { $name }：{ $problem }

## In place of a chat

chat-unavailable = Just Chat 的内置页面不可用。
chat-connecting = 正在等待连接到 Gasho 服务器…
chat-missing = 找不到此聊天。聊天已删除，或其工作服务器已离线。

## The first screen of a new chat

chat-start-with = 与 { $agent } 聊天
chat-starting = 正在启动…
chat-runs-on = 在 { $server } 上运行 ·{ " " }
chat-change-server = 在设置中更改

## The chat open

chat-saving-name = 正在保存…
chat-rename-tip = 重命名
chat-delete-ends = 会话也会一并结束。
chat-offline = { $server } 已离线。恢复连接后，你可以接着聊。
chat-not-started = 此聊天的会话尚未启动。
chat-start = 启动
chat-not-reopened = 无法重新打开此聊天的对话。
chat-open-again = 重试
chat-start-another = 开始新聊天
chat-waiting-session = 正在等待会话…
chat-reopening = 正在重新打开对话…
chat-keep-session = 将会话保存到列表

## Why no chat can be started

chat-server-outdated = { $server } 上的 gasho-daemon 无法启动聊天。请更新 gasho-daemon。
chat-server-part-stopped = Just Chat 未在 { $server } 上运行。
chat-open-plugins = 打开“插件”页面
chat-server-cannot = 无法在此工作服务器上启动聊天。
chat-no-server = 没有可启动聊天的工作服务器。请更新到支持聊天的 gasho-daemon。
chat-daemon-cannot = 此 gasho-daemon 无法启动聊天。
chat-part-stopped = Just Chat 的 daemon 部分未运行。
chat-agent-outdated = 此工作服务器上的 gasho-daemon 无法启动此智能体。
chat-agent-not-installed = 此工作服务器上未安装。
chat-agent-logged-out = 需要登录。
chat-agent-cannot = 无法在此工作服务器上启动。
chat-agent-no-chats = 此工作服务器上的 gasho-daemon 不支持与此智能体聊天。

## What went wrong

chat-unknown-reason = 原因未知。
chat-no-session-id = 未返回会话 ID。
chat-session-missing = 找不到已恢复的会话。
chat-session-ended = 聊天的会话已结束。
chat-session-not-ended = 无法结束会话：{ $error }
chat-session-not-kept = 无法将会话保存到聊天列表：{ $error }
chat-launched-not-kept = 会话已启动，但无法将其保存到聊天列表：{ $error }
chat-resumed-not-kept = 对话已恢复，但无法将其保存到聊天列表：{ $error }
chat-setting-not-kept = 保存失败：{ $why }
chat-value-not-saved = 无法保存该值。
chat-answer-unread = 无法读取 Just Chat 的响应。{ $error }

## What gasho-daemon's log of operations says was done

chat-log-create = 创建聊天
chat-log-attach = 保存聊天的会话
chat-log-rename = 重命名聊天
chat-log-delete = 删除聊天

## Just Chat's settings

chat-settings-server = 工作服务器
chat-settings-server-note = 新聊天在此工作服务器上启动。现有聊天继续在创建时的工作服务器上运行。
chat-settings-offline = { $server }（离线）
