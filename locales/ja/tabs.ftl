# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = Gasho の外で { $count } 件の会話が開いています
tabs-outside-move = Gasho に移す

## The tabs

tabs-header-hide = ヘッダーを隠す
tabs-header-show = ヘッダーを表示
tabs-launch = この worktree で新しいセッションを起動
# On a tab's ×. The … is for the question asked first.
tabs-delete-asks = 削除…
# On a tab: the session, and the account it runs with.
tabs-session-of-account = { $session }（{ $account }）
tabs-account = アカウント：{ $account }
tabs-background = バックグラウンドで { $count } 件実行中
tabs-order-not-saved = タブの並びを保存できませんでした。{ $error }
tabs-not-pinned = タブを固定できませんでした。
tabs-not-unpinned = タブの固定を解除できませんでした。
# The one tab of the sessions a Reaction started.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = 過去の会話を開き直す
tabs-history = 過去の会話
# { $agent }: Claude Code, Codex….
tabs-history-agent-account = { $agent } のアカウント
# Among the accounts to open them with: the one each conversation ran with.
tabs-history-own-account = 会話のときのアカウント
tabs-history-loading = 読み込んでいます…
tabs-history-untitled = （題のない会話）
tabs-history-empty = 開いていない過去の会話はありません。
# The button under what is told of a conversation opened again: opens its session.
tabs-history-open = 開く

## The header

# Back to the home.
tabs-home = ホーム
tabs-session-account = このセッションのアカウント（既定でないもの）
# { $model }: the model asked for through an API key.
tabs-session-api = このセッションの API 接続（{ $model }）
# Of a session whose account is not the default, after where it is.
tabs-header-account = アカウント：{ $account }
tabs-files = ファイル
tabs-files-tip = このセッションのフォルダーのファイルを開く
# { $ago }: how long ago, such as 3 hours ago.
tabs-last-active = 最終更新 { $ago }
# { $cost }: in US dollars, such as 1.25.
tabs-cost = 費用 ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = 複数のリポジトリ…
tabs-repos-tip = リポジトリを選んで GitHub で開く
# Over the list of them.
tabs-repos-count = リポジトリ（{ $count }）
tabs-repo-on-github = GitHub で開く
tabs-repo-without-github = GitHub なし
tabs-repo-without-github-tip = GitHub のリモート（origin）がありません
tabs-branches = ブランチ…
tabs-branches-tip = ブランチグラフを開き、リポジトリを切り替えて見る
tabs-branch-tip = ブランチグラフを開く
tabs-branch-on-github = GitHub で開く

## The header as an island over the conversation

# The button that has the plugins' buttons where there is no room for them.
tabs-island-more = プラグインのパネル
tabs-island-close = ヘッダーをたたむ
