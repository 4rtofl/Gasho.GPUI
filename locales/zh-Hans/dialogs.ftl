# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = 将 { $name } 上的 gasho-daemon 更新到 0.9.0 或更高版本后即可使用。
dialogs-working-server = 工作服务器
dialogs-sessions = { $count } 个会话
dialogs-rename-run = 重命名
dialogs-renaming = 正在重命名…
dialogs-not-renamed = 重命名失败
dialogs-not-deleted = 删除失败
dialogs-not-removed = “{ $name }”：{ $error }
dialogs-session-gone = 找不到会话

## Registering repositories

dialogs-repos-title = 添加或移除仓库
dialogs-repos-note = 已添加仓库的 worktree，即使在 Gasho 中没有对话，也会显示在侧边栏中。仓库需在每台工作服务器上分别添加。
dialogs-repos-no-server = 没有工作服务器。
dialogs-repos-old = 此工作服务器上的 gasho-daemon 版本过旧，无法添加仓库。请更新 gasho-daemon。
dialogs-repos-offline = 连接后，已添加的仓库会显示在这里。
dialogs-repos-none = 还没有添加仓库。
dialogs-repos-worktrees = { $count } 个 worktree
dialogs-repos-unregister = 移除
dialogs-repos-unregistering = 正在移除…
dialogs-repos-not-unregistered = 移除失败。
dialogs-repos-offered = 可添加的仓库
dialogs-repos-search = 按仓库名称或路径筛选
dialogs-repos-no-match = 没有匹配的仓库。
dialogs-repos-offers-old = 此工作服务器上的 gasho-daemon 版本过旧，无法提供仓库建议。更新 gasho-daemon 后即可看到建议。
dialogs-repos-none-trusted = Claude Code 信任的文件夹中没有 Git 仓库。
dialogs-repos-all-registered = Claude Code 信任的文件夹中的仓库都已添加。
dialogs-repos-other-folder = 添加未列出的文件夹（如果是 worktree 或存放多个 worktree 的文件夹，则添加其所属的仓库）
dialogs-repos-register = 添加
dialogs-repos-not-absolute = 请输入文件夹的绝对路径。
dialogs-repos-registered = 已添加 { $path }
dialogs-repos-not-registered = 添加失败。

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = 要移除此仓库吗？
dialogs-repo-unregister-does = 将 { $name } 从 { $server } 上已添加的仓库中移除。其文件夹和文件不会被删除。
dialogs-repo-unregister-staying = 移除后，{ $count } 个有会话的 worktree（{ $sessions }）仍会保留在列表中。
dialogs-repo-unregister-leaving = { $count } 个没有会话的 worktree 将从列表中消失。
dialogs-repo-unregister-run = 移除
dialogs-repo-unregister-running = 正在移除…
dialogs-repo-unregister-failed = 无法移除仓库。

## Naming a worktree, and several at once

dialogs-worktree-name-note = 侧边栏会显示此名称而不是分支名，所有设备上都相同。清除名称后将恢复显示分支名。
dialogs-worktree-name-clear = 清除名称
dialogs-worktree-names-title = 重命名 { $count } 个 worktree
dialogs-worktree-names-note = 将当前名称（没有名称时为分支名）中的查找内容全部替换。
dialogs-worktree-names-search = 查找
dialogs-worktree-names-replace = 替换为
dialogs-worktree-names-cleared = { $branch }（清除名称）
dialogs-worktree-names-unchanged = 无变化
dialogs-worktree-names-run = 重命名 { $count } 个

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = 要删除此 worktree 吗？
dialogs-worktree-remove-does = 将删除 worktree 的文件夹（git worktree remove）。
dialogs-worktree-remove-ends = 将结束其中的 { $count } 个会话，并删除 worktree 的文件夹（git worktree remove）。
dialogs-worktree-remove-ends-claude = 将退出其中 { $count } 个会话的 Claude Code，并删除 worktree 的文件夹（git worktree remove）。
dialogs-worktree-remove-stops = 仍在工作的会话会中途停止。
dialogs-worktree-remove-kept = 对话会保留在 { $server } 上。
dialogs-worktree-remove-branch = 同时删除本地分支 { $branch }
dialogs-worktree-remove-forced = 放弃更改并删除
dialogs-worktree-no-branch = （无）
dialogs-changes-uncommitted = { $count } 处未提交的更改
dialogs-changes-unpushed = { $count } 个未推送的提交
dialogs-worktree-kept = 因为有 { $changes }，所以未删除。如果删除，这些内容将会丢失。
dialogs-worktree-removing = 正在删除。
dialogs-worktree-server-gone = 其工作服务器已不在列表中。
dialogs-bulk-remove-title = 要删除 { $count } 个 worktree 吗？
dialogs-bulk-remove-kept = 对话会保留在各自的工作服务器上。
dialogs-bulk-remove-left-out = 不会删除的 worktree
dialogs-bulk-remove-branches = 同时删除各自的本地分支
dialogs-bulk-remove-has = 有 { $changes }
dialogs-bulk-remove-with-changes = { $count } 个 worktree 有未提交的更改或未推送的提交，因此未删除。如果删除，这些内容将会丢失。
dialogs-bulk-remove-done = 已删除
dialogs-bulk-remove-run = 删除 { $count } 个 worktree
dialogs-bulk-remove-running = 正在删除…（{ $done }/{ $of }）

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = 要将此 worktree 的对话移到 Gasho 吗？
dialogs-end-outside-note = 以下对话是在 Gasho 之外（Orca 或终端）打开的，将退出其中的 Claude Code。
dialogs-end-outside-working = 以下对话是在 Gasho 之外（Orca 或终端）打开的，将退出其中的 Claude Code。仍在工作的对话会中途停止。
dialogs-end-outside-kept = 对话会保留在 { $server } 上。你可以通过标签页左侧的历史对话，在 Gasho 中重新打开要继续的对话。
dialogs-end-outside-run = 退出 Claude Code
dialogs-end-outside-running = 正在退出…
dialogs-end-outside-failed = 无法退出 Claude Code
dialogs-end-outside-changed = 对话或其工作状态已发生变化。请检查列表，然后再次点击“退出 Claude Code”。
dialogs-end-outside-none-left = Gasho 之外已没有可结束的会话。
dialogs-end-outside-no-server = 找不到该工作服务器。
dialogs-end-outside-offline = 该工作服务器已离线。
dialogs-end-outside-old = 此工作服务器不支持结束 Gasho 之外的会话。

