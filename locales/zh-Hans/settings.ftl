# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = 设置
settings-none-found = 没有匹配的设置。
settings-agents-heading = 新会话的默认设置
settings-agents = 智能体

## 一般

settings-general = 通用
settings-general-value-on = 按 Ctrl+Enter 发送：开
settings-general-value-off = 按 Ctrl+Enter 发送：关
settings-general-words = 按 Ctrl+Enter 发送 换行 回车 发送

settings-ctrl-enter-send = 按 Ctrl+Enter 发送
settings-ctrl-enter-send-description = 开启后，在输入框中按 Enter 换行，按 Ctrl+Enter（macOS 上为 ⌘+Enter）发送。关闭后，按 Enter 发送，按 Shift+Enter 换行。此设置仅适用于此设备。
settings-ctrl-enter-send-not-saved = 无法保存发送方式。{ $error }

## 表示

settings-display = 显示
settings-display-value = 对话文字 { $size }px
settings-display-words = 对话文字大小 字号 字体 示例 恢复默认

settings-theme = 主题
settings-theme-description = 整个界面的配色。选择主题之前，使用已启用的主题插件的配色。此设置仅适用于此设备。
settings-theme-gasho = Gasho（默认）
settings-theme-light = 浅色
settings-theme-not-saved = 无法保存主题。{ $error }
settings-theme-plugin-note = 可以在“设置”的“显示”中选择主题。
settings-theme-words = 主题 配色 配色方案 颜色

settings-island-header = 将顶栏显示为 Dynamic Island
settings-island-header-description = 会话页面的顶栏以 Dynamic Island 的形式浮在对话上方。平时收起，将指针移到上面时展开。此设置仅适用于此设备。
settings-island-header-not-saved = 无法保存顶栏的设置。{ $error }

settings-text-size = 对话文字大小
settings-text-size-description = 会话页面中对话的文字。输入框的文字不变。此设置仅适用于此设备。
settings-text-size-description-plugins = 会话页面中对话的文字，以及插件页面中阅读的文字。输入框和按钮的文字不变。此设置仅适用于此设备。
settings-text-size-standard = （默认）
settings-text-size-reset = 恢复默认
settings-text-size-smaller = 缩小
settings-text-size-larger = 放大
settings-text-size-sample = 示例
settings-text-size-not-saved = 无法保存文字大小。{ $error }

settings-sample-request = 登录按钮有时点不了。查一下原因并修复
settings-sample-cause = 原因在于禁用按钮的条件。如果邮箱地址前后有**空格**，就会被判定为格式不正确。
settings-sample-trimmed = 现在会先去掉前后的空格再进行判断
settings-sample-tested = 为 `LoginForm` 添加了 1 个测试

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = “{ $title }”的说明

## 通知

settings-notifications = 通知
settings-notifications-on = 开 · { $count } 种
settings-notifications-off = 关
settings-notifications-words = 铃铛 桌面通知 在此设备上通知 首页通知 已完成 等待确认 等待输入 错误

settings-notify = 在此设备上通知
settings-notify-description = Gasho 运行期间，系统通知只显示会话名称和通知类型，不会显示对话内容。Gasho 位于前台时，不会在此设备上通知。此设置仅适用于此设备。
settings-notify-choose = 开启后，可以选择要通知的类型。
settings-notify-not-saved = 无法保存通知设置。{ $error }
settings-notify-not-shown = 无法在此设备上显示通知：{ $why }

settings-home-notify = 首页上的通知
settings-home-notify-description = 选择在首页的通知列表、“首页”旁的数字，以及侧边栏和标签页的铃铛上显示的类型。已关闭类型的通知仍会保留。此设备收到哪些通知，由“在此设备上通知”决定。此设置在所有设备上都相同。

