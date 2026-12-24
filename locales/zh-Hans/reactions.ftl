# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = 自动化
reactions-automations-list = 全部自动化
reactions-automations-none = 没有自动化。要创建自动化，请在会话中提出要求，例如“PR 收到审查后，运行 /auto-review-triage”。
reactions-with-chrome = 使用 Chrome
reactions-with-chrome-tip = 它启动的会话可以使用 Claude in Chrome
reactions-draft = 草稿（尚未决定做什么、何时做）
reactions-conditions = 条件：{ $conditions }
reactions-folder-undecided = 尚未决定
reactions-prompt = 提示词
reactions-working-server = 工作服务器
reactions-last-run = 上次运行
reactions-never-ran = 从未运行

## The list of the Reactions

reactions-new = 新建 Reaction
reactions-group-draft = 草稿
reactions-group-enabled = 已启用
reactions-group-paused = 已暂停
reactions-enabled = 已启用
reactions-paused = 已暂停
reactions-none-yet = 还没有 Reaction
reactions-none-yet-how = 选择表情符号和名称即可创建，然后在它的对话中决定做什么、何时做。
reactions-older-daemon = { $names } 上的 gasho-daemon 版本过旧，因此那里的自动化不会显示在这里。更新 gasho-daemon 后，会显示为 Reaction。

## A Reaction and its conversation

reactions-not-found = 找不到此 Reaction。它已被删除，或其工作服务器已离线。
reactions-chat-preparing = 正在准备对话…
reactions-chat-failed = 无法准备对话。
reactions-offline = { $server } 已离线。恢复连接后，你可以继续对话。
reactions-intro-draft = 在此对话中决定做什么、何时做。例如，可以写“4rtofl/Gasho.Epic 的 PR 收到要求更改的审查时，在它的 worktree 中运行 /auto-review-triage”。
reactions-intro = 在此对话中，你可以更改它的事件、条件和提示词，也可以将它暂停。每次运行的结果都会发布在这里。
reactions-pause = 暂停
reactions-resume = 恢复
reactions-resume-undecided = 决定做什么、何时做之后，才能启用
reactions-run-now = 立即运行
reactions-run-undecided = 决定做什么、何时做之后，才能运行
reactions-run-needs-pr = 此 Reaction 在 PR 分支的 worktree 中运行，没有对应的 PR，因此无法立即运行
reactions-run-needs-session = 此 Reaction 在已停止的会话的文件夹中运行，没有对应的会话，因此无法立即运行
reactions-edit = 更改名称和表情符号
reactions-delete-note = 其对话也会一并删除。

## Its dialog

reactions-new-note = 选择在侧边栏和列表中显示的表情符号和名称。创建后，在它的对话中决定做什么、何时做。
reactions-edit-note = 更改在侧边栏和列表中显示的表情符号和名称。
reactions-emoji = 图标表情符号
reactions-no-emoji = 无表情符号（使用名称首字）
reactions-create = 创建
reactions-creating = 正在创建…
reactions-name-empty = 请输入名称。
reactions-name-long = 名称最多 { $max } 个字符。
reactions-name-taken = 此工作服务器上已有同名的 Reaction。
reactions-not-created = 创建失败。
reactions-not-run = 运行失败。

## What starts it (src/automation.rs)

reactions-when-review = { $repo } 的 PR 收到审查时
reactions-when-checks = { $repo } 中 PR 的 CI 结束时
reactions-when-comment-issue = { $repo } 的 issue 收到评论时
reactions-when-comment-pr = { $repo } 的 PR 收到评论时
reactions-when-comment = { $repo } 的 issue 或 PR 收到评论时
reactions-when-review-request = { $repo } 的 PR 收到审查请求时
reactions-when-days = 每{ $days } { $time }
reactions-when-every-day = 每天 { $time }
reactions-when-stopped-question = 会话因提问而停止时
reactions-when-stopped-ended = 会话完成一轮时
reactions-when-stopped-either = 会话因提问而停止或完成一轮时
reactions-when-stopped = 会话停止时
reactions-when-unknown = 此版本的 Gasho 无法识别的触发条件
reactions-side-by-side = { $before }、{ $next }
reactions-worktree-of-pr = PR 分支的 worktree
reactions-folder-of-stopped = 已停止的会话的文件夹

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = 由 { $author } 审查
reactions-if-approved = 已批准
reactions-if-changes-requested = 要求更改
reactions-if-commented = 仅评论
reactions-if-verdict = 审查结论为 { $state }
reactions-if-body = 正文包含“{ $body }”
reactions-if-success = 检查通过
reactions-if-failure = 检查未通过
reactions-if-result = 结果为 { $state }
reactions-if-comment-by = { $author } 的评论
reactions-requested-of = 请求 { $reviewer } 审查
reactions-requested-of-me = 请求你审查
reactions-pr-of = { $author } 的 PR
reactions-if-session-in = { $folder } 中的会话
reactions-if-question = 提问包含“{ $body }”
reactions-if-last-reply = 最后一条回复包含“{ $body }”
reactions-if-question-or-reply = 提问或最后一条回复包含“{ $body }”

## The event that ran it

reactions-event-review = 审查
reactions-event-checks = CI 结束
reactions-event-comment = 评论
reactions-event-review-request = 审查请求
reactions-event-question = 会话提问
reactions-event-turn-ended = 轮次结束
reactions-event-stopped = 会话停止
reactions-event-schedule = 定时：{ $time }
reactions-event-manual = 手动运行
reactions-event = { $kind }：{ $what }
reactions-event-detail = { $event }（{ $detail }）
reactions-verdict-approved = 已批准
reactions-verdict-changes-requested = 要求更改
reactions-verdict-commented = 仅评论
reactions-result-success = 通过
reactions-result-failure = 未通过

## What came of a run

reactions-skipped-no-worktree = 没有 worktree，已跳过
reactions-skipped-daily-limit = 已达到每日上限，已跳过
reactions-not-started = 启动失败
reactions-running = 正在运行
reactions-no-reply = 没有回复文本
reactions-open-session = 打开会话
reactions-session-ended = 会话已结束

## The records of the runs

reactions-history = 历史记录
reactions-history-note = Reactions 每次运行的记录
reactions-filter-automations = 按名称或事件筛选自动化
reactions-filter = 按名称或事件筛选 Reactions
reactions-runs = { $count } 次运行
reactions-no-runs = 还没有运行记录。
reactions-runs-shown = 显示 { $shown } 条，共 { $total } 条
reactions-runs-more = 再显示 { $count } 条
reactions-column-time = 时间
reactions-column-automation = 自动化
reactions-column-event = 事件
reactions-column-result = 结果
reactions-sort-none = 排序：默认顺序
reactions-sort-time = 排序：时间
reactions-sort-automation = 排序：自动化
reactions-sort-reaction = 排序：Reaction
reactions-name-deleted = { $name }（已删除）
reactions-history-not-loaded = 无法加载历史记录。
reactions-history-failed = { $server }：{ $why }

## A post in its conversation

reactions-post-event = 事件：
reactions-post-skipped = 已跳过
reactions-post-done = 已完成
reactions-post-working = 正在工作…
reactions-post-no-reply = 没有回复文本。
