# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = 启动新会话
clone-launch-note = 在工作服务器上启动会话。你可以在 Gasho 中输入内容。
clone-launch-note-claude = 在工作服务器上启动 { $command }。你可以在 Gasho 中输入内容，也可以在官方应用中操作。
clone-launch-no-server = 没有可启动会话的工作服务器。需要一台已连接、且能为会话创建终端的工作服务器（请查看 gasho-daemon doctor 中关于终端的一项）。
clone-launch-server = 工作服务器
clone-launch-name = 名称（可选）
clone-launch-name-claude = 名称（可选，会显示在官方应用中）
clone-launch-name-by-codex = 留空则由 Codex 命名
clone-launch-name-by-message = 留空则使用第一条消息
clone-launch-name-example = 例如：Bobert 调研
clone-launch-agent = 智能体
clone-launch-account-default = { $name }（默认）
clone-launch-other-folder = 输入其他文件夹…
clone-launch-folder-example = /home/rg/repos/…（绝对路径）
clone-launch-folders-note = 列表中显示 Claude Code 信任的文件夹及其父文件夹。如果 Claude Code 尚未信任某个文件夹，在其中启动会话前会先询问你是否信任。
clone-launch-folders-note-old = 列表中显示 Claude Code 已信任的文件夹。要使用其他文件夹，请先在终端中进入该文件夹，启动一次 claude 并选择信任。
clone-launch-start = 启动
clone-launch-starting = 正在启动…（最多 30 秒）
clone-launch-started = 会话已启动。
clone-launch-open = 打开会话

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = 将 { $server } 上的 gasho-daemon 更新到 0.10.0 或更高版本后，即可创建文件夹和克隆仓库。
clone-launch-new-folder = 新建文件夹
clone-launch-from-github = 从 GitHub 克隆
clone-launch-new-folder-name = 要在所选文件夹中创建的文件夹名称
clone-launch-make = 创建
clone-launch-making = 正在创建…
clone-launch-made = 已创建并选中该文件夹
clone-launch-not-made = 无法创建文件夹。
clone-launch-repo = 仓库（owner/name 或 GitHub URL）
clone-launch-repo-example = 例如：owner/repo
clone-launch-clone-name = 文件夹名称（可选，留空则使用仓库名称）
clone-launch-clone-name-empty = 请输入克隆目标文件夹的名称。
clone-launch-clone-note = 使用 { $server } 上的 GitHub CLI 运行 { $command }。需要先登录 gh。较大的仓库需要几分钟。
clone-launch-clone = 克隆
clone-launch-cloning = 正在克隆…
clone-launch-cloned = 已克隆 { $repo }
clone-launch-pick-made = 使用此文件夹

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code 尚未信任此文件夹
clone-trust-note = 信任后，Claude Code 可以读写此文件夹中的文件并运行命令，也会使用文件夹中的设置（例如 .claude/settings.json 中的权限和 hooks）。请只信任自己创建的内容和你熟悉的仓库。Claude Code 会记住你的选择，以后不再询问。
clone-trust-warnings = 来自 Claude Code 的警告
clone-trust-mcp = 即使文件夹的 .mcp.json 中有 MCP 服务器，Gasho 也不会启用它们（启动会话时会将其关闭）。
clone-trust-start = 信任并启动

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = 请输入文件夹名称。
clone-folder-name-spaces = 文件夹名称的开头和结尾不能有空格。
clone-folder-name-reserved = 不能使用此名称。
clone-folder-name-slash = 文件夹名称不能包含 /。
clone-folder-name-control = 文件夹名称不能包含换行符或控制字符。
clone-folder-name-dash = 名称不能以“-”开头。
clone-folder-name-long = 文件夹名称过长。
clone-repo-empty = 请输入要克隆的仓库。
clone-repo-long = 仓库名称或 URL 过长。
clone-repo-form = 请输入“owner/name”或仓库的 GitHub URL。
clone-parent-empty = 请输入克隆目标文件夹。
clone-parent-not-absolute = 请输入克隆目标文件夹的绝对路径。

## The clone dialog: its box, and the steps under its list

clone-search-repo = 要克隆的仓库（owner/name 或 URL）
clone-search-place = 查找文件夹，或输入以 / 开头的路径
clone-search-name = 文件夹名称
clone-step-repo = 仓库
clone-step-place = 位置
clone-step-name = 名称
clone-step-clone = 克隆
clone-status-cloning = 正在克隆
clone-status-registering = 正在添加到侧边栏
clone-status-done = 已完成
clone-status-not-registered = 添加失败

## Its list where no working server can clone

clone-no-server = 没有可执行克隆的工作服务器
clone-no-server-note = 需要一台已连接、且 gasho-daemon 为 0.10.0 或更高版本的工作服务器。
clone-servers = 工作服务器
clone-server-old = gasho-daemon 版本低于 0.10.0

## Its list of the repositories