settings-notify-done = 已完成
settings-notify-done-note = 智能体完成回复时
settings-notify-permission = 等待确认
settings-notify-permission-note = 权限请求、问题或计划需要你答复时
settings-notify-idle = 等待输入
settings-notify-idle-note = 回复后一段时间没有输入时
settings-notify-error = 错误
settings-notify-error-note = 会话因错误停止时

## The agents' defaults

settings-agent-default = { $agent } 的默认设置
settings-no-effort = 无 Effort
settings-claude-words = 默认智能体 默认模型 默认 Effort Opus Fable Sonnet Haiku
settings-agent-words = 默认智能体 模型 Effort
settings-qwen-words = 默认智能体 模型 Effort 不思考
settings-defaults-words = 默认智能体 模型 Effort 价格

settings-default-agent = 设为默认智能体
settings-default-agent-claude = 点击“+”会启动 Claude Code。将其他智能体设为默认后，此项会关闭。此设置在所有设备上都相同。
settings-default-agent-other = 点击“+”会启动 { $agent }；在无法使用 { $agent } 的工作服务器上，则启动 Claude Code。关闭此项后，恢复为 Claude Code。此设置在所有设备上都相同。
settings-defaults-agent = 默认智能体
settings-defaults-agent-description = 点击“+”时启动的智能体。在无法使用所选智能体的工作服务器上，则启动 Claude Code。此设置在所有设备上都相同。
settings-defaults-claude-description = 新启动的 Claude Code 会话（从界面、插件或 gasho-daemon session launch 启动）使用的模型和 Effort。如果模型没有该 Effort，则使用该模型最接近的 Effort 启动。启动后，可以在输入框中为该会话单独切换。重新打开或分叉会话时不使用。此设置在所有设备上都相同。
settings-defaults-pick-model = 选择模型
settings-defaults-models = { $agent } 的模型
settings-defaults-price = 输入 ${ $input } · 输出 ${ $output }
settings-defaults-model-missing = { $model } { $why }。

settings-claude-model-description = 新启动的 Claude Code 会话（从界面、插件或 gasho-daemon session launch 启动）使用的模型。启动后，可以在输入框中为该会话单独切换模型。重新打开或分叉会话时不使用。此设置在所有设备上都相同。
settings-claude-effort-description = 新启动的 Claude Code 会话使用的 Effort。如果模型没有该 Effort，则使用该模型最接近的 Effort 启动。重新打开或分叉会话时不使用。此设置在所有设备上都相同。
settings-agent-model-description = 新启动的 { $agent } 会话（从界面、插件或 gasho-daemon session launch 启动）使用的模型和 Effort。如果工作服务器上的 { $agent } 没有其中某一项，启动时将不使用该项，并在界面上提示。重新打开或分叉会话时不使用。此设置在所有设备上都相同。
settings-agent-model-description-near = 新启动的 { $agent } 会话（从界面、插件或 gasho-daemon session launch 启动）使用的模型和 Effort。如果工作服务器上的 { $agent } 没有该模型，启动时将不使用它。如果模型没有该 Effort，则使用最接近的。两种情况都会在界面上提示。重新打开或分叉会话时不使用。此设置在所有设备上都相同。

settings-model-own = 沿用工作服务器上 { $agent } 的设置
settings-model-not-listed = 不在列表中
settings-model-not-anywhere = 不在任何工作服务器的列表中
settings-model-not-on-pro = 在 Pro 套餐中不可用
settings-more-models = 其他模型
settings-no-fable-on-pro = 在使用 Pro 套餐的工作服务器上无法使用 Fable。即使默认模型是 Fable，那里的会话也会使用 Claude Code 的默认模型启动。
settings-no-models-yet = 打开 { $agent } 会话后，即可在这里选择 { $agent } 的模型。

