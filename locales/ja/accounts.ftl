# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = アカウント
# Under the title, on the accounts' screen.
accounts-note = working server ごとの、Claude Code・Codex・Antigravity・API 接続のアカウントです。
accounts-note-two-agents = working server ごとの Claude Code と Codex のアカウントです。
accounts-no-machines = working server がまだありません。
accounts-awaiting-machines = working server の一覧を待っています…
accounts-no-agents = Claude Code も Codex も見つかりませんでした。
accounts-agents-untold = この gasho-daemon は、エージェントの状態を伝えません。
accounts-daemon-too-old = この gasho-daemon は、画面からのログインと切替に対応していません。更新すると使えます。
# Over the command that logs in.
accounts-log-in-by-command = working server でこのコマンドを実行して、ログインしてください。
accounts-none = アカウントがありません。
# { "+" } is the button by the working server's name.
accounts-none-add = アカウントがありません。＋から追加してください。

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API 接続
accounts-how-claude = ブラウザーでログインし、コードを貼る
accounts-how-codex = ブラウザーでデバイスコードを入れる
accounts-how-antigravity = Google でログインし、コードを貼る
accounts-how-api = URL・モデル・API キーで登録する

## An account

# What an account is called that has no address to call it by; it may be in a sentence.
accounts-home = この機械の既存のログイン
accounts-no-address = アドレスの分からないアカウント
accounts-this-one = このアカウント
accounts-state-ready = 使えます
accounts-state-logged-out = ログインしていません
accounts-state-unchecked = 状態を確かめられませんでした
accounts-state-unknown = 状態が分かりません
accounts-no-limits = Claude.ai のプランではないので、使用量の上限はありません
accounts-reading-usage = 使用量を読んでいます…

## The buttons of the list

accounts-add = アカウントを追加
accounts-log-in = ログイン
accounts-log-out = ログアウト
accounts-make-default = 既定にする

## What is asked before it is done

accounts-ask-switch = いま動いている Codex のターンが { $count } 個あります。切り替えると、Codex を起動し直すので、そのターンは止まります。切り替えますか？
accounts-ask-log-out = { $name } をログアウトしますか？
accounts-ask-log-out-default = { $name } をログアウトしますか？既定のアカウントなので、既定はこの機械の既存のログインに戻ります。
# { $provider }: the kind, such as Claude Code.
accounts-ask-log-out-of = { $provider } の { $name } をログアウトしますか？
# Over the list of the sessions.
accounts-ask-log-out-in-use = { $name } は、次のセッションが使っています。ログアウトすると、これらのセッションはこのアカウントで続けられなくなります。それでもログアウトしますか？
accounts-ask-remove-api = API 接続「{ $name }」を消しますか？キーもこの機械から消えます。
# Over the list of the sessions.
accounts-ask-remove-api-in-use = API 接続「{ $name }」は、次のセッションが使っています。消すと、これらのセッションはこの API 接続で続けられなくなります。それでも消しますか？
accounts-switch-now = 止めて切り替える
accounts-log-out-now = ログアウトする
accounts-remove-now = 消す

## What was done, under the accounts

accounts-logged-in = ログインしました。
accounts-logged-out = { $name } をログアウトしました。
accounts-removed = { $name } を消しました。
accounts-added = { $name } を追加しました。
accounts-cvp-on = { $name } の CVP を有効にしました。このアカウントの Opus・Sonnet・Mythos のセッションで、モデル名に「CVP」と出します。
accounts-cvp-off = { $name } の CVP を無効にしました。
accounts-switched = { $name } に切り替えました。新しく始めるセッションから使います。
# { $count }: how many of Codex's turns stopped.
accounts-switched-stopped = { $name } に切り替えました。Codex のターンが { $count } 個止まりました。
# { $provider }: the kind it is now the default of, such as Codex.
accounts-default-set = { $name } を { $provider } の既定にしました。新しく始めるセッションから使います。
accounts-default-set-stopped = { $name } を { $provider } の既定にしました。Codex のターンが { $count } 個止まりました。
accounts-failed = できませんでした。

