# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

# { $name }: a working server.
dialogs-daemon-too-old = { $name } の gasho-daemon を 0.9.0 以上に更新すると使えます。
# Beside a working server's name, as common-folder is beside a folder.
dialogs-working-server = working server
# Beside a worktree's name, or in dialogs-repo-unregister-staying.
dialogs-sessions = セッション { $count } 件
# The button of a dialog that renames, and the same while it does.
dialogs-rename-run = 変更する
dialogs-renaming = 変更しています…
# Before a colon and why, as dialogs-not-deleted and dialogs-end-outside-failed.
dialogs-not-renamed = 名前を変えられませんでした
dialogs-not-deleted = 削除できませんでした
# At the top of the window: the session or the worktree { $name } was not deleted, for { $error }, a sentence.
dialogs-not-removed = 「{ $name }」：{ $error }
dialogs-session-gone = セッションが見つかりません

## Registering repositories

dialogs-repos-title = リポジトリの登録
dialogs-repos-note = 登録したリポジトリの worktree は、Gasho の会話が無くてもサイドバーに出ます。working server ごとに登録します。
dialogs-repos-no-server = working server がありません。
dialogs-repos-old = この working server の gasho-daemon は古いため、リポジトリを登録できません。gasho-daemon を更新してください。
dialogs-repos-offline = つながると、登録したリポジトリがここに出ます。
dialogs-repos-none = 登録したリポジトリはありません。
# Beside a repository.
dialogs-repos-worktrees = worktree { $count }
# Takes a repository off the list; its folder stays.
dialogs-repos-unregister = 解除
dialogs-repos-unregistering = 解除しています…
dialogs-repos-not-unregistered = 解除できませんでした。
dialogs-repos-offered = 登録するリポジトリ
dialogs-repos-search = リポジトリの名前やパスで絞り込む
dialogs-repos-no-match = 一致するリポジトリはありません。
dialogs-repos-offers-old = この working server の gasho-daemon は古いため、リポジトリの候補を出せません。gasho-daemon を更新すると候補が出ます。
dialogs-repos-none-trusted = Claude Code が信頼しているフォルダーに、git のリポジトリはありません。
dialogs-repos-all-registered = Claude Code が信頼しているフォルダーのリポジトリは、すべて登録してあります。
# Over the field of the folder's path.
dialogs-repos-other-folder = 一覧に無いフォルダーを登録する（worktree のフォルダーや、worktree を並べた親フォルダーなら、そのリポジトリを登録します）
dialogs-repos-register = 登録する
dialogs-repos-not-absolute = フォルダーを絶対パスで入れてください。
dialogs-repos-registered = 登録しました：{ $path }
dialogs-repos-not-registered = 登録できませんでした。

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = リポジトリの登録を外しますか？
dialogs-repo-unregister-does = { $name } を、{ $server } に登録したリポジトリから外します。フォルダーとファイルは消しません。
# { $sessions } is dialogs-sessions.
dialogs-repo-unregister-staying = セッションのある worktree { $count } 件（{ $sessions }）は、登録を外したあとも一覧に残ります。
dialogs-repo-unregister-leaving = セッションの無い worktree { $count } 件は、一覧から消えます。
dialogs-repo-unregister-run = 登録を外す
dialogs-repo-unregister-running = 外しています…
dialogs-repo-unregister-failed = 登録を外せませんでした。

## Naming a worktree, and several at once

dialogs-worktree-name-note = サイドバーで、ブランチ名の代わりにこの名前を出します。どの端末にも同じ名前が出ます。名前を消すと、ブランチ名に戻ります。
dialogs-worktree-name-clear = 名前を消す
dialogs-worktree-names-title = { $count } 件の worktree の名前を変更
dialogs-worktree-names-note = 今の名前（名前が無ければブランチ名）の中の検索文字列を、すべて置換文字列に置き換えます。
dialogs-worktree-names-search = 検索文字列
dialogs-worktree-names-replace = 置換文字列
# What a worktree is called after: its name becomes empty, and its branch shows.
dialogs-worktree-names-cleared = { $branch }（名前を消す）
dialogs-worktree-names-unchanged = 変わりません
dialogs-worktree-names-run = { $count } 件を変更する

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = worktree を削除しますか？
# What deleting it does, or deleting several, by what is in them: no session, { $count }, or { $count } of Claude Code
# alone.
dialogs-worktree-remove-does = worktree のフォルダーを削除します（git worktree remove）。
dialogs-worktree-remove-ends = 中の { $count } 件のセッションを終了し、worktree のフォルダーを削除します（git worktree remove）。
dialogs-worktree-remove-ends-claude = 中の { $count } 件のセッションの Claude Code を終了し、worktree のフォルダーを削除します（git worktree remove）。
# Right after one of the three above.
dialogs-worktree-remove-stops = 作業中のセッションは、作業が途中で止まります。
dialogs-worktree-remove-kept = 会話の記録は { $server } に残ります。
dialogs-worktree-remove-branch = ローカルのブランチ { $branch } も消す
dialogs-worktree-remove-forced = 変更を捨てて削除
# In place of the branch's name.
dialogs-worktree-no-branch = （なし）
# One of these two, or both listed, are the { $changes } of dialogs-worktree-kept and dialogs-bulk-remove-has.
dialogs-changes-uncommitted = 未コミットの変更 { $count } 件
dialogs-changes-unpushed = push していない commit { $count } 件
dialogs-worktree-kept = { $changes }があるため、削除していません。削除すると、これらは失われます。
# Why it cannot be deleted now, as dialogs-worktree-server-gone.
dialogs-worktree-removing = 削除しています。
dialogs-worktree-server-gone = working server が一覧から外れました。
dialogs-bulk-remove-title = { $count } 件の worktree を削除しますか？
dialogs-bulk-remove-kept = 会話の記録は、それぞれの working server に残ります。
dialogs-bulk-remove-left-out = 削除しない worktree
dialogs-bulk-remove-branches = それぞれのローカルのブランチも消す
# Under a worktree that was not deleted.
dialogs-bulk-remove-has = { $changes }があります
dialogs-bulk-remove-with-changes = { $count } 件の worktree は、未コミットの変更か push していない commit があるため、削除していません。削除すると、これらは失われます。
# Beside a worktree's name.
dialogs-bulk-remove-done = 削除しました
dialogs-bulk-remove-run = { $count } 件を削除する
dialogs-bulk-remove-running = 削除しています…（{ $done }/{ $of }）

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = この worktree の会話を Gasho に移しますか？
dialogs-end-outside-note = Gasho の外（Orca や端末）で開いている次の会話の Claude Code を終了します。
dialogs-end-outside-working = Gasho の外（Orca や端末）で開いている次の会話の Claude Code を終了します。作業中の会話は、作業が途中で止まります。
dialogs-end-outside-kept = 会話の記録は { $server } に残ります。タブの左の過去の会話から、続けたい会話を Gasho で開き直せます。
dialogs-end-outside-run = 終了する
dialogs-end-outside-running = 終了しています…
dialogs-end-outside-failed = 終了できませんでした
dialogs-end-outside-changed = 対象の会話や作業状態が変わりました。一覧を確認してから、もう一度「終了する」を押してください。
dialogs-end-outside-none-left = 終了できる外部セッションはもうありません。
dialogs-end-outside-no-server = 対象の working server が見つかりません。
dialogs-end-outside-offline = 対象の working server がオフラインです。
dialogs-end-outside-old = この working server では外部セッションの終了に対応していません。

