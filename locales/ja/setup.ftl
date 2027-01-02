# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = 始める
setup-method = セットアップの方法
setup-method-note = サーバーセットアップはいつでもすることができます。
# The quick setup: Gasho on the computer the app runs on, with no server. What it does, on a Mac and elsewhere.
setup-quick = クイックセットアップ
setup-quick-note-mac = この Mac 上で Gasho をセットアップします。
setup-quick-note-pc = この PC 上で Gasho をセットアップします。
setup-servers = サーバーセットアップ
setup-servers-note = SSH でサーバーに接続して、Gasho をセットアップします。
setup-have-server = Gasho サーバーを構築済み？
# The app was used with the gasho-daemon of this computer, which does not run. A button under it starts it again.
setup-daemon-stopped = Daemon が止まっています
setup-daemon-not-ready = Daemon を準備できませんでした。
# A link from the screen to register at, back to the setup.
setup-back = セットアップに戻る

## The machines

# The two steps, at the top of the pages.
setup-step-machines = マシン
setup-step-software = 周辺ソフトウェア
setup-machines-title = エージェントを動かすマシン
setup-machines-note = SSH接続で、Agentのワークスペースとなるマシンを追加します。
setup-machines-none = 接続したことのあるマシンが見つかりません。
setup-machine-add = マシンを追加する
setup-os-unknown = OS は不明
# While a machine or a server is being connected to.
setup-connecting = 接続中
setup-ssh-unreachable = { $host } に接続できません。アドレスと、SSH サーバーが動いているかを確かめてください。
setup-next = 次へ

## Adding a machine

setup-add-title = マシンを追加
setup-add-name = 表示名
setup-add-host = ホスト名
setup-add-more = 詳細設定
setup-add-port = ポート（任意）
setup-add = 追加
setup-add-required = 表示名とホスト名を入力してください。
setup-port-invalid = ポートは 1 から 65535 の数字で入力してください。
setup-add-already = { $host } は追加済みです。

## Editing how a machine is connected to

setup-edit = 接続内容を編集
setup-edit-user = ユーザー名
setup-edit-address = マシンのアドレス
setup-edit-port = ポート
setup-edit-rejoins = 保存すると、新しい内容で接続し直します。
setup-edit-required = ユーザー名とマシンのアドレスを入力してください。
setup-edit-listed = { $host } は一覧にあります。

## Connecting to a machine

setup-connect-title = マシンに接続
setup-ssh-going = SSH で接続しています…
setup-trust = 初めて接続するマシンです。フィンガープリントを確かめて、接続を続けますか？
setup-trust-yes = はい
setup-trust-no = いいえ
setup-checking = 確認中
setup-print-write = フィンガープリントを入力
setup-print-label = マシンで調べたフィンガープリント
# The button that compares the fingerprint written with the machine's, and connects where they are the same.
setup-print-match = 照合して接続
setup-print-required = フィンガープリントを入力してください。
setup-print-differs = フィンガープリントが一致しません。
setup-password = パスワード
# The button that connects with the password.
setup-connect = 接続
setup-password-required = パスワードを入力してください。
setup-password-wrong = パスワードが違います。もう一度入力してください。
setup-refused = SSH の鍵で接続できず、パスワード認証も許可されていません。
# On macOS, and elsewhere.
setup-refused-mac = この Mac の公開鍵をマシンに登録してから、もう一度接続してください。
setup-refused-pc = この PC の公開鍵をマシンに登録してから、もう一度接続してください。

## What is to be installed, before it is

setup-confirm-title = インストールの確認
setup-confirm-daemon = Daemon をインストールするマシン
setup-confirm-daemon-note = Daemonは、GashoがAgentを制御するための常駐アプリケーションです。
setup-confirm-windows = Windows のマシンには、SSH で Daemon をインストールできません。
# The machine gasho-hub runs on, which every Daemon connects to.
setup-relay = 中継サーバー
setup-relay-note = Gasho では各Daemonをまとめる中継サーバーが必要です。
# Under the machine picked for the relay server, where it is on Windows. A link to the file follows.
setup-relay-windows = Windows のマシンには、中継サーバーを自分で入れます。次のファイルを、選んだマシンで開いてください。ほかのマシンからつなぐには、そのマシンの Windows ファイアウォールで TCP ポート 7742 を許可します。
# The installation stopped, as nothing answers on the Windows machine picked for the relay server.
setup-relay-windows-off = { $machine } で中継サーバーが動いていません。ダウンロードしたファイルをそのマシンで開いてから、もう一度試してください。
# Beside the machine best for it.
setup-relay-best = おすすめ
setup-relay-find = マシンを検索
setup-relay-none = マシンが見つかりません。
setup-install = インストール
# Over a command, such as “qwen”.
setup-terminal-run = { $machine } の端末で、次のコマンドを実行してください。