## A login under way

accounts-open-login-page = 認証のページを開く
accounts-copy-url = URL をコピー
accounts-login-page = 1. 認証のページを開いて、ログインしてください。
accounts-login-enter-code = 2. ページで次のコードを入れてください。
accounts-login-paste-code = 2. ログインのあとにページに出るコードを貼り付けてください。
# In the empty field.
accounts-code = コード
accounts-send-code = 送る
accounts-login-waiting = ログインが終わるのを待っています…
accounts-cancel-login = 取り消す

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

# { $provider }: Claude Code, Codex or Antigravity.
accounts-add-title = { $provider } のアカウントを追加
accounts-add-api-title = API 接続を登録
# { $machine }: the working server's name.
accounts-add-saved-on = { $machine } に保存します
# { $detail }: the kind and the plan or the model, such as Claude Code · Max.
accounts-add-done = { $detail } を追加しました
accounts-step-page = 認証のページを開いて、ログインする
accounts-step-google = Google アカウントでログインする
accounts-step-enter-code = ページで次のコードを入れる
accounts-step-paste-code = ログインのあとにページに出るコードを貼り付ける
accounts-step-paste-code-google = ページに出た認可コードを貼り付ける
accounts-step-wait = ログインが終わるのを待つ
accounts-login-starting = ログインを始めています…
accounts-login-again = もう一度始める
accounts-login-not-started = ログインを始められませんでした。
accounts-code-refused = コードが通りませんでした。

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = Anthropic 互換の API の URL
accounts-api-model = モデル名
accounts-api-context = コンテキスト（任意）
accounts-api-key = API キー
accounts-api-key-note = この working server にだけ保存します。Gasho サーバーには残しません
accounts-api-key-show = キーを見る
accounts-api-key-hide = キーを隠す
accounts-api-name-wrong = 名前は、制御文字を含まない 1〜{ $max } 文字にしてください。
accounts-api-model-wrong = モデル名は、制御文字を含まない 1〜{ $max } 文字にしてください。
accounts-api-context-wrong = コンテキストのトークン数は、1〜{ $max } にしてください。
accounts-api-key-wrong = API キーは、空白と制御文字を含まない 1〜{ $max } バイトの 1 行にしてください。
accounts-api-url-wrong = URL が正しくありません。
accounts-api-url-scheme = URL は https:// か http:// で始めてください。
accounts-api-url-login = ユーザー名やパスワードを含む URL は使えません。
accounts-api-url-far = http の URL は、このマシン・プライベートアドレス・Tailscale のアドレスだけに使えます。ほかは https にしてください。

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = アカウントを切り替え
accounts-switch-about = このセッションを休止し、選んだアカウントで同じ会話を再開します。プロンプトのキャッシュが切れるため、次の返答は時間がかかり、使用量も多めになります。
accounts-switch-about-paused = 休止中のセッションは、次に再開するときに、選んだアカウントで動きます。
accounts-switch-current = 今のアカウント：{ $name }
accounts-switch-run = 切り替える
accounts-switch-running = 切り替え中…
accounts-switch-failed = アカウントを切り替えられませんでした。
# Why the session cannot be switched, in the words gasho-daemon refuses with.
accounts-switch-not-claude = アカウントを切り替えられるのは、Claude Code のセッションだけです。
accounts-switch-api-stays = API 接続で動いている会話は、ほかのアカウントへ切り替えられません（会話の中身を、別の接続先へ送らないため）。
accounts-switch-in-turn = ターンの最中は、アカウントを切り替えられません。待ち状態になってから切り替えてください。
accounts-switch-input-waits = 送る順番を待っている指示があります。送り終わって待ち状態になってから切り替えてください。
accounts-switch-background = バックグラウンドの作業が動いています。終わるか止めてから切り替えてください。
accounts-switch-no-target = 切り替えられるアカウントがありません。アカウントの画面でログインしてください。