## Forking a session

dialogs-fork-title = フォーク
dialogs-fork-note = 会話をここまで引き継いだ新しいセッションを、同じフォルダーで起動します。元のセッションは、そのまま続けられます。
dialogs-fork-name = 新しいセッションの名前（公式アプリにもこの名前で出ます）
dialogs-fork-name-codex = 新しいセッションの名前（Codex にもこの名前で出ます）
# The name a fork of the session { $name } gets unless another is typed, kept with the session.
dialogs-fork-name-of = { $name } のフォーク
dialogs-fork-name-empty = 名前を入れてください。
dialogs-fork-name-long = 名前は60文字までです。
dialogs-fork-name-control = 名前に改行や制御文字は使えません。
# { $name }: an account.
dialogs-fork-account-own = { $name }（元のセッションと同じ）
dialogs-fork-run = フォークする
dialogs-fork-running = 起動しています…
dialogs-fork-failed = フォークできませんでした。
dialogs-fork-opened = フォークしたセッションを開きました。

## Renaming a session

dialogs-session-rename-claude = Gasho と公式アプリでの名前を変えます。Claude Code には /rename で伝えます（作業中なら、作業が終わってから）。
dialogs-session-rename-codex = Gasho と Codex での名前を変えます。
dialogs-session-rename-antigravity = Gasho での名前を変えます。Antigravity の会話の題名は、そのまま残ります。
dialogs-session-rename-qwen = Gasho での名前を変えます。Qwen Code の会話の題名は、そのまま残ります。
dialogs-session-renamed = 名前を変えました。
dialogs-session-not-renamed = 名前を変えられませんでした。

## Deleting a session

dialogs-session-remove-title = セッションを削除しますか？
dialogs-session-remove-does = 「{ $name }」を Gasho の一覧から外します。
dialogs-session-remove-does-claude = 「{ $name }」の Claude Code を終了し、Gasho の一覧から外します。
# This and the next come right after one of the two above.
dialogs-session-remove-stops = 作業の途中で止まります。
dialogs-session-remove-unsent = 送信待ちの { $count } 件は送りません。
dialogs-session-remove-kept = 会話の記録は { $server } に残ります。タブの左の過去の会話から開き直せます。
dialogs-session-remove-kept-terminal = 会話の記録は { $server } に残ります。端末で { $command } を使うと開き直せます。
dialogs-session-remove-kept-codex = 会話は Codex に残り、{ $server } の codex resume で開けます。
dialogs-session-remove-kept-agent = 会話は { $server } の { $agent } に残ります。タブの左の過去の会話から開き直せます（送った画像は戻りません）。

## The menus a right click opens

dialogs-menu-rename = 名前を変更…
dialogs-menu-delete = 削除…
# Takes a repository off the list; its folder stays. The next names it, in the menu of its worktree.
dialogs-menu-unregister = 登録を外す…
dialogs-menu-unregister-named = { $name } の登録を外す…
dialogs-menu-worktrees = 選んだ { $count } 件の worktree
dialogs-menu-worktrees-kept = 選んだ worktree は、どれも削除できません。
dialogs-menu-fork = フォーク…
dialogs-menu-pin = タブを固定
dialogs-menu-unpin = 固定を解除
# Over the kinds of accounts to add.
dialogs-menu-account-add = { $server } に追加
dialogs-menu-account-add-old = gasho-daemon を更新すると使えます
# { $provider }: a kind of accounts, such as Codex.
dialogs-menu-account-default = { $provider } の既定にする
# Checked while the account is in the Cyber Verification Program.
dialogs-menu-account-cvp = CVP が有効
dialogs-menu-account-cvp-note = Opus・Sonnet・Mythos のセッションのモデル名に「CVP」と出す
# Of an API connection.
dialogs-menu-account-remove = 消す…
dialogs-menu-account-logout = ログアウト…

## Before a button of a plugin's view does what it does

# The title and the button, for one that has no text of its own.
dialogs-plugin-button-title = 確かめる
dialogs-plugin-button-yes = 続ける