## The agents, Git and the GitHub CLI

setup-software-title = 周辺ソフトウェアをインストール
setup-software-none = Claude Code・Codex・Antigravity・Qwen Code のどれか 1 つが必要です。
setup-install-all = 全てにインストール
setup-login = ログイン
# The button that gives Git the person's name and email address.
setup-git-set = 設定
# The button beside it that lists the machines, said as its tooltip.
setup-choose-machine = { $product } のマシンを選ぶ
# The rows of that list.
setup-do-install = { $machine } にインストール
setup-do-login = { $machine } にログイン
setup-do-git = { $machine } で設定
setup-waiting = 待機中
setup-installing = インストール中
setup-failed = 失敗
setup-logged-in = ログイン済み
setup-git-done = 設定済み
setup-optional = 任意
# The machines a product is not on yet, under the button that installs it.
setup-left = 残り { $count } 台
setup-installing-on = { $machines } にインストール中
setup-core-installing = 中継サーバーと Daemon をインストール中
# What was not: 「中継サーバー」, "Daemon", or a product.
setup-not-installed = { $product } を { $machine } にインストールできませんでした。
setup-relay-unreachable = { $host } に接続できません。アドレスと、中継サーバーが動いているかを確かめてください。
# What the relay server was set to before the setup lets nothing in from Tailscale, and is left as it is.
setup-relay-shut-out = { $host } の中継サーバーは、Tailscale からの接続を受け付けていません。そのマシンの ~/.config/gasho/hub.env に GASHO_ALLOW_NETS=lan,tailscale を書き、gasho-hub を起動し直してください。
# Another server answers at the address of the relay server: what was registered there was taken back.
setup-relay-another = { $server } は、選んだ中継サーバーではありません。アドレスを確かめてください。
# Under the one before, where it was not.
setup-daemon-left = { $machine } の Daemon の登録を取り消せませんでした。{ $machine } の端末で Daemon を止めてください。
setup-open = Gasho を開く
# The heading of its page, once there is an agent, and while something is installed there.
setup-quick-title-mac = この Mac で Gasho
setup-quick-title-pc = この PC で Gasho
setup-quick-installing-mac = この Mac にインストール中
setup-quick-installing-pc = この PC にインストール中
# The heading before there is an agent.
setup-quick-agent = エージェントをインストール
# { $count }: how many of the agents, Git and the GitHub CLI.
setup-quick-failed = { $count } つをインストールできませんでした

## The terms agreed to before a product is installed

setup-terms-title = { $product } をインストール
setup-terms-note = 次の規約に同意してインストールします。
setup-terms-on = インストール先：{ $machines }
setup-terms-use = 利用規約
setup-terms-commercial = 商用利用規約
setup-terms-consumer = 消費者向け利用規約
# The tooltip of a link to the terms of a company.
setup-terms-open = { $maker } の{ $terms }を開く
setup-agree = 同意してインストール

## Logging in, and Git

setup-login-title = { $machine } の { $product } にログイン
setup-quick-login = { $product } にログイン
setup-login-next = 次は { $machines } にログインします。
setup-git-title = Git を設定
setup-git-note = この名前とメールアドレスは、コミットに記録されます。
setup-git-on = マシン：{ $machines }
# The name of the person, as Git writes it in their commits.
setup-git-name = 名前
setup-git-email = メールアドレス
setup-git-required = 名前とメールアドレスを入力してください。
setup-git-email-invalid = メールアドレスの形を確かめてください。

## The server the person has already

setup-hub-title = 中継サーバーに接続
setup-hub-address = 中継サーバーのアドレス
setup-hub-required = 中継サーバーのアドレスを入力してください。
setup-hub-invalid = アドレスの形を確かめてください。
