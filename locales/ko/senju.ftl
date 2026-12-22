# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = 보기
senju-level-operate = 제어
senju-level-use = 사용
senju-level-view-note = 화면을 캡처하고 확대해서 봅니다
senju-level-operate-note = 클릭, 입력, 스크롤 등으로 화면을 제어합니다(보기 포함)
senju-session-on = { $session }({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = 화면 권한
senju-ask-view = { $device }의 화면 보기
senju-ask-operate = { $device }의 화면 제어
senju-ask-use = { $device }의 화면 사용
senju-ask-operate-note = 제어에는 보기도 포함됩니다.
senju-ask-held = 지금은 ‘{ $session }’ 세션이 제어하고 있습니다. 이 세션으로 옮기면 그 세션은 더 이상 제어할 수 없습니다.
senju-answer-once = 이번만
senju-answer-once-tip = 이번 한 번만 허용합니다
senju-answer-session = 이 세션 동안
senju-answer-session-view-tip = 이 세션이 끝날 때까지 화면 보기 허용
senju-answer-session-operate-tip = 이 세션이 끝날 때까지 화면 제어 허용
senju-answer-session-use-tip = 이 세션이 끝날 때까지 화면 사용 허용
senju-answer-move = 이 세션으로 옮기기
senju-answer-move-tip = 제어 권한을 이 세션으로 옮깁니다
senju-ask-refuse = 거부
senju-ask-refuse-tip = 거부합니다. 이 세션에서는 다시 묻지 않습니다. 함께 적은 내용은 { $agent }에게 전달됩니다.

## What a session is allowed, on its card on the home

senju-revoke = 허용 취소
senju-grant = 화면 허용
senju-not-revoked = 허용을 취소하지 못했습니다.
senju-connection-lost = 연결이 끊어져 결과를 알 수 없습니다.

## The dialog that allows a session a screen

senju-grant-heading = 화면 허용
senju-grant-note = 선택한 기기의 화면을 이 세션이 끝날 때까지 사용하도록 허용합니다. 세션 카드에서 언제든지 허용을 취소할 수 있습니다.
senju-grant-device = 기기
senju-grant-no-device = Senju가 있는 기기가 없습니다.
senju-grant-device-off = 기기 설정이 ‘{ $policy }’입니다
senju-grant-level = 할 수 있는 일
senju-grant-moves = 지금은 ‘{ $session }’ 세션이 제어하고 있습니다. 허용하면 제어 권한이 이 세션으로 옮겨집니다.
senju-grant-confirm = 허용
senju-grant-move = { $session }에서 옮기기
senju-not-granted = 허용하지 못했습니다.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux(X11)
senju-platform-wayland = Linux(Wayland)
senju-stopped = 중지됨
senju-needs-human = 기기에서 직접 조작 필요
senju-stopped-note = 중지 스위치가 켜져 있습니다. 화면 도구 호출은 모두 거부되며, 허용했던 권한도 사라졌습니다.
senju-operator = 제어 중인 세션: { $session }
senju-policy-heading = 세션에 허용할 작업
senju-policy-off = 허용 안 함
senju-policy-off-note = 어떤 세션도 사용할 수 없으며, 묻지도 않습니다
senju-policy-ask = 항상 묻기
senju-policy-ask-note = 보기와 제어 모두 세션마다 묻습니다
senju-policy-view = 보기 허용
senju-policy-view-note = 보기는 묻지 않고 허용하고, 제어할 때는 묻습니다
senju-policy-operate = 제어 허용
senju-policy-operate-note = 보기와 제어 모두 묻지 않고 허용합니다