settings-claude-effort-own = 沿用工作服务器上 Claude Code 的设置（effortLevel）启动。
settings-agent-effort-own = 沿用 { $agent } 的设置启动。
settings-model-without-effort = { $model } 没有 Effort 档位。
settings-effort-none = 不思考
settings-effort-none-note = 不思考，直接回答
settings-effort-minimal-note = 几乎不思考就回答
settings-effort-ultra-note = 思考最充分，并自动拆分工作

settings-default-model-gone = 默认模型“{ $model }”不在任何工作服务器的 { $agent } 列表中。启动时不使用它，而是使用 { $agent } 自身的默认模型。
settings-default-effort-without = { $model } 没有 Effort 档位。启动时不使用默认 Effort“{ $effort }”。
settings-default-effort-near = { $model } 没有默认 Effort“{ $effort }”。启动时使用该模型最接近的 Effort。
settings-default-effort-not-on-model = 默认 Effort“{ $effort }”不能用于 { $model }。启动时不使用它，而是使用 { $agent } 自身的默认 Effort。
settings-default-effort-not-on-any = 默认 Effort“{ $effort }”不能用于 { $agent } 的任何模型。启动时不使用它，而是使用 { $agent } 自身的默认 Effort。

## サイドバー

settings-sidebar = 侧边栏
settings-sidebar-value-no-headings = 无 worktree 分组
settings-sidebar-value-headings = { $count } 个 worktree 分组
settings-sidebar-value-items = { $count } 项 · 已隐藏 { $hidden } 项
settings-sidebar-words = worktree 分组 自定义状态 侧边栏项目 调整顺序 更多工具 恢复初始顺序

settings-item-look = 侧边栏项目的显示方式
settings-item-look-description = 侧边栏上方从“首页”到“设置”各项目的显示方式。此设置仅适用于此设备。
settings-item-look-names = 显示名称
settings-item-look-standard = （默认）
settings-item-look-tiles = 仅显示图标
settings-item-look-not-saved = 无法保存侧边栏项目的显示方式。{ $error }
settings-item-look-words = 侧边栏项目的显示方式 显示名称 仅显示图标 磁贴

settings-items = 侧边栏项目
settings-items-description = 拖动或使用 ↑↓ 调整顺序。关闭插件添加的项目后，它会从侧边栏中隐藏，但仍可从“设置”上方的“更多工具”中打开。此设置在所有设备上都相同。
settings-items-reset = 恢复初始顺序
settings-items-drag = 拖动以调整顺序
settings-items-show = 在侧边栏中显示“{ $item }”
settings-items-of-gasho = Gasho 自带
settings-items-of-plugin = { $plugin } 插件
settings-items-of-plugin-hidden = { $plugin } 插件 · 在“更多工具”中
settings-items-more = 更多工具
settings-items-more-holds = 包含 { $count } 个已隐藏的项目。始终位于“设置”上方
settings-items-more-empty = 仅在有隐藏项目时显示
settings-items-last = 始终位于最后

settings-headings = worktree 分组
settings-headings-description = 侧边栏按“自定义状态”对 worktree 分组时使用的分组。要按此顺序显示分组，请打开侧边栏 worktree 列表的 ▤ 菜单，将分组方式设为“自定义状态”。将 worktree 拖到某个分组上，即可放入该分组。未放入任何分组的 worktree，以及所在分组已被删除的 worktree，会列在最后的“其他”中。分组及其中的 worktree 在所有设备上相同。
settings-headings-count = { $count } 个
settings-headings-none = 还没有分组。所有 worktree 都列在“其他”中。
settings-headings-add = 添加分组
settings-headings-delete = 删除
settings-headings-too-long = 分组名称最多 { $max } 个字符。
settings-move-up = 上移
settings-move-down = 下移

## プラグイン

settings-plugins = 插件
settings-plugins-words = 插件设置
settings-orchestration-words = 编排者 各角色的模型 候选 Effort 添加角色 剩余用量不多时 限额 模型的特点 恢复默认

## バージョン