## Forking a session

dialogs-fork-title = 分叉
dialogs-fork-note = 在同一文件夹中启动新会话，并沿用到目前为止的对话。原会话可以继续使用。
dialogs-fork-name = 新会话的名称（也会显示在官方应用中）
dialogs-fork-name-codex = 新会话的名称（也会显示在 Codex 中）
dialogs-fork-name-of = { $name }（分叉）
dialogs-fork-name-empty = 请输入名称。
dialogs-fork-name-long = 名称最多 60 个字符。
dialogs-fork-name-control = 名称不能包含换行符或控制字符。
dialogs-fork-account-own = { $name }（与原会话相同）
dialogs-fork-run = 分叉
dialogs-fork-running = 正在启动…
dialogs-fork-failed = 无法分叉会话。
dialogs-fork-opened = 已打开分叉的会话。

## Renaming a session

dialogs-session-rename-claude = 更改在 Gasho 和官方应用中的名称。会通过 /rename 告知 Claude Code（如果正在工作，则在完成后告知）。
dialogs-session-rename-codex = 更改在 Gasho 和 Codex 中的名称。
dialogs-session-rename-antigravity = 更改在 Gasho 中的名称。Antigravity 中的对话标题保持不变。
dialogs-session-rename-qwen = 更改在 Gasho 中的名称。Qwen Code 中的对话标题保持不变。
dialogs-session-renamed = 名称已更改。
dialogs-session-not-renamed = 无法更改名称。

## Deleting a session

dialogs-session-remove-title = 要删除此会话吗？
dialogs-session-remove-does = 将从 Gasho 的列表中移除“{ $name }”。
dialogs-session-remove-does-claude = 将退出“{ $name }”中的 Claude Code，并从 Gasho 的列表中移除该会话。
dialogs-session-remove-stops = 其工作会中途停止。
dialogs-session-remove-unsent = { $count } 条待发送的消息不会发送。
dialogs-session-remove-kept = 对话会保留在 { $server } 上。你可以从标签页左侧的历史对话中重新打开。
dialogs-session-remove-kept-terminal = 对话会保留在 { $server } 上。你可以在终端中使用 { $command } 重新打开。
dialogs-session-remove-kept-codex = 对话会保留在 Codex 中。你可以在 { $server } 上用 codex resume 打开。
dialogs-session-remove-kept-agent = 对话会保留在 { $server } 的 { $agent } 中。你可以从标签页左侧的历史对话中重新打开（不含已发送的图片）。

## The menus a right click opens

dialogs-menu-rename = 重命名…
dialogs-menu-delete = 删除…
dialogs-menu-unregister = 移除…
dialogs-menu-unregister-named = 移除 { $name }…
dialogs-menu-worktrees = 已选择 { $count } 个 worktree
dialogs-menu-worktrees-kept = 所选 worktree 都无法删除。
dialogs-menu-fork = 分叉…
dialogs-menu-pin = 固定标签页
dialogs-menu-unpin = 取消固定标签页
dialogs-menu-account-add = 添加到 { $server }
dialogs-menu-account-add-old = 更新 gasho-daemon 后即可使用
dialogs-menu-account-default = 设为 { $provider } 的默认账号
dialogs-menu-account-cvp = 启用 CVP
dialogs-menu-account-cvp-note = 在 Opus、Sonnet、Mythos 会话的模型名称旁显示“CVP”
dialogs-menu-account-remove = 移除…
dialogs-menu-account-logout = 退出登录…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = 确认
dialogs-plugin-button-yes = 继续
