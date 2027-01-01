# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = 首页
sidebar-devices = 设备
sidebar-devices-update = 更新
sidebar-plugins = 插件
sidebar-automations = 自动化
sidebar-more = 更多工具
sidebar-more-plugin = { $name } 插件
sidebar-more-settings = 自定义侧边栏
sidebar-settings = 设置
sidebar-accounts = 账号
sidebar-accounts-login = 需登录
sidebar-mark-updates = 有 { $count } 个更新
sidebar-mark-notices = 有 { $count } 条通知
sidebar-mark-update = 有可用更新
sidebar-reconnecting = 正在重新连接…

## The Reactions

sidebar-reactions-none = 还没有 Reaction
sidebar-reactions-unfold = 展开
sidebar-reactions-fold = 收起
sidebar-reactions-by-run = 按最近运行排序
sidebar-reactions-not-run = 尚未运行

## The list of worktrees

sidebar-worktrees = worktree
sidebar-worktrees-of = worktree · { $repos }
sidebar-clone = 克隆仓库
sidebar-order-reset = 恢复为最近使用的顺序
sidebar-list-not-started = 尚未启动
sidebar-list-not-shown = 无法显示 { $plugin } 的列表，因此改为显示 worktree（原因见该插件的页面）。
sidebar-list-trouble = 侧边栏中的会话列表：{ $why }
sidebar-worktree-deleting = 正在删除
sidebar-worktree-waiting = 待确认
sidebar-worktree-unfold = 展开
sidebar-worktree-fold = 收起
sidebar-worktree-branch = 分支 { $branch }
sidebar-worktree-folder = 文件夹 { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = 按仓库筛选
sidebar-filter-grouping = 分组方式
sidebar-filter-flat = 不分组
sidebar-filter-by-repo = 仓库
sidebar-filter-by-status = 工作中或空闲
sidebar-filter-by-hand = 自定义状态
sidebar-filter-view = 显示
sidebar-filter-nest = 嵌套显示 worktree
sidebar-filter-manage = 添加或移除仓库…
sidebar-filter-button = 筛选和分组
sidebar-filter-button-on = 筛选和分组（{ $states }）
sidebar-filter-on-repos = 筛选：{ $repos }
sidebar-filter-on-grouping = 分组方式：{ $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = 等待确认
sidebar-group-waiting-tip = 其中有会话正在等你答复权限请求、回答问题或批准计划的 worktree
sidebar-group-busy = 工作中
sidebar-group-busy-tip = 包含 Claude 正在工作的会话的 worktree
sidebar-group-idle = 空闲
sidebar-group-idle-tip = Claude 正在等待你下一条提示词的 worktree
sidebar-group-offline-tip = 有会话，但所在工作服务器未连接的 worktree
sidebar-group-none = 无会话
sidebar-group-none-tip = 没有会话的 worktree（会话已结束的，以及已添加仓库中的，也包括工作服务器未连接的）
sidebar-group-other = 其他
sidebar-group-outside = 仓库之外
sidebar-group-outside-tip = { $machine } · 仓库之外的文件夹
sidebar-group-folder-unknown = 未知文件夹
sidebar-group-waiting-count = { $count } 个待确认

## Starting a session from a heading

sidebar-launch-in = 在 { $group } 中启动新会话
sidebar-launch-with-agent = 选择智能体并启动
sidebar-launch-with-account = 选择智能体和账号并启动
sidebar-launch-failed = 无法启动会话。

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = 正在恢复
sidebar-state-waiting = 待确认
sidebar-state-failed = 错误
sidebar-failed-tip-reason = { $name }：{ $reason }
sidebar-failed-tip-more = 另有 { $count } 个

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = 请输入名称。
sidebar-name-too-long = 名称最多 { $count } 个字符。
sidebar-name-control = 名称不能包含换行符或控制字符。
sidebar-delete-outside = 无法从 Gasho 中删除 Git 仓库之外的文件夹。
sidebar-delete-main = 无法删除仓库的主 worktree（即仓库文件夹本身）。
sidebar-delete-outdated = { $machine } 上的 gasho-daemon 版本过旧，无法删除 worktree。请更新 gasho-daemon。
sidebar-remove-outdated = { $machine } 上的 gasho-daemon 版本过旧，无法移除仓库。请更新 gasho-daemon。
sidebar-remove-not-added = 此仓库尚未添加到 { $machine }。
