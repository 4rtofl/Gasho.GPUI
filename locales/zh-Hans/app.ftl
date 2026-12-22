# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } 已完成回复
app-notification-error = { $session } 因错误停止
app-notification-question = { $session } 有问题要问你
app-notification-plan = { $session } 正在等你批准计划
app-notification-permission = { $session } 正在等你答复权限请求
app-notification-idle = { $session } 正在等待输入
app-notification-open = 打开

## Before the connection (src/ui/auth.rs)

app-connecting = 正在连接到 gasho-hub…
app-connect-failed = 无法连接到 gasho-hub
app-connect-failed-note = 请检查服务器 URL，然后重新连接。
app-server-url = 服务器 URL
app-reconnect = 重新连接
app-register-again = 重新注册
app-register-title = 注册此设备
app-register-note = 要使用 Gasho，请用注册码注册此设备。
app-registration-code = 注册码
app-device-name = 此设备的名称
app-code-how = 可通过以下任一方式获取注册码。注册码 10 分钟内有效，且只能使用一次。
app-code-by-command = 在 Gasho 服务器上运行 { $command }
app-code-by-device = 在已注册的设备上，打开 Gasho 的“设备”页面
app-connects-to = 服务器：{ $url }
app-change-server = 更改

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho 服务器（gasho-hub）的版本比此应用旧，部分功能可能无法正常使用。请在“设备”页面更新 Gasho 服务器。
app-outdated = GPUI 应用（gasho-gpui）的版本比 Gasho 服务器旧，部分功能可能无法正常使用。请更新 GPUI 应用。
app-open-devices = 打开“设备”页面
app-open-releases = 打开 GPUI 应用的发布页面

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = 首页
app-worktree-not-listed = 此 worktree 不在侧边栏中。
app-worktree-empty = 此 worktree 没有会话。点击标签页右侧的 + 启动新会话，或从左侧的历史记录中重新打开历史对话。
app-worktree-of-registered = 这是已添加仓库的 worktree，只要还在 Git 的列表中，就会显示在侧边栏中。
app-worktree-of-registered-named = 这是已添加仓库（{ $repo }）的 worktree，只要还在 Git 的列表中，就会显示在侧边栏中。
app-worktree-forget = 从侧边栏移除
app-session-starting = 正在启动会话，稍后就会显示。
app-session-not-gasho = 此会话不是从 Gasho 启动的，因此不显示。
app-session-missing = 找不到此会话。会话已结束，或此工作服务器上的 gasho-daemon 未连接。
app-session-missing-on = 找不到此会话。会话已结束，或 { $server } 上的 gasho-daemon 未连接。

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = 搜索 worktree、会话和操作
app-palette-none = 没有与“{ $query }”匹配的内容
app-palette-move = 移动
app-palette-run = 运行
app-palette-toggle = 打开或关闭
app-palette-actions = 操作
app-palette-pages = 页面
app-palette-worktrees = worktree
app-palette-sessions = 会话
app-palette-open-sidebar = 打开侧边栏
app-palette-fold-sidebar = 收起侧边栏
app-palette-next = 转到下一个 worktree
app-palette-no-next = 这是侧边栏中的最后一个 worktree。
app-palette-previous = 转到上一个 worktree
app-palette-no-previous = 这是侧边栏中的第一个 worktree。
app-palette-delete-session = 删除当前会话…
app-palette-no-session = 打开会话后可用。
app-palette-new-session = 新建会话…
app-palette-repos = 添加或移除仓库…
app-palette-clone = 克隆仓库…
app-palette-settings = 设置
app-palette-accounts = 账号
app-palette-branch = 分支 { $branch }
app-palette-folder = 文件夹 { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = 新名称
app-new-heading-name = 新分组的名称
app-heading-name = 分组名称
app-filter-conversations = 按提示词或首行筛选
app-search-settings = 搜索设置
app-login-code = 授权码
app-api-name = 例如：公司内部推理服务器
app-reaction-name = 例如：epic-review
app-folder-name = 例如：my-workspace
app-clone-repo = owner/name 或 GitHub URL
app-clone-folder = 留空则使用仓库名称
app-other-answer = 其他（用自己的话回答）
app-plan-feedback = 请写下需要修改的地方，Claude 会重新制定计划
app-screen-feedback = 告诉 { $agent } 拒绝的原因或替代做法（可选）

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = 要使用它，请在 { $server } 的 ~/.qwen/ 中设置模型和 API 密钥。
app-agent-needs-login = 要使用它，请在 { $server } 上运行 { $command }。
app-agent-not-checked = 无法检查 { $server } 上 { $agent } 的状态。
app-launch-tip = { $action }：{ $agent }（右键点击或长按可选择智能体）
app-no-server-launches = 没有可启动会话的工作服务器。
app-folder-missing = 请输入文件夹。
app-launched = 已启动
app-launched-warning = 已启动（{ $warning }）
app-launch-failed = 启动失败
app-launch-failed-why = 启动失败：{ $error }
app-not-launched = 启动失败。
app-not-launched-in = “{ $worktree }”中的新会话：{ $why }
app-unknown-reason = 原因未知
app-register-folder-in-panel = 你可以通过侧边栏中的“添加仓库”来添加此文件夹。
app-register-folder-in-menu = 你可以通过筛选菜单中的“添加或移除仓库…”来添加此文件夹。

## The open session (src/ui/mod.rs)

app-result-lost = 连接已断开，无法确认结果。如果没有送达，请重新发送。
app-refused = gasho-hub 拒绝了请求：{ $error }
app-send-failed = 发送失败
app-send-failed-why = 发送失败：{ $error }
app-not-sent = 发送失败。
app-sent-unknown = 与 Gasho 服务器的连接已断开，你的提示词可能未发送。Claude 工作期间送达的提示词，会在工作完成后显示在对话中。如果没有显示，请将其放回输入框，然后重新发送。
app-sent-unknown-unread = 与 Gasho 服务器的连接已断开，你的提示词可能未发送。Claude 工作期间送达的提示词，会在工作完成后显示在对话中。向上滚动可加载断开期间的对话。如果那里也没有，请将其放回输入框，然后重新发送。
app-hub-connection-lost = 与 gasho-hub 的连接已断开。
app-resume-unknown = 连接已断开，无法确认会话是否已恢复。
app-stopped = 已中断
app-stop-failed = 中断失败
app-task-not-stopped = 停止失败。
app-task-stop-failed = 停止失败
app-not-answered = 无法发送回答。
app-cancel-failed = 取消失败
app-background-not-kept = 无法保存后台列表的展开状态。{ $error }
app-skills-outdated = 此工作服务器上的 gasho-daemon 版本过旧，无法提供技能建议。请更新 gasho-daemon。
app-skills-failed = 无法加载技能：{ $error }
app-skills-not-loaded = 原因未知
app-skills-loading = 正在加载技能…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = 此会话无法添加附件。
app-attach-remove = 此会话无法添加附件。请移除附件。
app-attach-pick = 选择要添加的文件
app-attach-pick-failed = 无法打开文件选择窗口：{ $error }
app-save-where-failed = 无法打开保存对话框：{ $error }
app-file-saved = 已保存：{ $path }
app-file-not-saved = 保存失败：{ $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = 无法加载历史对话。
app-history-not-reopened = 无法重新打开对话。
app-history-read-failed = 无法加载历史记录。{ $error }
app-history-resume-failed = 恢复失败。{ $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = 无法退出登录：{ $error }
app-not-marked-read = 无法标为已读：{ $error }
app-worktree-not-moved = 无法移动“{ $worktree }”（{ $reason }）。
app-sidebar-not-kept = 无法保存侧边栏的状态。{ $error }

## An agent on a working server (src/state.rs)

app-agent-available = 可用
app-agent-logged-out = 未登录
app-agent-unknown = 无法检查状态
app-agy-missing = 找不到 agy（请将其加入 PATH，或用 GASHO_AGY_BIN 指定位置）
app-agy-hub-outdated = 将 Gasho 服务器更新到 { $version } 或更高版本后即可使用

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = 开放中
app-ref-draft = 草稿
app-ref-done = 已完成
app-ref-not-planned = 未计划
app-ref-merged = 已合并
app-ref-closed = 已关闭
app-ref-issue-opened = 于 { $date } 创建
app-ref-pr-opened = 于 { $date } 创建
app-ref-pr-merged = · 于 { $date } 关闭
app-ref-files = { $count } 个文件
app-ref-no-changes = 无更改
app-ref-sub-issues = 子 issue { $done }/{ $total }
app-ref-no-sub-issues = 无子 issue
app-ref-comments = { $count } 条评论
app-ref-closed-on = 于 { $date } 关闭
app-ref-missing = 找不到 #{ $number }
app-ref-failed = 无法从 GitHub 加载
app-ref-gh-logged-out = 此机器上的 gh 未登录。在终端中运行 gh auth login 后即可查看。
app-ref-rate-limit = 已达到 API 的请求上限。请稍后再试。
app-ref-gh-missing = 此机器上未安装 gh。

## Small parts

app-resize-tip = 拖动以调整宽度（双击恢复）
app-undo = 撤销
app-badge = { $count } 个会话等待你确认
app-desktop-comment = { $name } 原生应用

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = 无法确定设置文件的位置（请设置 { $variable }）
app-config-failed = 无法读写设置文件：{ $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = 此设备的注册已失效。请重新注册。
app-hub-too-old = 此 gasho-hub 版本过旧。其协议版本为 { $protocol }，此应用支持 { $from }–{ $to }。
app-hub-too-new = 此 GPUI 应用版本过旧。gasho-hub 的协议版本为 { $protocol }，此应用支持 { $from }–{ $to }。
app-hub-url = URL 必须以 http:// 或 https:// 开头：{ $url }
app-hub-not-there = { $url } 没有返回 gasho-hub 的响应（{ $why }）。{ $then }
app-hub-not-where-told = { $url } 指向的 { $hub } 没有返回 gasho-hub 的响应（{ $why }）
app-hub-no-answer = 无法连接：{ $error }
app-hub-unreachable = 无法连接到 gasho-hub：{ $error }
app-hub-status = { $what } 返回了 { $status }
app-hub-status-why = gasho-hub 返回了 { $status }：{ $why }
app-hub-odd-answer = { $path } 的响应不是 gasho-hub 的格式
app-hub-not-ok = { $path } 返回了 ok: false
app-hub-path-unread = 无法读取 { $path }：{ $error }
app-hub-not-json = { $path } 的响应不是包含 { "{" }"hub"{ "}" } 的 JSON
app-hub-not-url = { $path } 中的 hub 不是 URL：{ $value }
app-hub-no-cookie = gasho-hub 的响应中没有 gasho_device Cookie
app-hub-answer-unread = 无法读取响应：{ $error }
app-hub-file-unread = 无法读取文件（{ $status }）
app-hub-file-unread-why = 无法读取文件（{ $status }）：{ $why }
app-hub-file-cut = 未能读取完整文件：{ $error }
app-hub-file-too-large = 文件过大（上限 { $limit } MiB）
app-hub-image-failed = 无法读取图片：{ $error }
app-hub-image-unread = 无法读取图片（{ $status }）
app-hub-download-failed = 无法下载文件（{ $status }）
app-hub-download-failed-why = 无法下载文件（{ $status }）：{ $why }
app-hub-save-cut = 未能保存完整文件：{ $error }
app-hub-save-not-placed = 无法将文件放到保存位置：{ $error }
app-hub-no-temporary = 无法创建临时文件
app-hub-no-temporary-why = 无法创建临时文件：{ $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = 无法连接到 { $url }：{ $error }
app-ws-cookie = 无法将已保存的令牌写入 Cookie
app-ws-no-wait = 无法创建 WebSocket 的等待机制：{ $error }
app-ws-no-thread = 无法创建 WebSocket 线程：{ $error }
app-ws-over = 与 gasho-hub 的连接已关闭
app-ws-handshake = 握手超时
app-ws-ping = gasho-hub 未响应 ping
app-ws-closed = gasho-hub 关闭了连接
app-ws-closed-code = gasho-hub 关闭了连接（{ $code }）
app-ws-closed-why = gasho-hub 关闭了连接（{ $code }：{ $reason }）
app-ws-kind = 无法等待此类连接
app-ws-address = 找不到 { $host } 的地址
