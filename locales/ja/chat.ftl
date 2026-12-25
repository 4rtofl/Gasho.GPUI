# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = 新しいチャット
chat-today = 今日
chat-yesterday = 昨日
chat-earlier = それより前
chat-none = チャットはまだありません。
# { $name }: a working server or an agent. { $problem }: a sentence.
chat-problem-of = { $name }：{ $problem }

## In place of a chat

chat-unavailable = Just Chat の組み込み画面を利用できません。
chat-connecting = Gasho サーバーへの接続を待っています…
chat-missing = このチャットは見つかりません。削除されたか、その working server がオフラインです。

## The first screen of a new chat

# { $agent }: such as Claude or GPT.
chat-start-with = { $agent } でチャットを始める
chat-starting = 起動しています…
# { $server }: a working server's name. A link follows on the line: chat-change-server.
chat-runs-on = { $server } で動きます ·{ " " }
chat-change-server = 設定で変える

## The chat open

chat-saving-name = 保存しています…
chat-rename-tip = 名前を変える
chat-delete-ends = セッションも終了します。
# { $server }: a working server's name.
chat-offline = { $server } はオフラインです。つながると、続きから会話できます。
chat-not-started = このチャットのセッションは、まだ起動していません。
chat-start = 起動する
chat-not-reopened = このチャットの会話を、続きから開けませんでした。
chat-open-again = もう一度開く
chat-start-another = 新しいチャットを始める
chat-waiting-session = セッションを待っています…
chat-reopening = 会話を続きから開いています…
# Tries again to keep the session with its chat in the list.
chat-keep-session = セッションを一覧に覚える

## Why no chat can be started

# { $server }: a working server's name.
chat-server-outdated = { $server } の gasho-daemon はチャットを起動できません。gasho-daemon を更新してください。
chat-server-part-stopped = { $server } で Just Chat が動いていません。
# The button beside it, in the band over the page.
chat-open-plugins = プラグインを開く
chat-server-cannot = この working server ではチャットを起動できません。
chat-no-server = チャットを起動できる working server がありません。チャットに対応した gasho-daemon に更新してください。
chat-daemon-cannot = この gasho-daemon はチャットを起動できません。
chat-part-stopped = Just Chat の daemon の部分が動いていません。
# After an agent's name (chat-problem-of).
chat-agent-outdated = この working server の gasho-daemon は、このエージェントを起動できません。
chat-agent-not-installed = この working server に入っていません。
chat-agent-logged-out = ログインが要ります。
chat-agent-cannot = この working server では起動できません。
chat-agent-no-chats = この working server の gasho-daemon は、このエージェントのチャットに対応していません。

## What went wrong

chat-unknown-reason = 理由は不明です。
chat-no-session-id = セッションの ID が返りませんでした。
chat-session-missing = 再開したセッションが見つかりません。
chat-session-ended = チャットのセッションを終了しました。
chat-session-not-ended = セッションを終了できませんでした：{ $error }
chat-session-not-kept = セッションをチャットの一覧に覚えられませんでした：{ $error }
chat-launched-not-kept = セッションは起動しましたが、チャットの一覧に覚えられませんでした：{ $error }
chat-resumed-not-kept = 会話は再開しましたが、チャットの一覧に覚えられませんでした：{ $error }
# A setting of Just Chat. { $why } may be chat-value-not-saved.
chat-setting-not-kept = 覚えられませんでした：{ $why }
chat-value-not-saved = 値を保存できませんでした。
chat-answer-unread = Just Chat の応答を読み取れませんでした。{ $error }

## What gasho-daemon's log of operations says was done

chat-log-create = チャットを作る
chat-log-attach = チャットのセッションを覚える
chat-log-rename = チャットの名前を変える
chat-log-delete = チャットを削除する

## Just Chat's settings

chat-settings-server = working server
chat-settings-server-note = 新しいチャットを、この working server で起動する。今あるチャットは、作った working server で動き続ける。
# { $server }: a working server's name.
chat-settings-offline = { $server }（オフライン）
