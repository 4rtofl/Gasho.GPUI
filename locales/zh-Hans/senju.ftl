# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = 查看
senju-level-operate = 控制
senju-level-use = 使用
senju-level-view-note = 截取屏幕并放大查看
senju-level-operate-note = 点击、输入、滚动等（包括查看）
senju-session-on = { $session }（{ $machine }）

## A question of a session that asks for a screen

senju-ask-heading = 屏幕权限
senju-ask-view = 查看 { $device } 的屏幕
senju-ask-operate = 控制 { $device } 的屏幕
senju-ask-use = 使用 { $device } 的屏幕
senju-ask-operate-note = 控制权限包含查看权限。
senju-ask-held = 当前由“{ $session }”控制。如果将控制权转移到此会话，对方将无法继续控制。
senju-answer-once = 仅此一次
senju-answer-once-tip = 仅允许这一次
senju-answer-session = 本次会话期间
senju-answer-session-view-tip = 在此会话结束前，允许查看屏幕
senju-answer-session-operate-tip = 在此会话结束前，允许控制屏幕
senju-answer-session-use-tip = 在此会话结束前，允许使用屏幕
senju-answer-move = 转移到此会话
senju-answer-move-tip = 将控制权转移到此会话
senju-ask-refuse = 拒绝
senju-ask-refuse-tip = 拒绝，且在此会话中不再询问。你附上的文字会转达给 { $agent }。

## What a session is allowed, on its card on the home

senju-revoke = 撤销权限
senju-grant = 允许使用屏幕
senju-not-revoked = 无法撤销权限。
senju-connection-lost = 连接已断开，结果未知。

## The dialog that allows a session a screen

senju-grant-heading = 允许使用屏幕
senju-grant-note = 允许此会话在结束前使用所选设备的屏幕。你可以随时在会话的卡片上撤销权限。
senju-grant-device = 设备
senju-grant-no-device = 没有装有 Senju 的设备。
senju-grant-device-off = 该设备的设置为“{ $policy }”
senju-grant-level = 允许的操作
senju-grant-moves = 当前由“{ $session }”控制。如果允许，控制权将转移到此会话。
senju-grant-confirm = 允许
senju-grant-move = 从 { $session } 转移
senju-not-granted = 无法授予权限。

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux（X11）
senju-platform-wayland = Linux（Wayland）
senju-stopped = 已停止
senju-needs-human = 需要你在设备上操作
senju-stopped-note = 停止开关已打开。对屏幕工具的所有调用都会被拒绝，此前的许可也已失效。
senju-operator = 正在控制的会话：{ $session }
senju-policy-heading = 允许会话执行的操作
senju-policy-off = 不允许
senju-policy-off-note = 任何会话都不能使用，也不会询问
senju-policy-ask = 每次询问
senju-policy-ask-note = 无论查看还是控制，每个会话都会询问
senju-policy-view = 允许查看
senju-policy-view-note = 查看无需询问，控制时会询问
senju-policy-operate = 允许控制
senju-policy-operate-note = 查看和控制都无需询问
