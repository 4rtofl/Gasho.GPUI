# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

# The titles say what the Gasho server says in Japanese. { $session }: a session's name.
app-notification-done = { $session } の応答が終わりました
app-notification-error = { $session } がエラーで止まりました
app-notification-question = { $session } が質問しています
app-notification-plan = { $session } が計画の承認を待っています
app-notification-permission = { $session } が権限の確認を待っています
app-notification-idle = { $session } が入力を待っています
app-notification-open = 開く

## Before the connection (src/ui/auth.rs)

app-connecting = gasho-hub に接続しています…
app-connect-failed = gasho-hub に接続できません
app-connect-failed-note = サーバーの URL を確かめて、もう一度接続してください。
app-server-url = サーバー URL
app-reconnect = 再接続
app-register-again = 登録し直す
app-register-title = この端末を登録する
app-register-note = Gasho を使うには、登録コードでこの端末を登録します。
app-registration-code = 登録コード
app-device-name = この端末の名前
app-code-how = 登録コードは、次のどちらかで発行します。コードは10分間有効で、1回だけ使えます。
# { $command }: gasho-hub pair.
app-code-by-command = Gasho サーバーで { $command } を実行する
app-code-by-device = 登録済みの端末で、Gasho の「端末」画面を開く
app-connects-to = 接続先サーバー: { $url }
# Opens the field of the server's URL.
app-change-server = 変更

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho サーバー（gasho-hub）が、このアプリより古いバージョンです。うまく動かないところがあります。「端末」の画面から Gasho サーバーを上げてください。
app-outdated = GPUI アプリ（gasho-gpui）が、Gasho サーバーより古いバージョンです。うまく動かないところがあります。GPUI アプリを上げてください。
app-open-devices = 端末の画面を開く
app-open-releases = GPUI アプリのリリースを開く

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

