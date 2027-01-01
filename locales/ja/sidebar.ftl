# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = ホーム
sidebar-devices = 端末
# Beside 端末: a gasho-daemon or the Gasho server can be updated.
sidebar-devices-update = 更新
sidebar-plugins = プラグイン
sidebar-automations = 自動処理
sidebar-more = その他のツール
# { $name }: the plugin a row above it is of.
sidebar-more-plugin = { $name } プラグイン
sidebar-more-settings = サイドバーの項目を設定する
sidebar-settings = 設定
sidebar-accounts = アカウント
# Beside アカウント: an account has to be logged in to again.
sidebar-accounts-login = 要ログイン
# What the mark on an item tells while the items show as icons alone, after the item's name.
sidebar-mark-updates = 更新が { $count } 件あります
sidebar-mark-notices = 知らせが { $count } 件あります
sidebar-mark-update = 更新があります
# At the top of a narrow window, while the Gasho server is not connected.
sidebar-reconnecting = 再接続中…

## The Reactions

sidebar-reactions-none = Reaction はまだありません
sidebar-reactions-unfold = 開く
sidebar-reactions-fold = 畳む
# The title of those left out of the row, the one that ran last first.
sidebar-reactions-by-run = 動いた順
# In place of when a Reaction ran last.
sidebar-reactions-not-run = まだ動いていません

## The list of worktrees

sidebar-worktrees = worktree
# { $repos }: the repositories the list is narrowed to, with common-comma between.
sidebar-worktrees-of = worktree · { $repos }
# The buttons at the title's right, under the pointer.
sidebar-clone = リポジトリを clone
sidebar-order-reset = 最後に使った順に戻す
# The list of the sessions a plugin makes in the sidebar, where it cannot be shown. { $why }: why, such as the first of them.
sidebar-list-not-started = まだ起動していません
sidebar-list-not-shown = { $plugin } の一覧を出せないので、worktree を並べています（理由はプラグインの画面に）。
sidebar-list-trouble = サイドバーのセッションの一覧：{ $why }
# At a worktree's right, in little room: it is being deleted, or a session in it waits for the person.
sidebar-worktree-deleting = 削除中
sidebar-worktree-waiting = 確認
# The mark that shows the worktrees nested under one, or hides them.
sidebar-worktree-unfold = 開く
sidebar-worktree-fold = 畳む
# What a worktree with a name of its own is: its branch, or its folder.
sidebar-worktree-branch = ブランチ { $branch }
sidebar-worktree-folder = フォルダー { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = リポジトリで絞り込む
sidebar-filter-grouping = 分け方
sidebar-filter-flat = 分けない
sidebar-filter-by-repo = リポジトリごと
sidebar-filter-by-status = 作業中・待機中
# Under headings the person makes, each worktree put there by hand.
sidebar-filter-by-hand = 手で決めた状態
sidebar-filter-view = 表示
sidebar-filter-nest = worktree を入れ子にする
sidebar-filter-manage = リポジトリを登録・解除…
# The button that opens it, under the pointer; { $states } is the two after it, with common-comma between.
sidebar-filter-button = 絞り込みと分け方
sidebar-filter-button-on = 絞り込みと分け方（{ $states }）
# { $repos }: the repositories the list is narrowed to, with common-comma between.
sidebar-filter-on-repos = 絞り込み：{ $repos }
# { $grouping }: such as sidebar-filter-by-repo.
sidebar-filter-on-grouping = 分け方：{ $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = 確認待ち
sidebar-group-waiting-tip = 権限の確認、質問への回答、計画の承認を待っているセッションのある worktree
sidebar-group-busy = 作業中
sidebar-group-busy-tip = Claude が作業しているセッションのある worktree
sidebar-group-idle = 待機中
sidebar-group-idle-tip = Claude が次の指示を待っている worktree
sidebar-group-offline-tip = working server がつながっていない、セッションのある worktree
sidebar-group-none = セッションなし
sidebar-group-none-tip = セッションの無い worktree（セッションが終わったものと、登録したリポジトリのもの。working server がつながっていないものも入る）
sidebar-group-other = その他
sidebar-group-outside = リポジトリの外
sidebar-group-outside-tip = { $machine } · リポジトリの外のフォルダー
# Beside a repository's name, where another has the same and the folder of this one is not known.
sidebar-group-folder-unknown = フォルダー不明
# At a folded heading's right: how many of its worktrees wait for the person.
sidebar-group-waiting-count = 確認 { $count }

## Starting a session from a heading

# { $group }: the heading, such as a repository's name.
sidebar-launch-in = { $group } で新しいセッションを起動
sidebar-launch-with-agent = エージェントを選んで起動
sidebar-launch-with-account = エージェントとアカウントを選んで起動
sidebar-launch-failed = 起動できませんでした。

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = 再開中
sidebar-state-waiting = 確認待ち
sidebar-state-failed = エラー
sidebar-failed-tip-reason = { $name }：{ $reason }
sidebar-failed-tip-more = ほか { $count } 件

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = 名前を入れてください。
sidebar-name-too-long = 名前は{ $count }文字までです。
sidebar-name-control = 名前に改行や制御文字は使えません。
sidebar-delete-outside = git のリポジトリの外のフォルダーは、Gasho からは削除できません。
sidebar-delete-main = リポジトリの main の worktree（リポジトリのフォルダーそのもの）は削除できません。
sidebar-delete-outdated = { $machine } の gasho-daemon は古いため、worktree を削除できません。gasho-daemon を更新してください。
sidebar-remove-outdated = { $machine } の gasho-daemon は古いため、リポジトリの登録を外せません。gasho-daemon を更新してください。
sidebar-remove-not-added = { $machine } に登録していないリポジトリです。
