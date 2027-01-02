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
app-notice-done = 已完成回复
app-notice-permission = 正在等待你确认
app-notice-idle = 正在等待输入
app-notice-error = 因错误停止
app-notification-open = 打开

## Before the connection (src/ui/auth.rs)

app-connecting = 正在连接到 Gasho 服务器…
app-connect-failed = 无法连接到 Gasho 服务器
app-connect-failed-note = 正在自动重试。如果更改了 URL，请点击“重新连接”。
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
app-list-unread-newer = 无法读取从 Gasho 服务器（gasho-hub）收到的新列表。当前显示的是之前收到的列表，因此部分内容不是最新的。
app-list-unread-first = 无法读取从 Gasho 服务器（gasho-hub）收到的列表，因此无法显示工作服务器和会话。
app-list-unread-update = { $told }请将 GPUI 应用和 Gasho 服务器更新到最新版本。
app-list-unread = 无法读取列表。

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } 已发布。请用当初安装时的方式更新。
app-update-by-package = { $version } 已发布。可以用以下命令更新。
app-update-move-app = { $version } 已发布。将 { $app }.app 移到“应用程序”文件夹并重新打开后，即可从这里更新。
app-update-downloading = 正在下载 { $version }（{ $percent }%）
app-update-checking = 正在检查 { $version }…
app-update-ready = { $version } 已准备就绪。重新打开后，尚未发送的文字将会丢失。
app-update-ready-unsaved = { $version } 已准备就绪。重新打开后，尚未发送的文字和未保存的文件更改将会丢失。
app-update-leave = 重新打开
app-update-leaving = 正在以 { $version } 重新打开…
app-update-failed = 无法更新到 { $version }。{ $why }。
app-update-again = 重试
app-update-open-release = 打开发布页面
app-update-did-not-start = { $version } 未能启动，因此已恢复到 { $this }。
app-update-not-put = 无法替换为 { $version }，因此仍以 { $this } 重新打开。

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = 首页
app-worktree-not-listed = 此 worktree 不在侧边栏中。
app-worktree-empty = 此 worktree 没有会话。点击标签页右侧的 + 启动新会话，或从左侧的历史记录中重新打开历史对话。
app-worktree-empty-without-tabs = 此 worktree 没有会话。你可以启动新会话，或从上方那一行左侧的历史记录中重新打开历史对话。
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
app-palette-next-session = 转到下一个会话
app-palette-no-next-session = 这是侧边栏中的最后一个会话。
app-palette-previous-session = 转到上一个会话
app-palette-no-previous-session = 这是侧边栏中的第一个会话。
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
app-folder-missing = 请输入文件夹。
app-launched = 已启动
app-launched-warning = 已启动（{ $warning }）
app-not-launched = 启动失败。
app-not-launched-in = “{ $worktree }”中的新会话：{ $why }
app-unknown-reason = 原因未知
app-register-folder-in-panel = 你可以通过侧边栏中的“添加仓库”来添加此文件夹。
app-register-folder-in-menu = 你可以通过筛选菜单中的“添加或移除仓库…”来添加此文件夹。

## The open session (src/ui/mod.rs)

app-send-failed = 发送失败
app-not-sent = 发送失败。
app-task-not-stopped = 停止失败。
app-not-answered = 无法发送回答。
app-cancel-failed = 取消失败。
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

## Told over the page (src/ui/mod.rs)