# Goes back to the home.
app-home = ホーム
app-worktree-not-listed = この worktree はサイドバーにありません。
app-worktree-empty = この worktree にセッションはありません。タブの右の「＋」で新しいセッションを起動するか、左の履歴から過去の会話を開き直せます。
app-worktree-of-registered = 登録したリポジトリの worktree なので、git の一覧にあるあいだはサイドバーに出ます。
app-worktree-of-registered-named = 登録したリポジトリ（{ $repo }）の worktree なので、git の一覧にあるあいだはサイドバーに出ます。
app-worktree-forget = サイドバーから外す
app-session-starting = セッションを起動しています。まもなく表示されます。
app-session-not-gasho = このセッションは Gasho から起動したものではないので、表示しません。
app-session-missing = このセッションは見つかりません。終了したか、この working server の gasho-daemon が接続していません。
# { $server }: a working server's name.
app-session-missing-on = このセッションは見つかりません。終了したか、{ $server } の gasho-daemon が接続していません。

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = worktree・セッション・操作を検索
app-palette-none = 「{ $query }」に合うものがありません
# What the keys beside each do: ↑↓, Enter and Ctrl+K.
app-palette-move = 移動
app-palette-run = 実行
app-palette-toggle = 開く・閉じる
# The headings of its rows. No two of them may be the same.
app-palette-actions = 操作
app-palette-pages = ページ
app-palette-worktrees = worktree
app-palette-sessions = セッション
app-palette-open-sidebar = サイドバーを開く
app-palette-fold-sidebar = サイドバーを畳む
app-palette-next = 1 つ下の worktree へ移る
app-palette-no-next = サイドバーの一番下の worktree です。
app-palette-previous = 1 つ上の worktree へ移る
app-palette-no-previous = サイドバーの一番上の worktree です。
app-palette-delete-session = 開いているセッションを削除…
app-palette-no-session = セッションを開いているときに使えます。
app-palette-new-session = 新しいセッション…
app-palette-repos = リポジトリを登録・解除…
app-palette-clone = リポジトリを clone…
app-palette-settings = 設定
app-palette-accounts = アカウント
# Beside a worktree given a name: what the name stands in for.
app-palette-branch = ブランチ { $branch }
app-palette-folder = フォルダー { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = 新しい名前
app-new-heading-name = 新しい見出しの名前
app-heading-name = 見出しの名前
app-filter-conversations = 指示と 1 行目から絞り込む
app-search-settings = 設定を探す
# The code to log in to an account with.
app-login-code = コード
# The name of an API connection.
app-api-name = 例：社内の推論サーバー
app-reaction-name = 例：epic-review
app-folder-name = 例：my-workspace
app-clone-repo = owner/name か GitHub の URL
app-clone-folder = 空ならリポジトリの名前
app-other-answer = その他（自分の言葉で答える）
app-plan-feedback = 直してほしいところを書いてください。Claude は計画を立て直します
# { $agent }: an agent's name.
app-screen-feedback = 断る理由や、代わりにしてほしいことを { $agent } に伝えます（書かなくても断れます）

## Starting a session (src/launch.rs, src/ui/mod.rs)

# { $server }: a working server's name.
app-agent-needs-model = { $server } の ~/.qwen/ に、使うモデルと API キーを設定すると使えます。
app-agent-needs-login = { $server } で { $command } を実行すると使えます。
app-agent-not-checked = { $server } の { $agent } の状態を確かめられません。
# { $action }: what the + does, such as 「この worktree で新しいセッションを起動」.
app-launch-tip = { $action }：{ $agent }（右クリックか長押しで、エージェントを選べます）
app-no-server-launches = セッションを起動できる working server がありません
app-folder-missing = フォルダーを入力してください
app-launched = 起動しました
app-launched-warning = 起動しました（{ $warning }）
app-launch-failed = 起動できませんでした
app-launch-failed-why = 起動できませんでした: { $error }
app-not-launched = 起動できませんでした。
# { $worktree }: its name. { $why }: a sentence.
app-not-launched-in = 「{ $worktree }」の新しいセッション：{ $why }
# After what failed: 「起動できませんでした: 理由は不明です」.
app-unknown-reason = 理由は不明です
# Where cloning says that the folder could not be registered: in Gasho Canary, and in Gasho.
app-register-folder-in-panel = サイドバーの「リポジトリを追加」から、このフォルダーを登録できます。
app-register-folder-in-menu = 絞り込みのメニューの「リポジトリを登録・解除…」から、このフォルダーを登録できます。

## The open session (src/ui/mod.rs)

app-result-lost = 接続が切れたため、結果を確かめられませんでした。届いていない場合はもう一度送ってください
app-refused = gasho-hub が受け付けませんでした: { $error }
app-send-failed = 送信できませんでした
app-send-failed-why = 送信できませんでした: { $error }
app-not-sent = 送れませんでした。
# Over the message box, for a prompt sent as the connection was lost.
app-sent-unknown = Gasho サーバーとの接続が切れたので、送れたか分かりません。Claude の作業中に届いた指示は、作業が終わってから会話に出ます。出なければ、入力欄に戻して、もう一度送ってください。
app-sent-unknown-unread = Gasho サーバーとの接続が切れたので、送れたか分かりません。Claude の作業中に届いた指示は、作業が終わってから会話に出ます。切れているあいだに進んだ会話は、上に遡ると読み込みます。そこにも出ていなければ、入力欄に戻して、もう一度送ってください。
app-hub-connection-lost = gasho-hub との接続が切れました
app-resume-unknown = 接続が切れたため、再開できたかを確かめられませんでした
app-stopped = 中断しました
app-stop-failed = 中断できませんでした
app-task-not-stopped = 止められませんでした。
app-task-stop-failed = 止められませんでした
app-not-answered = 答えられませんでした。
app-cancel-failed = 取り消せませんでした
app-background-not-kept = バックグラウンドの一覧の開閉を保存できませんでした。{ $error }
app-skills-outdated = この working server の gasho-daemon は古いため、スキルの候補を出せません。gasho-daemon を更新してください。
app-skills-failed = スキルを読み込めませんでした：{ $error }
# { $error } of the text above, where the reason is not known.
app-skills-not-loaded = 読み込めませんでした。
app-skills-loading = スキルを読み込んでいます…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = このセッションではファイルを添付できません。
app-attach-remove = このセッションではファイルを添付できません。添付を外してください。
# In the OS's window where files are picked.
app-attach-pick = 添付するファイルを選択
app-attach-pick-failed = ファイル選択を開けませんでした: { $error }
app-save-where-failed = 保存先ダイアログを開けませんでした: { $error }
app-file-saved = 保存しました: { $path }
app-file-not-saved = 保存できませんでした: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = 過去の会話を読み込めませんでした。
app-history-not-reopened = 会話を開き直せませんでした。
app-history-read-failed = 履歴を読めませんでした。{ $error }
app-history-resume-failed = 再開できませんでした。{ $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = ログアウトできませんでした: { $error }
app-not-marked-read = 既読にできませんでした: { $error }
# { $worktree }: its name. { $reason } may be app-unknown-reason.
app-worktree-not-moved = 「{ $worktree }」を移せませんでした（{ $reason }）。
app-sidebar-not-kept = サイドバーの状態を保存できませんでした。{ $error }

## An agent on a working server (src/state.rs)

app-agent-available = 使えます
app-agent-logged-out = ログインしていません
app-agent-unknown = 状態を確かめられませんでした
app-agy-missing = agy が見つかりません（PATH に置くか、GASHO_AGY_BIN で指します）
app-agy-hub-outdated = Gasho サーバーを { $version } 以降に更新すると使えます

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

# The state of the issue or the pull request: open, or a draft.
app-ref-open = Open
app-ref-draft = Draft
app-ref-done = 完了
app-ref-not-planned = 見送り
app-ref-merged = マージ済み
app-ref-closed = 閉じた
# After the name of who opened it, in bold. { $date }: such as 12月20日 17:22.
app-ref-issue-opened = が { $date } に起票しました
app-ref-pr-opened = が { $date } に開きました
app-ref-pr-merged = · { $date } に閉じました
app-ref-files = { $count } ファイル
app-ref-no-changes = 差分なし
app-ref-sub-issues = sub-issue { $done }/{ $total }
app-ref-no-sub-issues = sub-issue なし
app-ref-comments = コメント { $count }
app-ref-closed-on = { $date } に閉じた
app-ref-missing = #{ $number } は見つかりません
app-ref-failed = GitHub から取れませんでした
app-ref-gh-logged-out = この機械の gh がログインしていません。端末で gh auth login を流すと出ます。
app-ref-rate-limit = API の上限に当たりました。しばらくすると出ます。
app-ref-gh-missing = この機械に gh が入っていません。

## Small parts

# An edge dragged to change a width (src/ui/resize_edge.rs).
app-resize-tip = ドラッグで幅を変える（ダブルクリックで元の幅）
app-undo = 元に戻す
# What a screen reader says of the badge on the app's icon (src/app_badge.rs).
app-badge = 確認待ち { $count } 件
# What the desktop says of the app (src/app_icon.rs). { $name }: Gasho or Gasho Canary.
app-desktop-comment = { $name } のネイティブアプリ

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = 設定ファイルの場所が決められません（{ $variable } を設定してください）
app-config-failed = 設定ファイルを読み書きできません: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = 保存済みの認証が無効です。再ペアリングしてください
app-hub-too-old = 接続先の gasho-hub が古すぎます。 接続先の protocol は { $protocol }、このアプリの対応範囲は { $from }〜{ $to } です。
app-hub-too-new = この GPUI アプリが古すぎます。 接続先の protocol は { $protocol }、このアプリの対応範囲は { $from }〜{ $to } です。
app-hub-url = URL は http:// か https:// で始めてください: { $url }
# { $why } and { $then } are other errors of this list.
app-hub-not-there = { $url } は gasho-hub として答えません（{ $why }）。{ $then }
# { $url }: the address given, which said that gasho-hub is at { $hub }.
app-hub-not-where-told = { $url } が案内した { $hub } は gasho-hub として答えません（{ $why }）
app-hub-no-answer = つながりません: { $error }
app-hub-unreachable = gasho-hub につながりません: { $error }
# { $what }: a path, such as /api/health, or gasho-hub. { $status }: such as 502.
app-hub-status = { $what } が { $status } を返しました
app-hub-status-why = gasho-hub が { $status } を返しました: { $why }
app-hub-odd-answer = { $path } の答えが gasho-hub の形ではありません
app-hub-not-ok = { $path } が ok: false を返しました
app-hub-path-unread = { $path } を読めません: { $error }
app-hub-not-json = { $path } の答えが JSON の { "{" }"hub"{ "}" } ではありません
app-hub-not-url = { $path } の hub が URL ではありません: { $value }
app-hub-no-cookie = gasho-hub の答えに gasho_device の Cookie がありません
app-hub-answer-unread = 答えを読めません: { $error }
app-hub-file-unread = ファイルを読めませんでした（{ $status }）
app-hub-file-unread-why = ファイルを読めませんでした（{ $status }）: { $why }
app-hub-file-cut = ファイルを読み切れませんでした: { $error }
app-hub-file-too-large = ファイルが大きすぎます（上限 { $limit } MiB）
app-hub-image-failed = 画像を読めませんでした: { $error }
app-hub-image-unread = 画像を読めませんでした（{ $status }）
app-hub-download-failed = ファイルを取得できませんでした（{ $status }）
app-hub-download-failed-why = ファイルを取得できませんでした（{ $status }）: { $why }
app-hub-save-cut = ファイルを保存し切れませんでした: { $error }
app-hub-save-not-placed = 保存先にファイルを配置できませんでした: { $error }
app-hub-no-temporary = 一時ファイルを作成できませんでした
app-hub-no-temporary-why = 一時ファイルを作成できませんでした: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = { $url } に接続できません: { $error }
app-ws-cookie = 保存済みのトークンを Cookie にできません
app-ws-no-wait = WebSocket を待つ仕組みを作れません: { $error }
app-ws-no-thread = WebSocket のスレッドを作れません: { $error }
app-ws-over = gasho-hub との接続は閉じています
app-ws-handshake = ハンドシェイクが時間切れになりました
app-ws-ping = gasho-hub が ping に答えません
app-ws-closed = gasho-hub が接続を閉じました
app-ws-closed-code = gasho-hub が接続を閉じました（{ $code }）
app-ws-closed-why = gasho-hub が接続を閉じました（{ $code }: { $reason }）
app-ws-kind = この種類の接続は待てません
app-ws-address = { $host } のアドレスが見つかりません
