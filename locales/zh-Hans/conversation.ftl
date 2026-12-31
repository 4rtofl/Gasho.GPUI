# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } 次工具调用
conversation-tool-input = 输入
conversation-tool-result = 结果（{ $count } 个字符）
conversation-tool-error = 错误（{ $count } 个字符）
conversation-tool-result-label = 结果
conversation-tool-no-result = （暂无）
conversation-tool-no-output = （无输出）
conversation-tool-failed = 错误
conversation-tools-failed = { $count } 个错误
conversation-subagent = 子智能体
conversation-copy = 复制
conversation-copied = 已复制

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = 工作服务器“{ $server }”已离线。连接后将继续加载其余内容。
conversation-not-loaded = 无法加载对话：{ $error }
conversation-empty = 还没有消息
conversation-loading-older = 正在加载更早的消息…

## Lines of the conversation

conversation-unreadable = 无法显示此行
conversation-interrupted = 已中断
conversation-summarized = 对话已总结
conversation-link-disabled = 为安全起见，已禁用此链接

## What the person sent

conversation-sent = 你发送的消息
conversation-image = 图片
conversation-pending-command = 等待运行（工作完成后）
conversation-pending-running = 正在运行…
conversation-pending-message = 等待发送（工作完成后）
conversation-pending-step = 等待发送（当前步骤完成后）

## Files and images

conversation-press-to-show = { $name }（点击查看）
conversation-press-to-save = { $name }（点击保存）
conversation-press-to-enlarge = { $name }（点击放大）
conversation-files-offline = 工作服务器已离线，无法保存文件。
conversation-media-offline = 工作服务器已离线，无法显示图片和视频。
conversation-media-files-offline = 工作服务器已离线，无法显示图片和视频，也无法保存文件。
conversation-files-not-sent = 发送失败：{ $error }
conversation-no-reason = （未记录原因）
conversation-image-named = 图片：{ $name }
conversation-image-unsupported = { $name }：无法显示此格式（{ $type }）
conversation-image-missing = { $name }：无法显示（文件可能已被删除或移动）
conversation-type-unknown = 未知类型

## An image over the whole window

conversation-viewer-previous = 上一个（←）
conversation-viewer-next = 下一个（→）
conversation-viewer-unsupported = 无法显示此格式（{ $type }）
conversation-viewer-missing = 无法显示（文件可能已被删除或移动）
conversation-viewer-unreadable = 无法读取图片。文件可能已不存在，或工作服务器未连接。
conversation-viewer-scale = 缩放比例
conversation-viewer-fit = 适合窗口
conversation-viewer-fit-tip = 缩放到可显示整张图片的大小
conversation-subtasks = 分派的工作
conversation-subtask-open = 打开
conversation-subtask-stop = 停止
conversation-subtask-stopping = 正在停止…
conversation-subtask-stop-tip = 中断此工作。对话会保留，之后仍可打开
conversation-subtask-not-stopped = 无法停止
conversation-subtask-full = 全屏打开
conversation-subtasks-given = 已分派 { $count } 项工作
conversation-subtask-working = 工作中
conversation-subtask-done = 已完成
conversation-subtask-stopped = 已停止
conversation-subtask-unfinished = 未完成
conversation-subtask-not-started = 无法启动：{ $error }
conversation-subtasks-used = 分派到工作的智能体
conversation-subtasks-more = 另有 { $count } 个
