# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = 已完成
turns-state-ask = 提问
turns-state-wait = 待确认
turns-state-working = 工作中
turns-state-progress = 进行中
turns-state-post = 发布

## What the message box says while it is empty

turns-placeholder-reaction = 写下要做什么、何时做
turns-placeholder-next = 继续发送提示词
turns-placeholder-next-number = 发送后开始第 { $turn } 轮，并转到最新位置
turns-placeholder-interrupt = 在工作期间发送提示词
turns-placeholder-interrupt-number = 发送后加入第 { $turn } 轮的工作
turns-placeholder-after-work = 当前工作完成后发送的提示词
turns-placeholder-after-work-number = 发送后，将在当前工作完成后开始第 { $turn } 轮

## The button to the latest turn, over the message box

turns-latest = 回到最新（第 { $turn } 轮）
turns-latest-working = 第 { $turn } 轮工作中 · 查看
turns-latest-waiting = 第 { $turn } 轮等待你确认 · 查看
turns-latest-ask = 第 { $turn } 轮有问题要问你 · 查看
turns-latest-done = 第 { $turn } 轮已完成 · 查看

## The row of the turns, and what shows over one the pointer is on

turns-earlier = 之前 { $count } 轮
turns-preview = 第 { $turn } 轮 · { $from } → { $to }
turns-preview-state = 第 { $turn } 轮 · { $state } · { $from } → { $to }
turns-preview-prompt = 你：{ $prompt }

## The list of the turns

turns-list = 列表
turns-list-all = 共 { $count } 轮，从新到旧
turns-list-found = { $count } 轮
turns-list-none = 没有匹配的轮次
turns-list-gap = — { $from } 至 { $to } 没有活动

## A turn's page

turns-heading = 第 { $turn } 轮 · 你
turns-heading-at = 第 { $turn } 轮 · 你 · { $time }
turns-heading-post = 第 { $turn } 轮 · { $name } 已运行 · { $time }
turns-post-event = 事件：{ $event }
turns-post-ran = { $name } 已运行
turns-answers-ask = 回答第 { $turn } 轮中的问题
turns-answered-by = 你的回答：“{ $prompt }”（第 { $turn } 轮）
turns-took = { $time } · { $minutes } 分钟
turns-added = 追加
turns-added-at = 追加 · { $time } 收到
turns-stop-hook = 因 Stop hook 而继续
turns-steps-hidden = 未显示：{ $said } 条中途消息和 { $tools } 次工具调用
turns-steps-show = 显示
turns-steps-hide = 隐藏

## A turn just sent, or under way

turns-sent-sending = 正在发送…
turns-sent-starting = 正在开始工作…
turns-working-tool = 工作中 · 第 { $call } 次工具调用
turns-answer-comes = 工作完成后，回答会显示在这里。
turns-waiting = 正在等你确认
turns-waiting-tip = 请在输入框中答复

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = 已允许 { $what }
turns-answer-always = 已设为始终允许 { $what }
turns-answer-deny = 已拒绝 { $what }
turns-answer-question = 已回答问题：{ $what }
turns-answer-approve = 已批准计划
turns-answer-revise = 已要求修改计划：{ $what }

## Skills

turns-skill = 技能
turns-skill-started = 已启动 { $skill }
turns-skills-used = 使用的技能
turns-skill-by-person = 由你输入
turns-skill-by-claude = 由 Claude 使用
turns-skill-args = 参数
turns-skill-tools = 期间有 { $count } 次工具调用
turns-skill-using = 正在使用 { $skill }
turns-skill-using-since = 正在使用 { $skill } · 始于 { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = 正在生成
turns-reply-complete = 已完成
turns-reply-error = 错误
turns-reply-cancelled = 已中断
turns-working-since = 工作中 · 始于 { $time }
turns-reply-haiku = 标题由 Haiku 撰写
turns-reply-regenerate = 重新生成
turns-reply-not-regenerated = 无法重新生成回复：{ $error }
turns-reply-not-sent = 无法发送提示词。
turns-reply-maybe-sent = 提示词可能未发送。如果对话中没有显示，请重试。
turns-cvp = CVP（{ $tier }）
turns-cvp-account = 账号设置中已启用 CVP
turns-cvp-on = 已启用 CVP

## What the agent does while it works

turns-now = 当前情况
turns-awaiting-what = 正在等待
turns-awaiting-then = 完成之后
turns-told = 所写内容
turns-activity-empty = 还没有任何进展
turns-activity-waiting = 待命中
turns-activity-more = 另有 { $count } 项工作
turns-activity-less = 收起

## Its steps, and the tool calls in them

turns-steps = 步骤
turns-steps-done = 已完成 { $done } / { $count }
turns-waiting-steps = 步骤
turns-waiting-steps-at = 步骤 { $step } / { $steps }
turns-step-tools = { $count } 次工具调用
turns-step-errors = { $count } 个错误
turns-step-running = 正在运行
turns-step-success = 成功
turns-step-error = 错误
turns-step-stopped = 已停止
turns-step-no-result = 无结果
turns-step-said = 中途消息
turns-step-args = 参数
turns-step-no-args = （无）

## What runs in the background

turns-background = 正在后台运行
turns-background-still = 仍在运行
turns-task-monitor = 监视
turns-task-agent = 子智能体
turns-task-workflow = 工作流
turns-task-shell = Shell
turns-task-since = 已运行 { $time }
turns-task-stop = 停止
turns-task-stopping = 正在停止…
turns-task-stop-tip = 在 Claude Code 的任务列表中停止它，并告知 Claude
