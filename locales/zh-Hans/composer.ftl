# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = 默认（{ $model }）
composer-model-default-note = Claude Code 的默认（推荐）模型
composer-model-opus-note = 适合复杂工作和日常任务
composer-model-fable-note = 适合最难的问题
composer-model-sonnet-note = 高效处理简单任务
composer-model-haiku-note = 以最快速度回答简短问题
composer-model-now = 当前模型
composer-model-api-note = API 连接的模型（无法切换）

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = 其他模型
composer-switches-on-send = 发送时切换
composer-switches-on-send-simplify = 发送时切换（简化回复：开）
composer-switches-on-send-to = 发送时切换到 { $names }
composer-effort-low = 速度优先
composer-effort-medium = 标准
composer-effort-high = 仔细思考
composer-effort-xhigh = 更仔细地思考
composer-effort-max = 最仔细地思考
composer-effort-and-ultracode = Effort 和 Ultracode
composer-tools-heading = 工具
composer-tools-both = Ultracode 和 Fast
composer-tools-simplify = 简化回复
composer-tools-simplify-on = 简化回复（开）
composer-tools-goal = 目标
composer-tools-goal-about = 将下一条消息设为目标

## The message box

composer-placeholder = 输入给智能体的提示词…
composer-chat-placeholder = 输入消息…
composer-read-only = 无法在 Gasho 中向此会话输入内容
composer-shell = Shell
composer-shell-tip = 以“!”开头的输入会在 Claude Code 的 Shell 模式下作为 Shell 命令运行
composer-send = 发送
composer-send-run = 运行
composer-send-schedule = 定时发送
composer-send-stop = 停止（Esc）
composer-session-starting = 正在等待会话启动…
composer-session-ended = 此会话已结束

## The line under the message box

composer-hint-send = { $keys } 发送
composer-hint-run = { $keys } 运行 Shell 命令
composer-hint-break = { $keys } 换行
composer-hint-not-started-here = 此会话不是从 Gasho 启动的，因此无法向其发送消息
composer-too-long = 输入内容过长。请控制在 20,000 个字符以内。
composer-waiting-to-send = { $count } 条消息待发送。工作完成后将依次发送。
composer-waiting-elsewhere = 无法从 Gasho 答复此请求。请在终端或官方应用中答复。
composer-unsent = 连接已断开，无法确定最后一条提示词是否已送达。
composer-unsent-put-back = 放回输入框
composer-unsent-put-back-of = 放回输入框（剩余 { $count } 条）
composer-session-no-model = 此会话无法切换模型。
composer-session-no-effort = 此会话无法切换 Effort。
composer-session-no-ultracode = 此会话无法使用 Ultracode。
composer-session-no-fast = 此会话无法使用 Fast。
composer-model-no-model = 当前模型不支持切换模型。
composer-model-no-effort = 当前模型不支持切换 Effort。
composer-model-no-ultracode = 当前模型不支持 Ultracode。
composer-model-no-fast = 当前模型不支持 Fast。

## Attachments (src/attachment.rs)

composer-attach = 添加附件
composer-plus-tip = 添加附件等
composer-drop = 拖放到此处以添加附件
composer-attach-not-to-shell = Shell 命令无法添加附件
composer-attach-shell = Shell 命令无法添加附件。
composer-attach-shell-remove = Shell 命令无法添加附件。请移除附件。
composer-attach-too-many = 最多可添加 { $count } 个文件
composer-attach-too-large = { $name } 超过 { $size } MB
composer-attach-too-large-together = 附件总大小不能超过 { $size } MB
composer-attach-too-large-to-send = 附件总大小不能超过 { $size } MB。
composer-attach-unreadable = 无法读取 { $name }：{ $error }
composer-attach-folder = { $name } 是文件夹，无法添加
composer-attach-not-a-file = { $name } 不是普通文件，无法添加
composer-attach-problems = { $first }（另有 { $count } 项）

## What was sent and waits, at the top of the message box

