# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

# The levels: only looking at the screen, or using the mouse and the keyboard too; and one this app does not know.
senju-level-view = 見る
senju-level-operate = 操作する
senju-level-use = 使う
senju-level-view-note = 画面を撮り、拡大して見ます
senju-level-operate-note = 押す・打つ・スクロールなど、画面を操作します（見るのも含む）
# { $session }: a session’s name, and { $machine } its working server’s.
senju-session-on = { $session }（{ $machine }）

## A question of a session that asks for a screen

senju-ask-heading = 画面の許可
senju-ask-view = { $device } の画面を見る
senju-ask-operate = { $device } の画面を操作する
senju-ask-use = { $device } の画面を使う
senju-ask-operate-note = 操作するには、見るのも含みます。
senju-ask-held = 今は「{ $session }」が操作しています。このセッションに移すと、あちらは操作できなくなります。
# The answers, each with what it says under the pointer.
senju-answer-once = 今回だけ
senju-answer-once-tip = この 1 回だけ許します
senju-answer-session = このセッションのあいだ
senju-answer-session-view-tip = このセッションのあいだ、画面を見る
senju-answer-session-operate-tip = このセッションのあいだ、画面を操作する
senju-answer-session-use-tip = このセッションのあいだ、画面を使う
senju-answer-move = このセッションに移す
senju-answer-move-tip = 操作する許可を、このセッションに移します
senju-ask-refuse = 断る
senju-ask-refuse-tip = 断ります。このセッションでは聞き直しません。添えた文は { $agent } に伝わります

## What a session is allowed, on its card on the home

senju-revoke = やめさせる
# The button that opens the dialog below.
senju-grant = 画面を許す
senju-not-revoked = やめさせられませんでした。
senju-connection-lost = 接続が切れたため、確かめられませんでした。

## The dialog that allows a session a screen

senju-grant-heading = 画面を許す
senju-grant-note = このセッションのあいだ、選んだ端末の画面を使わせます。セッションのカードから、いつでもやめさせられます。
senju-grant-device = 端末
senju-grant-no-device = Senju の端末がありません。
# { $policy }: one of the settings below, such as senju-policy-off.
senju-grant-device-off = 端末の設定が「{ $policy }」です
senju-grant-level = できること
senju-grant-moves = 今は「{ $session }」が操作しています。許すと、このセッションに移ります。
senju-grant-confirm = 許す
senju-grant-move = { $session } から移す
senju-not-granted = 許せませんでした。

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux（X11）
senju-platform-wayland = Linux（Wayland）
# How it stands, beside common-offline and common-connected.
senju-stopped = 止まっています
senju-needs-human = 人の操作が要ります
senju-stopped-note = 止めるスイッチが入っています。画面の道具の呼び出しはすべて断り、許可も消えました。
# { $session } is drawn brighter.
senju-operator = 操作しているセッション：{ $session }
senju-policy-heading = セッションに許すこと
senju-policy-off = 使わせない
senju-policy-off-note = どのセッションにも使わせません。聞きもしません
senju-policy-ask = 毎回聞く
senju-policy-ask-note = 見るのも操作するのも、セッションごとに聞きます
senju-policy-view = 見るのは聞かない
senju-policy-view-note = 見るのは聞かずに許し、操作するときは聞きます
senju-policy-operate = 聞かずに操作させる
senju-policy-operate-note = 見るのも操作するのも、聞かずに許します