settings-versions = 版本
settings-versions-words = 版本 gasho-hub gasho-daemon gasho-gpui 插件 API 复制 更新
settings-versions-hub = Gasho 服务器（gasho-hub）
settings-versions-build = 应用构建版本
settings-versions-plugin-api = 插件 API
settings-versions-daemon = gasho-daemon（{ $name }）
settings-versions-plugin-api-of = 插件 API { $version }
settings-versions-line = { $version }（{ $details }）
settings-versions-copy = 复制版本信息
settings-versions-copied = 已复制
settings-versions-update = 更新到 { $version }
settings-versions-newer = { $version } 已发布
settings-versions-open-updates = 在“设备”页面查看更新

## ログ

settings-logs = 日志
settings-logs-words = 运行日志 记录 错误 警告 导出
settings-logs-source = 要读取的日志
settings-logs-level = 级别
settings-logs-level-all = 所有级别
settings-logs-level-info = 信息及以上
settings-logs-level-warn = 警告及以上
settings-logs-level-error = 仅错误
settings-logs-since = 起始日期
settings-logs-since-all = 从最早开始
settings-logs-since-day = 起始：{ $day }
settings-logs-until = 结束日期
settings-logs-until-all = 到最新为止
settings-logs-until-day = 截至：{ $day }
settings-logs-search = 按词筛选
settings-logs-refresh = 刷新
settings-logs-export = 导出
settings-logs-offline = 未连接，无法读取日志。
settings-logs-outdated = 更新以下程序后即可读取：{ $programs }
settings-logs-off = 当前设置为不保留日志。
settings-logs-unreadable = 未能读取日志。
settings-logs-no-answer = 没有收到答复。
settings-logs-none = 没有符合条件的行。
settings-logs-empty = 还没有日志。
settings-logs-end = 没有更早的日志了。
settings-logs-searched = 到这里为止没有符合条件的行。
settings-logs-search-on = 继续查找
settings-logs-skipped = 无法读取的行：{ $count }
settings-logs-saved = 已保存：{ $file }
settings-logs-not-saved = 保存失败：{ $error }

## モニタ

settings-monitor = 监视器
settings-monitor-words = 硬件 监视器 CPU GPU 内存 磁盘 网络 负载 使用率
settings-monitor-every = 每 2 秒更新一次
settings-monitor-outdated = 更新 gasho-daemon 和 Gasho 服务器后即可查看。
settings-monitor-outdated-direct = 更新 gasho-daemon 后即可查看。
settings-monitor-behind = 窗口位于后方时，会暂停更新。
settings-monitor-stopped = 更新已停止。
settings-monitor-cores = { $count } 核
settings-monitor-load = 负载 { $load }
settings-monitor-disk = 磁盘
settings-monitor-network = 网络
settings-monitor-read = 读取 { $speed }
settings-monitor-written = 写入 { $speed }
settings-monitor-received = 接收 { $speed }
settings-monitor-sent = 发送 { $speed }
settings-monitor-speed = { $amount }/秒
settings-monitor-highest = 最高 { $speed }
settings-monitor-graph = 过去 5 分钟：{ $values }
settings-monitor-range = { $low } 至 { $high }
settings-monitor-gpus-unreadable = 无法读取 GPU 的数值
settings-monitor-no-gpu = 没有 GPU
settings-monitor-gpu-driver = 无法使用 nvidia-smi，因此读取不到使用率
settings-monitor-gpu-permission = 没有权限，因此读取不到使用率
settings-monitor-gpu-unsupported = 无法读取此 GPU 的使用率
settings-monitor-unreadable = 无法读取
settings-monitor-disk-space-unreadable = 无法读取已用空间
settings-monitor-disk-speed-unreadable = 无法读取读写速度

## Errors

settings-file-missing = 找不到设置文件。
settings-not-saved = 保存失败：{ $error }
settings-refused = Gasho 服务器拒绝了请求。
settings-no-answer = 未收到响应。