composer-waiting-heading = 已发送 { $count } 条提示词
composer-waiting-cancel = 取消
composer-waiting-sending = 正在发送…
composer-waiting-until-done = 工作完成后发送
composer-waiting-until-done-turn = 工作完成后发送 · 将成为第 { $turn } 轮
composer-waiting-for-step = 当前步骤完成后送达 · 无法取消
composer-waiting-until-step = 当前步骤完成后送达
composer-waiting-for-answer = 答复请求后送达
composer-waiting-to-join = 将并入上一条提示词的工作

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = 定时发送消息
composer-schedule-at = { $date } { $hour }:{ $minute }
composer-schedule-sending = 将于 { $time } 发送（{ $left }）
composer-schedule-soon = 马上
composer-schedule-in-minutes = { $count } 分钟后
composer-schedule-in-hours = { $count } 小时后
composer-schedule-in-hours-minutes = { $hours } 小时 { $minutes } 分钟后
composer-schedule-in-days = { $count } 天后
composer-schedule-in-days-hours = { $days } 天 { $hours } 小时后
composer-schedule-sends-note = { $sending }。即使关闭此页面，也会照常发送。
composer-schedule-failed = 定于 { $time } 的消息发送失败
composer-schedule-change = 更改
composer-schedule-cancel = 取消
composer-schedule-dismiss = 清除
composer-schedule-no-files = 带附件的消息无法定时发送。请移除附件，或取消定时。
composer-schedule-no-goal = 目标无法定时发送。请关闭“目标”，或取消定时。
composer-schedule-past = 发送时间已过。请重新选择时间。
composer-schedule-not-kept = 无法设置定时发送。
composer-schedule-not-canceled = 取消失败。
composer-schedule-heading = 定时发送消息
composer-schedule-edit-heading = 更改发送时间
composer-schedule-time = 时间
composer-schedule-pick-later = 不能选择过去的时间。
composer-schedule-confirm = 确定
composer-schedule-not-changed = 无法更改时间。

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = 第 { $turn } 轮 · { $heading }
composer-next-if-stopped = 如果不回答而直接停止，接下来会处理你已发送的第一条提示词
composer-next-if-denied = 如果拒绝，接下来会处理你已发送的第一条提示词

## A permission request

composer-permission-heading = 权限请求
composer-permission-input = 输入
composer-permission-allow = 允许
composer-permission-always = 始终允许（{ $what }）
composer-permission-always-tip = 今后不再询问，直接允许：{ $what }
composer-permission-deny = 拒绝
composer-permission-deny-claude = Claude 会停止工作，等待你的下一条提示词
composer-permission-deny-agent = 告诉 { $agent } 你已拒绝，{ $agent } 会据此作出回应
composer-permission-old-daemon = 此工作服务器上的 gasho-daemon 版本过旧，无法从 Gasho 答复。请在终端或官方应用中答复。

## A question

composer-question-from = 来自 { $agent } 的问题
composer-question-many = 可多选
composer-question-as-message = 无法从 Gasho 直接回答此问题。你回答后，终端中的问题会关闭，你的回答将作为下一条消息发送给 Claude。
composer-question-answered = 已回答 { $answered } / { $total }
composer-question-sent = 已发送
composer-question-answer = 回答
composer-question-answer-all = 请回答所有问题
composer-question-stop = 不回答，直接停止
composer-question-stop-claude = 不回答问题，直接停止 Claude。Claude 会等待你的下一条提示词。
composer-question-stop-agent = 不回答，直接交回给 { $agent }
composer-question-bubble = ✋提问

## A question to answer in the terminal

composer-terminal-badge = 在终端中回答
composer-terminal-expired = 问题已超时，无法再从 Gasho 回答。请在终端中回答。
composer-terminal-undelivered = 此问题未送达 Gasho，因此无法在这里回答。请在终端中回答。
composer-terminal-unanswerable = 此问题已无法从 Gasho 回答。请在终端中回答。
composer-terminal-attach = 在工作服务器上运行此命令，即可打开此会话的终端（按 Ctrl+] 退出）。
composer-terminal-list = 在工作服务器上运行此命令，即可列出各会话的终端。
composer-terminal-pick = 在列表中找到此会话的文件夹（{ $folder }）对应的名称，然后用 { $command } 打开（按 Ctrl+] 退出）。
composer-terminal-pick-command = gasho-daemon attach <名称>
composer-open-official-app = 在官方应用中打开

## A plan to approve

composer-plan-heading = 批准计划
composer-plan-question = { $agent } 已制定计划。要按此计划进行吗？
composer-plan-auto = 是，使用 auto 模式
composer-plan-edits = 是，逐次批准编辑
composer-plan-edits-tip = 每次编辑文件时都会请求权限
composer-plan-revise = 说明需要修改的地方
composer-plan-send = 发送
composer-plan-stop = 停止
composer-plan-stop-tip = 不批准计划，直接停止 Claude。Claude 会等待你的下一条提示词。

## The work running in the background

composer-background-heading = 正在后台运行
composer-background-show = 显示后台运行列表
composer-background-hide = 隐藏后台运行列表
composer-background-stop = 停止
composer-background-stop-tip = 在 Claude Code 的任务列表中停止它。Claude 会得知它已被停止。
composer-background-stop-all = 全部停止
composer-background-stop-all-tip = 停止所有正在后台运行的任务
composer-background-stopping = 正在停止…

## A paused session coming back

composer-resuming = 正在恢复 { $agent }。
composer-not-resumed = 恢复失败：{ $error }
composer-resume-again = 重试
