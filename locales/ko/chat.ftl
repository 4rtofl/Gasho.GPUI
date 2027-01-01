# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = 새 채팅
chat-today = 오늘
chat-yesterday = 어제
chat-earlier = 이전
chat-none = 아직 채팅이 없습니다.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Just Chat의 내장 화면을 사용할 수 없습니다.
chat-connecting = Gasho 서버에 연결되기를 기다리는 중…
chat-missing = 이 채팅을 찾을 수 없습니다. 삭제되었거나 해당 작업 서버가 오프라인입니다.

## The first screen of a new chat

chat-start-with = { $agent } 채팅 시작
chat-starting = 시작하는 중…
chat-runs-on = { $server }에서 실행 ·{ " " }
chat-change-server = 설정에서 변경

## The chat open

chat-saving-name = 저장 중…
chat-rename-tip = 이름 변경
chat-delete-ends = 세션도 종료됩니다.
chat-offline = { $server }이(가) 오프라인입니다. 다시 연결되면 이어서 대화할 수 있습니다.
chat-not-started = 이 채팅의 세션이 아직 시작되지 않았습니다.
chat-start = 시작
chat-not-reopened = 이 채팅의 대화를 다시 열지 못했습니다.
chat-open-again = 다시 시도
chat-start-another = 새 채팅 시작
chat-waiting-session = 세션을 기다리는 중…
chat-reopening = 대화를 다시 여는 중…
chat-keep-session = 목록에 세션 저장

## Why no chat can be started

chat-server-outdated = { $server }의 gasho-daemon은 채팅을 시작할 수 없습니다. gasho-daemon을 업데이트하세요.
chat-server-part-stopped = { $server }에서 Just Chat이 실행되고 있지 않습니다.
chat-open-plugins = ‘플러그인’ 화면 열기
chat-server-cannot = 이 작업 서버에서는 채팅을 시작할 수 없습니다.
chat-no-server = 채팅을 시작할 수 있는 작업 서버가 없습니다. 채팅을 지원하는 gasho-daemon으로 업데이트하세요.
chat-daemon-cannot = 이 gasho-daemon은 채팅을 시작할 수 없습니다.
chat-part-stopped = Just Chat의 데몬 구성 요소가 실행되고 있지 않습니다.
chat-agent-outdated = 이 작업 서버의 gasho-daemon은 이 에이전트를 시작할 수 없습니다.
chat-agent-not-installed = 이 작업 서버에 설치되어 있지 않습니다.
chat-agent-logged-out = 로그인이 필요합니다.
chat-agent-cannot = 이 작업 서버에서는 시작할 수 없습니다.
chat-agent-no-chats = 이 작업 서버의 gasho-daemon은 이 에이전트의 채팅을 지원하지 않습니다.

## What went wrong

chat-unknown-reason = 이유를 알 수 없습니다.
chat-no-session-id = 세션 ID를 받지 못했습니다.
chat-session-missing = 재개한 세션을 찾을 수 없습니다.
chat-session-ended = 채팅 세션을 종료했습니다.
chat-session-not-ended = 세션을 종료하지 못했습니다: { $error }
chat-session-not-kept = 세션을 채팅 목록에 저장하지 못했습니다: { $error }
chat-launched-not-kept = 세션은 시작했지만 채팅 목록에 저장하지 못했습니다: { $error }
chat-resumed-not-kept = 대화는 재개했지만 채팅 목록에 저장하지 못했습니다: { $error }
chat-setting-not-kept = 저장하지 못했습니다: { $why }
chat-value-not-saved = 값을 저장하지 못했습니다.
chat-answer-unread = Just Chat의 응답을 읽지 못했습니다. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = 채팅 만들기
chat-log-attach = 채팅의 세션 저장
chat-log-rename = 채팅 이름 변경
chat-log-delete = 채팅 삭제

## Just Chat's settings

chat-settings-server = 작업 서버
chat-settings-server-note = 새 채팅은 이 작업 서버에서 시작됩니다. 기존 채팅은 만들어진 작업 서버에서 계속 실행됩니다.
chat-settings-offline = { $server }(오프라인)
