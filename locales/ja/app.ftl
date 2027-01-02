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
# What a desktop notification says under the session’s name.
app-notice-done = 応答が終わりました
app-notice-permission = 確認を待っています
app-notice-idle = 入力を待っています
app-notice-error = エラーで止まりました
app-notification-open = 開く

## Before the connection (src/ui/auth.rs)

app-connecting = Gasho サーバーに接続しています…
app-connect-failed = Gasho サーバーにつながりません
app-connect-failed-note = 自動で再試行しています。URL を変えたときは、「再接続」を押してください。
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
# Over the page too: a list the Gasho server sent could not be read. An earlier one stays in the first, and nothing in
# the second.
app-list-unread-newer = Gasho サーバー（gasho-hub）から届いた新しい一覧を読めませんでした。前に届いた一覧を出しているので、古いところがあります。
app-list-unread-first = Gasho サーバー（gasho-hub）から届いた一覧を読めませんでした。working server とセッションを出せません。
# { $told }: one of the two above.
app-list-unread-update = { $told }GPUI アプリと Gasho サーバーを、最新のバージョンに上げてください。
# In place of the list.
app-list-unread = 一覧を読めませんでした。

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

# Where the app can't replace itself: as it was installed by a package manager, for one.
app-update-by-hand = { $version } が出ています。入れたときと同じ方法で上げてください。
# Over the command of the package manager that keeps the app.
app-update-by-package = { $version } が出ています。次のコマンドで更新できます。
app-update-move-app = { $version } が出ています。{ $app }.app をアプリケーションフォルダに移して開き直すと、ここから更新できます。
app-update-downloading = { $version } をダウンロードしています（{ $percent }%）
app-update-checking = { $version } を確かめています…
# Drawn with the button app-update-leave.
app-update-ready = { $version } の準備ができました。開き直すと、書きかけの文は消えます。
app-update-ready-unsaved = { $version } の準備ができました。開き直すと、書きかけの文と、保存していないファイルの変更は消えます。
app-update-leave = 開き直す
app-update-leaving = { $version } で開き直します…
# { $why }: one of the errors of the app's own updates, below. Drawn with the button app-update-again.
app-update-failed = { $version } に更新できませんでした。{ $why }。
app-update-again = もう一度
app-update-open-release = リリースを開く
# Once the app is open again. { $version }: the one that did not go through. { $this }: the one that is open.
app-update-did-not-start = { $version } が起動しなかったので、{ $this } に戻しました。
app-update-not-put = { $version } に置き換えられなかったので、{ $this } のまま開き直しました。

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

# Goes back to the home.
app-home = ホーム
app-worktree-not-listed = この worktree はサイドバーにありません。
app-worktree-empty = この worktree にセッションはありません。タブの右の「＋」で新しいセッションを起動するか、左の履歴から過去の会話を開き直せます。
app-worktree-empty-without-tabs = この worktree にセッションはありません。新しいセッションを起動するか、上の行の左の履歴から過去の会話を開き直せます。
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
# In place of the worktrees', while the sidebar lists the sessions under a plugin's categories.
app-palette-next-session = 1 つ下のセッションへ移る
app-palette-no-next-session = サイドバーの一番下のセッションです。
app-palette-previous-session = 1 つ上のセッションへ移る
app-palette-no-previous-session = サイドバーの一番上のセッションです。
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
app-folder-missing = フォルダーを入力してください
app-launched = 起動しました
app-launched-warning = 起動しました（{ $warning }）
app-not-launched = 起動できませんでした。
# { $worktree }: its name. { $why }: a sentence.
app-not-launched-in = 「{ $worktree }」の新しいセッション：{ $why }
# After what failed: 「起動できませんでした: 理由は不明です」.
app-unknown-reason = 理由は不明です
# Where cloning says that the folder could not be registered: in Gasho Canary, and in Gasho.
app-register-folder-in-panel = サイドバーの「リポジトリを追加」から、このフォルダーを登録できます。
app-register-folder-in-menu = 絞り込みのメニューの「リポジトリを登録・解除…」から、このフォルダーを登録できます。

## The open session (src/ui/mod.rs)

app-send-failed = 送信できませんでした
app-not-sent = 送れませんでした。
app-task-not-stopped = 止められませんでした。
app-not-answered = 答えられませんでした。
app-cancel-failed = 取り消せませんでした。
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