app-log-out-failed = 无法退出登录：{ $error }
app-worktree-not-moved = 无法移动{ $worktrees }（{ $reason }）。
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }、“{ $worktree }”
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
app-settings-not-kept = 无法保存设置。{ $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = 此设备未注册。
app-hub-shuts-out = Gasho 服务器不允许来自此设备所在网络的连接。请检查服务器的设置（GASHO_ALLOW_NETS），或使用 https:// URL。
app-hub-too-old = 此 gasho-hub 版本过旧。其协议版本为 { $protocol }，此应用支持 { $from }–{ $to }。
app-hub-too-new = 此 GPUI 应用版本过旧。gasho-hub 的协议版本为 { $protocol }，此应用支持 { $from }–{ $to }。
app-hub-url = URL 必须以 http:// 或 https:// 开头：{ $url }
app-hub-not-there = { $url } 没有返回 Gasho 服务器的响应（{ $why }）。{ $then }
app-hub-not-where-told = { $url } 指向的 { $hub } 没有返回 Gasho 服务器的响应（{ $why }）
app-hub-unreachable = 无法连接到 Gasho 服务器。
app-hub-status = { $path } 返回了 { $status }
app-hub-status-alone = Gasho 服务器返回了 { $status }
app-hub-status-why = Gasho 服务器返回了 { $status }：{ $why }
app-hub-odd-answer = { $path } 的响应不是 Gasho 服务器的格式
app-hub-not-ok = { $path } 返回了 ok: false
app-hub-not-json = { $path } 的响应不是包含 { "{" }"hub"{ "}" } 的 JSON
app-hub-not-url = { $path } 中的 hub 不是 URL：{ $value }
app-hub-redirect-not-followed = { $path } 重定向到了其他地址，但此应用不会自动切换过去。如果服务器已迁移，请用新的 URL 重新注册。
app-hub-not-followed = { $path } 指向了 { $hub }，但此应用不会自动切换过去。如果服务器已迁移，请用新的 URL 重新注册。
app-hub-no-cookie = Gasho 服务器的响应中没有 gasho_device Cookie
app-hub-refused-too-often = 尝试次数过多。请等待几分钟，然后重新输入注册码。
app-hub-refused-code = 注册码不正确、已被使用或已过期。
app-hub-refused = 错误（{ $status }）：{ $why }
app-hub-answer-unread = 无法读取响应：{ $error }
app-hub-file-unread = 无法读取文件（{ $status }）
app-hub-file-unread-why = 无法读取文件（{ $status }）：{ $why }
app-hub-file-cut = 未能读取完整文件：{ $error }
app-hub-file-cut-or-changed = 连接中途断开，或文件在读取期间发生了变化
app-hub-file-size-unknown = 无法获知文件大小
app-hub-file-refused = 工作服务器无法读取此文件（403）
app-hub-file-gone = 文件不存在（已被删除或移动）
app-hub-file-offline = 工作服务器已离线，无法读取文件（503）
app-hub-file-no-answer = 工作服务器没有响应（504）
app-hub-file-too-large = 文件过大（上限 { $limit } MiB）
app-hub-image-failed = 无法读取图片：{ $error }
app-hub-image-unread = 无法读取图片（{ $status }）
app-hub-download-failed = 无法下载文件（{ $status }）
app-hub-download-failed-why = 无法下载文件（{ $status }）：{ $why }
app-hub-save-cut = 未能保存完整文件：{ $error }
app-hub-save-not-placed = 无法将文件放到保存位置：{ $error }
app-hub-no-temporary = 无法创建临时文件
app-hub-no-temporary-why = 无法创建临时文件：{ $error }
app-hub-no-connection = 无法连接到 gasho-hub：{ $error }
app-hub-component-refused = 无法下载组件（{ $status }）
app-hub-component-refused-why = 无法下载组件（{ $status }）：{ $why }
app-hub-component-failed = 无法下载组件：{ $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = 另一项更新正在进行。请等待其完成。
app-update-unreachable = 无法连接到下载站点：{ $error }
app-update-status = 下载站点返回了 { $status }
app-update-answer-unread = 无法读取下载站点的响应：{ $error }
app-update-cut = 下载中途断开：{ $error }
app-update-no-folder = 无法创建用于更新的文件夹：{ $error }
app-update-no-lock = 无法获取更新锁：{ $error }
app-update-not-written = 无法保存下载的文件：{ $error }
app-update-wrong-size = { $file } 的大小为 { $came } B，与下载站点给出的 { $told } B 不一致
app-update-wrong-sha256 = { $file } 的 SHA-256 与下载站点给出的不一致
app-update-not-unpacked = 无法解压 { $file }：{ $error }
app-update-bad-path = 压缩包中有链接，或有指向压缩包外部的路径：{ $path }
app-update-without-app = { $file } 中没有此应用
app-update-no-program = 压缩包中没有可以运行的程序
app-update-not-run = 无法运行新版本：{ $error }
app-update-run-failed = 无法运行新版本（{ $status }）
app-update-says-nothing = 新版本没有说明自己是哪个应用
app-update-says-unread = 无法读取新版本的响应
app-update-other-app = 压缩包中的内容是 { $found }，而不是 { $told }
app-update-not-started = 无法启动更新进程：{ $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = 无法连接到 { $url }：{ $error }
app-ws-cookie = 无法将已保存的令牌写入 Cookie
app-ws-no-wait = 无法创建 WebSocket 的等待机制：{ $error }
app-ws-no-thread = 无法创建 WebSocket 线程：{ $error }
app-ws-handshake = 握手超时
app-ws-ping = gasho-hub 未响应 ping
app-ws-closed = gasho-hub 关闭了连接
app-ws-closed-code = gasho-hub 关闭了连接（{ $code }）
app-ws-closed-why = gasho-hub 关闭了连接（{ $code }：{ $reason }）
app-ws-cut = 与 gasho-hub 的连接已断开
app-ws-kind = 无法等待此类连接
app-ws-address = 找不到 { $host } 的地址
app-ws-full = gasho-hub 目前不接收消息，因此无法发送
app-ws-too-large = 消息太大，因此无法发送

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = 页面中没有 gashoHost
app-page-version = gashoHost 的版本不一致（页面：{ $page }，此应用：{ $app }）
app-page-stopped = 应用已停止：{ $error }
app-page-no-reason = 页面没有给出原因
app-page-no-answer = 页面没有响应
app-direct-registers-both = 此机器上的 gasho-daemon 也会一并注册，分组和设置会保留。
app-direct-back = 不注册，直接使用
app-direct-moved = 此机器上的 gasho-daemon 已注册到 Gasho 服务器。把此设备也注册后，即可继续使用。
app-direct-not-registered = 无法注册此机器上的 gasho-daemon：{ $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Android 应用没有提供宿主
