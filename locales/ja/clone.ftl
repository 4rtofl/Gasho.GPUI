# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = 新しいセッションを起動する
clone-launch-note = working server でセッションを起動します。Gasho から入力できます。
# { $command }: claude --remote-control, in the font of code.
clone-launch-note-claude = working server で { $command } を起動します。Gasho から入力でき、公式アプリからも操作できます。
clone-launch-no-server = 起動できる working server がありません。接続していて、セッションの端末を作れる working server が必要です（gasho-daemon の doctor の「端末」）。
# Over the field that picks one.
clone-launch-server = working server
clone-launch-name = 名前（任意）
clone-launch-name-claude = 名前（任意。公式アプリにこの名前で出ます）
# In the empty field of the name, as the two after it.
clone-launch-name-by-codex = 空なら、Codex が付けます
clone-launch-name-by-message = 空なら、最初のメッセージから付けます
clone-launch-name-example = 例：Bobert の調査
clone-launch-agent = エージェント
# { $name }: an account.
clone-launch-account-default = { $name }（既定）
# The last of the folders to pick from.
clone-launch-other-folder = ほかのフォルダーを入力する…
clone-launch-folder-example = /home/rg/repos/…（絶対パス）
clone-launch-folders-note = 一覧には、Claude Code が信頼しているフォルダーと、その親フォルダーが出ます。Claude Code がまだ信頼していないフォルダーで起動するときは、信頼するかを先に確かめます。
clone-launch-folders-note-old = 一覧に出るのは、Claude Code がすでに信頼しているフォルダーです。ほかのフォルダーは、端末で一度 claude を起動して信頼してから使ってください。
clone-launch-start = 起動する
clone-launch-starting = 起動しています…（最大30秒）
# With a warning under it, and the next as its button.
clone-launch-started = 起動しました。
clone-launch-open = セッションを開く

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = フォルダーの作成と clone は、{ $server } の gasho-daemon を 0.10.0 以上に更新すると使えます。
clone-launch-new-folder = 新しいフォルダー
clone-launch-from-github = GitHub から clone
clone-launch-new-folder-name = 選んだフォルダーの中に作るフォルダーの名前
clone-launch-make = 作る
clone-launch-making = 作っています…
clone-launch-made = フォルダーを作って、選びました
clone-launch-not-made = フォルダーを作れませんでした。
clone-launch-repo = リポジトリ（owner/name か、GitHub の URL）
clone-launch-repo-example = 例：owner/repo
clone-launch-clone-name = フォルダーの名前（任意。空ならリポジトリの名前）
clone-launch-clone-name-empty = clone 先のフォルダーの名前を入れてください。
# { $command }: gh repo clone, in the font of code.
clone-launch-clone-note = { $server } の GitHub CLI で { $command } します。gh のログインが要ります。大きいリポジトリでは数分かかります。
clone-launch-clone = clone する
clone-launch-cloning = clone しています…
clone-launch-cloned = { $repo } を clone しました
clone-launch-pick-made = このフォルダーを選ぶ

## Claude Code's question whether to trust the folder

clone-trust-title = このフォルダーは、まだ Claude Code に信頼されていません
clone-trust-note = 信頼すると、Claude Code はこのフォルダーのファイルを読み書きし、コマンドを実行できるようになります。フォルダーの中の設定（.claude/settings.json の許可や hooks など）も使われます。自分で作ったものや、よく知っているリポジトリだけを信頼してください。信頼したことは Claude Code に保存され、次からは確かめません。
clone-trust-warnings = Claude Code からの注意
clone-trust-mcp = フォルダーの .mcp.json に MCP サーバーがあっても、Gasho は有効にしません（使わない設定にして起動します）。
clone-trust-start = 信頼して起動する

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = フォルダーの名前を入れてください。
clone-folder-name-spaces = フォルダーの名前の前後に空白は使えません。
clone-folder-name-reserved = この名前は使えません。
clone-folder-name-slash = フォルダーの名前に / は使えません。
clone-folder-name-control = フォルダーの名前に改行や制御文字は使えません。
clone-folder-name-dash = 「-」で始まる名前は使えません。
clone-folder-name-long = フォルダーの名前が長すぎます。
clone-repo-empty = clone するリポジトリを入れてください。
clone-repo-long = リポジトリの指定が長すぎます。
clone-repo-form = リポジトリは「owner/name」か、GitHub のリポジトリの URL で指定してください。
clone-parent-empty = clone 先のフォルダーを入れてください。
clone-parent-not-absolute = clone 先のフォルダーを絶対パスで入れてください。

## The clone dialog: its box, and the steps under its list

clone-search-repo = clone するリポジトリ（owner/name か URL）
clone-search-place = 置くフォルダーを探すか、/ から始まるパスを入れる
clone-search-name = フォルダーの名前
clone-step-repo = リポジトリ
clone-step-place = 置き場所
clone-step-name = 名前
clone-step-clone = clone
# In place of the box once the clone has started, as the three after it and clone-failed.
clone-status-cloning = clone しています
clone-status-registering = 登録しています
clone-status-done = 終わりました
clone-status-not-registered = 登録できませんでした

## Its list where no working server can clone

clone-no-server = clone できる working server がありません
clone-no-server-note = 接続していて、gasho-daemon が 0.10.0 以上の working server が必要です。
# The heading over the working servers.
clone-servers = working server
clone-server-old = gasho-daemon が 0.10.0 より古い

## Its list of the repositories