## Told over the page (src/ui/mod.rs)

app-log-out-failed = ログアウトできませんでした: { $error }
# { $worktree }: its name. { $reason } may be app-unknown-reason.
app-worktree-not-moved = { $worktrees }を移せませんでした（{ $reason }）。
# The { $worktrees } above: the first of them, and one after others.
app-worktree-not-moved-first = 「{ $worktree }」
app-worktree-not-moved-next = { $worktrees }「{ $worktree }」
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
app-ref-gh-logged-out = この機械の gh がログインしていません。ターミナルで gh auth login を流すと出ます。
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
# { $why }: why, as a sentence.
app-settings-not-kept = 設定を保存できませんでした。{ $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = この端末は登録されていません。
app-hub-shuts-out = この端末のネットワークからの接続を、Gasho サーバーが許していません。サーバーの設定（GASHO_ALLOW_NETS）を確かめるか、https:// の URL を使ってください。
app-hub-too-old = 接続先の gasho-hub が古すぎます。 接続先の protocol は { $protocol }、このアプリの対応範囲は { $from }〜{ $to } です。
app-hub-too-new = この GPUI アプリが古すぎます。 接続先の protocol は { $protocol }、このアプリの対応範囲は { $from }〜{ $to } です。
app-hub-url = URL は http:// か https:// で始めてください: { $url }
# { $why } and { $then } are other errors of this list.
app-hub-not-there = { $url } は Gasho サーバーとして答えません（{ $why }）。{ $then }
# { $url }: the address given, which said that gasho-hub is at { $hub }.
app-hub-not-where-told = { $url } が案内した { $hub } は Gasho サーバーとして答えません（{ $why }）
app-hub-unreachable = Gasho サーバーにつながりません。
# { $what }: a path, such as /api/health, or gasho-hub. { $status }: such as 502.
app-hub-status = { $path } が { $status } を返しました
app-hub-status-alone = Gasho サーバーが { $status } を返しました
app-hub-status-why = Gasho サーバーが { $status } を返しました: { $why }
app-hub-odd-answer = { $path } の答えが Gasho サーバーの形ではありません
app-hub-not-ok = { $path } が ok: false を返しました
app-hub-not-json = { $path } の答えが JSON の { "{" }"hub"{ "}" } ではありません
app-hub-not-url = { $path } の hub が URL ではありません: { $value }
# { $path }: such as /.well-known/gasho.json, by which the server at the saved URL says where it is now.
app-hub-redirect-not-followed = { $path } の転送先には、自動では切り替えません。サーバーを移した場合は、新しい URL で登録し直してください。
app-hub-not-followed = { $path } が案内した { $hub } には、自動では切り替えません。サーバーを移した場合は、新しい URL で登録し直してください。
app-hub-no-cookie = Gasho サーバーの答えに gasho_device の Cookie がありません
# Why this device could not be registered.
app-hub-refused-too-often = 試行が多すぎます。数分待ってから、もう一度入力してください。
app-hub-refused-code = コードが正しくないか、使用済みか、期限が切れています。
app-hub-refused = エラー（{ $status }）：{ $why }
app-hub-answer-unread = 答えを読めません: { $error }
app-hub-file-unread = ファイルを読めませんでした（{ $status }）
app-hub-file-unread-why = ファイルを読めませんでした（{ $status }）: { $why }
app-hub-file-cut = ファイルを読み切れませんでした: { $error }
# After “ファイルを読み切れませんでした: ” and the like: gasho-hub closed the connection.
app-hub-file-cut-or-changed = 通信が途中で切れたか、読んでいる間にファイルが変わりました
app-hub-file-size-unknown = ファイルの容量が分かりませんでした
app-hub-file-refused = working server が、このファイルを読めませんでした（403）
app-hub-file-gone = ファイルがありません（消されたか、移された）
app-hub-file-offline = working server がオフラインなので、ファイルを読めませんでした（503）
app-hub-file-no-answer = working server から応答がありませんでした（504）
app-hub-file-too-large = ファイルが大きすぎます（上限 { $limit } MiB）
app-hub-image-failed = 画像を読めませんでした: { $error }
app-hub-image-unread = 画像を読めませんでした（{ $status }）
app-hub-download-failed = ファイルを取得できませんでした（{ $status }）
app-hub-download-failed-why = ファイルを取得できませんでした（{ $status }）: { $why }
app-hub-save-cut = ファイルを保存し切れませんでした: { $error }
app-hub-save-not-placed = 保存先にファイルを配置できませんでした: { $error }
app-hub-no-temporary = 一時ファイルを作成できませんでした
app-hub-no-temporary-why = 一時ファイルを作成できませんでした: { $error }
app-hub-no-connection = gasho-hub につながりません: { $error }
# The component: of a plugin, the part of it that runs in the app.
app-hub-component-refused = component を取れませんでした（{ $status }）
app-hub-component-refused-why = component を取れませんでした（{ $status }）: { $why }
app-hub-component-failed = component を取れませんでした: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = ほかの更新が進んでいます。終わるまで待ってください。
# Of where the app's releases are downloaded from.
app-update-unreachable = 配布元につながりません: { $error }
app-update-status = 配布元が { $status } を返しました
app-update-answer-unread = 配布元の答えを読めません: { $error }
app-update-cut = ダウンロードが途中で切れました: { $error }
app-update-no-folder = 更新のためのフォルダを作れません: { $error }
app-update-no-lock = 更新のロックを取れません: { $error }
app-update-not-written = 落としたものを書けません: { $error }
# { $file }: the archive's name. { $came }, { $told }: numbers of bytes.
app-update-wrong-size = { $file } の大きさが { $came } バイトで、配布元の { $told } バイトと違います
app-update-wrong-sha256 = { $file } の SHA-256 が配布元のものと違います
# { $error }: such as app-update-bad-path.
app-update-not-unpacked = { $file } を展開できません: { $error }
app-update-bad-path = アーカイブの外を指すものか、リンクが入っています: { $path }
app-update-without-app = { $file } に、このアプリが入っていません
app-update-no-program = アーカイブに、動かせる実行ファイルがありません
app-update-not-run = 新しい版を動かせません: { $error }
app-update-run-failed = 新しい版を動かせません（{ $status }）
# The new version is asked which app it is, and of which version.
app-update-says-nothing = 新しい版が、どのアプリかを答えません
app-update-says-unread = 新しい版の答えが読めません
# { $found }, { $told }: an app's id and its version, such as gasho-gpui 1.2.3.
app-update-other-app = 中身が { $found } で、{ $told } ではありません
app-update-not-started = 更新のプロセスを始められません: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = { $url } に接続できません: { $error }
app-ws-cookie = 保存済みのトークンを Cookie にできません
app-ws-no-wait = WebSocket を待つ仕組みを作れません: { $error }
app-ws-no-thread = WebSocket のスレッドを作れません: { $error }
app-ws-handshake = ハンドシェイクが時間切れになりました
app-ws-ping = gasho-hub が ping に答えません
app-ws-closed = gasho-hub が接続を閉じました
app-ws-closed-code = gasho-hub が接続を閉じました（{ $code }）
app-ws-closed-why = gasho-hub が接続を閉じました（{ $code }: { $reason }）
app-ws-cut = gasho-hub との接続が切れました
app-ws-kind = この種類の接続は待てません
app-ws-address = { $host } のアドレスが見つかりません
# Too much waits to be sent.
app-ws-full = gasho-hub への送信が詰まっているため、送れませんでした
app-ws-too-large = メッセージが大きすぎるため、送れませんでした

## Errors of the page the app is in, on the web (src/web_host.rs)

# gashoHost: what the page gives the app, by its name in JavaScript.
app-page-no-host = ページに gashoHost がありません
# { $page }: a number, or common-unknown.
app-page-version = gashoHost の version が合いません（ページは { $page }、このアプリは { $app }）
app-page-stopped = アプリが止まりました: { $error }
app-page-no-reason = ページが理由を言いませんでした
app-page-no-answer = ページが答えませんでした

## On gasho-daemon’s direct way, with no Gasho server (4rtofl/Gasho.Epic#2164)

app-direct-registers-both = この機械の gasho-daemon も一緒に登録し、見出しと設定を引き継ぎます。
app-direct-back = 登録せずに使う
app-direct-moved = この機械の gasho-daemon が Gasho サーバーに登録されました。この端末も登録すると、続きから使えます。
app-direct-not-registered = この機械の gasho-daemon を登録できませんでした: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = アプリの殻がホストを渡していません
