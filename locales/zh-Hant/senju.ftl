# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = 檢視
senju-level-operate = 控制
senju-level-use = 使用
senju-level-view-note = 擷取螢幕畫面並放大查看
senju-level-operate-note = 點按、輸入、捲動等操作（包含檢視）
senju-session-on = { $session }（{ $machine }）

## A question of a session that asks for a screen

senju-ask-heading = 螢幕使用權限
senju-ask-view = 檢視 { $device } 的螢幕
senju-ask-operate = 控制 { $device } 的螢幕
senju-ask-use = 使用 { $device } 的螢幕
senju-ask-operate-note = 控制也包含檢視。
senju-ask-held = 目前由「{ $session }」控制。將控制權移到這個工作階段後，原本的工作階段就無法再控制。
senju-answer-once = 僅此一次
senju-answer-once-tip = 只允許這一次
senju-answer-session = 僅限這個工作階段
senju-answer-session-view-tip = 在這個工作階段期間檢視螢幕
senju-answer-session-operate-tip = 在這個工作階段期間控制螢幕
senju-answer-session-use-tip = 在這個工作階段期間使用螢幕
senju-answer-move = 移到這個工作階段
senju-answer-move-tip = 將控制權移到這個工作階段
senju-ask-refuse = 拒絕
senju-ask-refuse-tip = 拒絕，而且這個工作階段不會再詢問。你一併寫下的內容會傳給 { $agent }。

## What a session is allowed, on its card on the home

senju-revoke = 撤銷
senju-grant = 允許使用螢幕
senju-not-revoked = 無法撤銷。
senju-connection-lost = 連線已中斷，無法確認結果。

## The dialog that allows a session a screen

senju-grant-heading = 允許使用螢幕
senju-grant-note = 讓這個工作階段使用你所選裝置的螢幕，直到工作階段結束。你可以隨時在工作階段的卡片上撤銷。
senju-grant-device = 裝置
senju-grant-no-device = 目前沒有 Senju 裝置。
senju-grant-device-off = 裝置目前設為「{ $policy }」
senju-grant-level = 可以做的事
senju-grant-moves = 目前由「{ $session }」控制。允許後，控制權會移到這個工作階段。
senju-grant-confirm = 允許
senju-grant-move = 從 { $session } 移過來
senju-not-granted = 無法允許。

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux（X11）
senju-platform-wayland = Linux（Wayland）
senju-stopped = 已停止
senju-needs-human = 需要到裝置前操作
senju-stopped-note = 停止開關已開啟。所有對螢幕工具的呼叫都會遭到拒絕，先前授予的權限也已失效。
senju-operator = 控制中的工作階段：{ $session }
senju-policy-heading = 工作階段可以做的事
senju-policy-off = 不允許
senju-policy-off-note = 任何工作階段都不能使用，也不會詢問
senju-policy-ask = 每次都詢問
senju-policy-ask-note = 不論檢視或控制，都會在每個工作階段中詢問
senju-policy-view = 允許檢視
senju-policy-view-note = 檢視時不詢問，控制時才詢問
senju-policy-operate = 允許控制
senju-policy-operate-note = 檢視和控制都直接允許，不詢問