clone-repos-mine = 你的 GitHub 仓库
clone-repos-loading = 正在加载
clone-repos-matching = 匹配的仓库
clone-repos-no-match = 没有匹配的仓库。输入 owner/name 或 URL 可直接克隆。
clone-repos-failed = 无法获取你的仓库
clone-repos-failed-hint = 输入 owner/name 或 URL 可直接克隆。
clone-repo-typed = 按输入的内容克隆

## Its list of the folders to clone into

clone-place-typed = 你输入的文件夹
clone-place-repos = 包含 { $count } 个已添加的仓库
clone-place-holder = 包含 { $count } 个受信任的文件夹
clone-place-trusted = 受 Claude Code 信任
clone-place-no-match = 没有匹配的文件夹。输入以 / 开头的路径，即可克隆到该文件夹。
clone-place-server-offline = 已离线，暂时无法克隆
clone-place-server-old = 暂时无法克隆：gasho-daemon 版本低于 0.10.0

## Its folder's name

clone-name-at = 克隆到
clone-name-does = 将 { $repo } 克隆到 { $server }
clone-name-taken = 此文件夹已存在。请使用其他名称。
clone-name-server-offline = { $server } 已离线，暂时无法克隆。请选择其他位置。
clone-name-server-old = { $server } 上的 gasho-daemon 版本低于 0.10.0，暂时无法克隆。请选择其他位置。

## The clone as it goes, and how it ended

clone-stage-register = 添加到侧边栏
clone-stage-wait = 较大的仓库最多可能需要 10 分钟。完成之前无法关闭此窗口。
clone-done-start = 在此启动会话
clone-failed = 克隆失败
clone-failed-unknown = 克隆失败。
clone-failed-again = 选择其他仓库
clone-not-registered = 已克隆，但添加失败
clone-not-registered-unknown = 原因未知。
clone-not-registered-again = 重新添加

## The clone whose end is not known: the connection was lost

clone-lost-cloning = 可能尚未克隆完成
clone-lost-cloning-hub = 克隆期间与 Gasho 服务器的连接断开了。克隆可能仍在工作服务器上进行。
clone-lost-cloning-server = 克隆期间工作服务器与 Gasho 服务器的连接断开了。克隆可能仍在该工作服务器上进行。
clone-lost-cloning-hint = 克隆完成后，此文件夹就会出现。{ $register }
clone-lost-cloning-server-hint = 克隆完成后，此文件夹就会出现。请等工作服务器重新连接。{ $register }
clone-lost-registering = 已克隆，但可能尚未添加
clone-lost-registering-hub = 添加期间与 Gasho 服务器的连接断开了。
clone-lost-registering-server = 添加期间工作服务器与 Gasho 服务器的连接断开了。
clone-lost-registering-hint = 侧边栏列表中没有显示？{ $register }
clone-lost-registering-server-hint = 工作服务器重新连接后，侧边栏列表中仍没有显示？{ $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = 已创建文件夹：{ $path }
clone-left-folder-not-made = 无法创建文件夹：{ $why }
clone-left-cloned = 已克隆到：{ $path }
clone-left-not-cloned = 克隆失败：{ $why }
clone-left-needs-trust = Claude Code 正在询问你是否信任此文件夹。请再次启动会话并作答。

## The panel that adds a repository, beside the worktrees' title

clone-add = 添加仓库
clone-add-search = 搜索，或输入以 / 开头的路径
clone-add-from-github = 从 GitHub 克隆…
clone-add-offered = 可添加的仓库
clone-add-typed = 你输入的文件夹
clone-add-unreadable = 无法读取的仓库
clone-add-unregister = 移除
clone-add-done = 已添加
clone-add-start = 启动会话
clone-add-registered = 此前已添加
clone-add-failed = 添加失败。
clone-add-refused = 添加 { $name }：{ $why }

## What the panel says in place of repositories

clone-add-no-server = 没有工作服务器。
clone-add-none-connected = 没有已连接的工作服务器。
clone-add-server-offline = { $server } 已离线。连接后即可添加仓库。
clone-add-server-old = { $server } 上的 gasho-daemon 版本过旧，无法添加仓库。请更新 gasho-daemon。
clone-add-offers-old = { $server } 上的 gasho-daemon 版本过旧，无法提供仓库建议。更新 gasho-daemon 后即可看到建议。
clone-add-no-match =
    没有匹配的仓库。
    输入以 / 开头的路径，可添加未列出的文件夹。
clone-add-none-trusted =
    Claude Code 信任的文件夹中没有 Git 仓库。
    输入以 / 开头的路径，可添加其他文件夹。
clone-add-all-registered =
    找到的仓库都已添加。
    输入以 / 开头的路径，可添加其他文件夹。

## The sidebar's list while it is empty

clone-add-none-yet = 还没有仓库。
clone-add-none-shown = 没有可显示的仓库。