clone-repos-mine = GitHub のあなたのリポジトリ
clone-repos-loading = 読み込んでいます
clone-repos-matching = 一致するリポジトリ
clone-repos-no-match = 一致するリポジトリがありません。owner/name か URL を入れると、そのまま clone できます。
clone-repos-failed = 候補を取れませんでした
clone-repos-failed-hint = owner/name か URL を入れると、そのまま clone できます。
# Under the repository typed.
clone-repo-typed = 入れたとおりに clone します

## Its list of the folders to clone into

clone-place-typed = 入れたフォルダー
# Under a folder: why it is offered.
clone-place-repos = 登録したリポジトリが { $count } つあるフォルダー
clone-place-holder = 信頼しているフォルダーが { $count } つあるフォルダー
clone-place-trusted = Claude Code が信頼しているフォルダー
clone-place-no-match = 一致するフォルダーがありません。/ から始まるパスを入れると、そのフォルダーに clone できます。
# At the right of a working server's name.
clone-place-server-offline = オフラインのため、いまは clone できません
clone-place-server-old = gasho-daemon が 0.10.0 より古いのため、いまは clone できません

## Its folder's name

clone-name-at = clone する場所
clone-name-does = { $repo } を { $server } に clone します
clone-name-taken = このフォルダーはもうあります。別の名前にしてください。
clone-name-server-offline = { $server } では、いま clone できません（オフライン）。置き場所を選び直してください。
clone-name-server-old = { $server } では、いま clone できません（gasho-daemon が 0.10.0 より古い）。置き場所を選び直してください。

## The clone as it goes, and how it ended

# The stage after gh repo clone.
clone-stage-register = サイドバーに出るように登録
clone-stage-wait = 大きいリポジトリでは最長 10 分かかります。終わるまで、この画面は閉じられません。
clone-done-start = ここでセッションを始める
# Also before a colon and why.
clone-failed = clone できませんでした
# In place of why, as clone-not-registered-unknown.
clone-failed-unknown = clone できませんでした。
clone-failed-again = リポジトリを選び直す
clone-not-registered = clone できましたが、登録できませんでした
clone-not-registered-unknown = 原因が分かりません。
clone-not-registered-again = もう一度登録する

## The clone whose end is not known: the connection was lost

clone-lost-cloning = clone できたか分かりません
clone-lost-cloning-hub = clone の途中で Gasho サーバーとの接続が切れました。working server では clone が続いていることがあります。
clone-lost-cloning-server = clone の途中で working server と Gasho サーバーの接続が切れました。working server では clone が続いていることがあります。
# { $register } here and below is app-register-folder-in-panel or app-register-folder-in-menu, a sentence.
clone-lost-cloning-hint = clone が終わると、このフォルダーができます。{ $register }
clone-lost-cloning-server-hint = clone が終わると、このフォルダーができます。working server がつながったら、{ $register }
clone-lost-registering = clone できましたが、登録できたか分かりません
clone-lost-registering-hub = 登録の途中で Gasho サーバーとの接続が切れました。
clone-lost-registering-server = 登録の途中で working server と Gasho サーバーの接続が切れました。
clone-lost-registering-hint = サイドバーの一覧に出ないときは、{ $register }
clone-lost-registering-server-hint = サイドバーの一覧に出ないときは、working server がつながってから、{ $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = フォルダーを作りました：{ $path }
clone-left-folder-not-made = フォルダーを作れませんでした：{ $why }
clone-left-cloned = clone しました：{ $path }
clone-left-not-cloned = clone できませんでした：{ $why }
clone-left-needs-trust = Claude Code が、フォルダーを信頼するか確かめています。もう一度起動して、答えてください。

## The panel that adds a repository, beside the worktrees' title

clone-add = リポジトリを追加
clone-add-search = リポジトリを探すか、/ から始まるパスを入れる
clone-add-from-github = GitHub から clone…
clone-add-offered = 登録するリポジトリ
clone-add-typed = 入れたフォルダー
# Over the repositories added that cannot be read, each with why and the next as its button.
clone-add-unreadable = 読めないリポジトリ
clone-add-unregister = 登録を外す
# Beside a repository added just now, with the next as its button.
clone-add-done = 登録しました
clone-add-start = セッションを始める
# Beside a repository added before.
clone-add-registered = 登録済み
# In place of why.
clone-add-failed = 登録できませんでした。
# At the top of the window: the repository { $name } was not added, for { $why }, a sentence.
clone-add-refused = { $name } の登録：{ $why }

## What the panel says in place of repositories

clone-add-no-server = working server がありません。
clone-add-none-connected = つながっている working server がありません。
clone-add-server-offline = { $server } はオフラインです。つながると、リポジトリを登録できます。
clone-add-server-old = { $server } の gasho-daemon は古いため、リポジトリを登録できません。gasho-daemon を更新してください。
clone-add-offers-old = { $server } の gasho-daemon は古いため、リポジトリの候補を出せません。gasho-daemon を更新すると候補が出ます。
clone-add-no-match =
    一致するリポジトリがありません。
    / から始まるパスを入れると、一覧に無いフォルダーも登録できます。
clone-add-none-trusted =
    Claude Code が信頼しているフォルダーに、git のリポジトリはありません。
    / から始まるパスを入れると、ほかのフォルダーを登録できます。
clone-add-all-registered =
    見つかったリポジトリは、すべて登録してあります。
    / から始まるパスを入れると、ほかのフォルダーも登録できます。

## The sidebar's list while it is empty

clone-add-none-yet = リポジトリはまだありません。
clone-add-none-shown = 表示できるリポジトリがありません。
