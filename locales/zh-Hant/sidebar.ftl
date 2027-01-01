# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = 首頁
sidebar-devices = 裝置
sidebar-devices-update = 可更新
sidebar-plugins = 外掛程式
sidebar-automations = 自動化
sidebar-more = 更多工具
sidebar-more-plugin = { $name } 外掛程式
sidebar-more-settings = 自訂側邊欄
sidebar-settings = 設定
sidebar-accounts = 帳號
sidebar-accounts-login = 需要登入
sidebar-mark-updates = 有 { $count } 項更新
sidebar-mark-notices = 有 { $count } 則通知
sidebar-mark-update = 有可用的更新
sidebar-reconnecting = 重新連線中…

## The Reactions

sidebar-reactions-none = 還沒有 Reaction
sidebar-reactions-unfold = 展開
sidebar-reactions-fold = 收合
sidebar-reactions-by-run = 最近執行的在前
sidebar-reactions-not-run = 尚未執行過

## The list of worktrees

sidebar-worktrees = worktree
sidebar-worktrees-of = worktree · { $repos }
sidebar-clone = Clone 存放庫
sidebar-order-reset = 恢復為最近使用的順序
sidebar-list-not-started = 尚未啟動
sidebar-list-not-shown = 無法顯示 { $plugin } 的清單，因此改為顯示 worktree（原因請見該外掛程式的畫面）。
sidebar-list-trouble = 側邊欄中的工作階段清單：{ $why }
sidebar-worktree-deleting = 刪除中
sidebar-worktree-waiting = 待回應
sidebar-worktree-unfold = 展開
sidebar-worktree-fold = 收合
sidebar-worktree-branch = 分支 { $branch }
sidebar-worktree-folder = 資料夾 { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = 依存放庫篩選
sidebar-filter-grouping = 分組方式
sidebar-filter-flat = 不分組
sidebar-filter-by-repo = 存放庫
sidebar-filter-by-status = 工作中或閒置
sidebar-filter-by-hand = 自訂狀態
sidebar-filter-view = 顯示方式
sidebar-filter-nest = 以巢狀顯示 worktree
sidebar-filter-manage = 新增或移除存放庫…
sidebar-filter-button = 篩選和分組
sidebar-filter-button-on = 篩選和分組（{ $states }）
sidebar-filter-on-repos = 篩選：{ $repos }
sidebar-filter-on-grouping = 分組方式：{ $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = 等你回應
sidebar-group-waiting-tip = 有工作階段在等你回應權限要求、回答問題或核准計畫的 worktree
sidebar-group-busy = 工作中
sidebar-group-busy-tip = Claude 正在工作的 worktree
sidebar-group-idle = 閒置
sidebar-group-idle-tip = Claude 已可接收下一個提示詞的 worktree
sidebar-group-offline-tip = 有工作階段，但所在工作伺服器未連線的 worktree
sidebar-group-none = 沒有工作階段
sidebar-group-none-tip = 沒有工作階段的 worktree，包括工作階段已結束的、屬於你新增的存放庫的，以及工作伺服器未連線的
sidebar-group-other = 其他
sidebar-group-outside = 存放庫以外
sidebar-group-outside-tip = { $machine } · 存放庫以外的資料夾
sidebar-group-folder-unknown = 資料夾不明
sidebar-group-waiting-count = { $count } 個待回應

## Starting a session from a heading

sidebar-launch-in = 在 { $group } 啟動新的工作階段
sidebar-launch-with-agent = 選擇代理程式並啟動
sidebar-launch-with-account = 選擇代理程式和帳號並啟動
sidebar-launch-failed = 無法啟動工作階段。

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = 恢復中
sidebar-state-waiting = 等你回應
sidebar-state-failed = 錯誤
sidebar-failed-tip-reason = { $name }：{ $reason }
sidebar-failed-tip-more = 還有 { $count } 個

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = 請輸入名稱。
sidebar-name-too-long = 名稱最多 { $count } 個字元。
sidebar-name-control = 名稱不能包含換行或控制字元。
sidebar-delete-outside = 無法從 Gasho 刪除 Git 存放庫以外的資料夾。
sidebar-delete-main = 無法刪除存放庫的主要 worktree（也就是存放庫的資料夾本身）。
sidebar-delete-outdated = { $machine } 的 gasho-daemon 版本過舊，無法刪除 worktree。請更新 gasho-daemon。
sidebar-remove-outdated = { $machine } 的 gasho-daemon 版本過舊，無法移除存放庫。請更新 gasho-daemon。
sidebar-remove-not-added = 這個存放庫尚未新增到 { $machine }。
