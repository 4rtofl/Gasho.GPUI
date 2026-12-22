# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = 首页
home-server-count = { $count } 台工作服务器
home-session-count = { $count } 个会话
home-new-session = 新建会话
home-reset-order = 重置布局
home-reset-order-tip = 将卡片恢复为最初的排列
home-order-not-saved = 无法保存卡片的顺序。{ $error }
home-tile-move = 拖动以移动（也可使用方向键）

## The numbers at the top

home-busy = 工作中
home-waiting = 等待确认
home-idle = 空闲
home-sent = 已发送的提示词
home-tokens = Token
home-names-more = { $names } 及另外 { $count } 个
home-names-none = 无
home-last-day = 过去 24 小时
home-last-day-both = 过去 24 小时（Claude Code 和 Codex）
home-last-day-subagents = 过去 24 小时（含子智能体）
home-day-before = 与之前的 24 小时相比
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = 会话
home-sessions-none = 还没有从 Gasho 启动的会话。
home-sessions-loading = 正在等待列表…
home-start-session = 启动会话
home-show-less = 收起
home-show-all = 显示全部（{ $count }）
home-queued = { $count } 条待发送
home-session-tokens = { $total } token
home-session-tokens-with = 此会话至今使用的 token（含子智能体）
home-session-tokens-without = 此会话至今使用的 token（不含子智能体）
home-cost = ${ $cost }
home-needs-permission = 权限请求
home-needs-answer = 等待回答
home-waits-for-answer = 正在等你回答问题
home-waits-for-plan = 正在等你批准计划
home-waits = 正在等你确认

## The notifications

home-notifications = 通知
home-notifications-count = （{ $count }）
home-notifications-spread = 显示全部
home-notifications-stack = 堆叠
home-notifications-read = 全部标为已读
home-notifications-none = 没有新通知

## The tokens

home-breakdown = Token 明细（过去 24 小时）
home-breakdown-none = 过去 24 小时内没有使用 token。
home-tokens-input = 输入
home-tokens-output = 输出
home-tokens-cache-write = 缓存写入
home-tokens-cache-read = 缓存读取
home-tokens-cache-read-note = 缓存读取是指每次重新读取此前对话所用的量。
home-heatmap = Token 热力图
home-heatmap-loading = 正在加载…
home-heatmap-none = 还没有使用 token。从 Gasho 启动的会话开始使用后，这里会显示每天的用量。
home-heatmap-outdated = 没有 gasho-daemon 提供每日 token 数。更新 gasho-daemon 后，即可在这里查看。
home-heatmap-note = 按日本时间划分日期。包含子智能体。
home-heatmap-note-both = 按日本时间划分日期。Claude Code 包含子智能体，Codex 不包含。

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = token
home-heatmap-less = 少
home-heatmap-more = 多
home-heatmap-best = 最高：{ $date } ·{ " " }
home-heatmap-year = 过去一年共 { $total } { $unit }
home-heatmap-months = 过去 { $count } 个月共 { $total } { $unit }
home-heatmap-weeks = 过去 { $count } 周共 { $total } { $unit }

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = 已发送 { $count } 个文件
home-did-send-prompt = 已发送提示词
home-did-what = { $did }：{ $what }
home-did-allow = 已允许
home-did-allow-always = 已设为始终允许
home-did-deny = 已拒绝
home-did-answer = 已回答问题
home-did-approve = 已批准计划
home-did-revise = 已要求修改计划
home-did-answer-permission = 已答复权限请求
home-did-stop-at-question = 未回答问题，直接停止
home-did-stop-at-plan = 未批准计划，直接停止
home-did-screen = 屏幕操作
home-did-screen-times = { $count } 次屏幕操作
home-did-screen-times-on = { $count } 次屏幕操作 · { $device }
home-did-screen-times-on-others = { $count } 次屏幕操作 · { $device } 等
home-did-enable-plugin = 已启用插件
home-did-disable-plugin = 已禁用插件
home-did-move-plugin = 已更改运行插件的工作服务器
home-did-set-plugin = 已更改插件设置
home-did-add-plugin = 已添加插件
home-did-update-plugin = 已更新插件
home-did-remove-plugin = 已卸载插件
home-did-update-daemon = 已更新 gasho-daemon
home-did-open-terminal = 已打开终端
home-did-close-terminal = 已关闭终端
home-did-end-terminal = 已结束终端
home-did-create-folder = 已创建文件夹
home-did-start = 已启动
home-did-trust-and-start = 已信任并启动
home-did-clone = 已克隆
home-did-add-repo = 已添加仓库
home-did-remove-repo = 已移除仓库
home-did-create-file = 已创建文件
home-did-save-file = 已保存文件
home-did-interrupt = 已中断智能体的工作
home-did-stop-task = 已停止后台任务
home-did-stop-tasks = 已停止所有后台任务
home-did-rename = 已重命名
home-did-rename-unnamed = 已重命名会话
home-did-fork = 已分叉
home-did-fork-unnamed = 已分叉会话
home-did-delete = 已删除
home-did-delete-unnamed = 已删除会话
home-did-pin = 已固定标签页
home-did-unpin = 已取消固定标签页
home-did-end-outside = 已结束 Gasho 之外的对话
home-did-delete-worktree = 已删除 worktree
home-did-delete-worktree-force = 已删除 worktree（放弃更改）
home-operations = 最近操作
home-operations-none = 还没有操作。
home-operation-of-plugin = 插件
home-operation-of-ended = 已结束的会话

## The working servers

home-machines = 工作服务器
home-machines-none = 没有已注册的工作服务器。
home-machine-sessions = { $count } 个会话
home-machine-can-update = { $facts }（可更新）
home-machine-offline = 离线 · 上次连接：{ $when }

## The memory

home-memory = 内存
home-memory-caution = 注意
home-memory-warning = 警告
home-memory-unsupported = 不支持
