# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = 기본값({ $model })
composer-model-default-note = Claude Code의 기본(권장) 모델
composer-model-opus-note = 복잡한 작업과 일상 작업에 모두 적합
composer-model-fable-note = 가장 어려운 문제에 적합
composer-model-sonnet-note = 간단한 작업을 효율적으로
composer-model-haiku-note = 짧은 질문에 가장 빠르게 응답
composer-model-now = 현재 모델
composer-model-api-note = API 연결의 모델(전환할 수 없음)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = 다른 모델
composer-switches-on-send = 보낼 때 전환합니다
composer-switches-on-send-simplify = 보낼 때 전환합니다(응답 간소화: 켬)
composer-switches-on-send-to = 보낼 때 { $names }(으)로 전환합니다
composer-effort-low = 속도 우선
composer-effort-medium = 표준
composer-effort-high = 깊이 생각
composer-effort-xhigh = 더 깊이 생각
composer-effort-max = 최대한 깊이 생각
composer-effort-and-ultracode = Effort 및 Ultracode
composer-tools-heading = 도구
composer-tools-both = Ultracode 및 Fast
composer-tools-simplify = 응답 간소화
composer-tools-simplify-on = 응답 간소화(켬)
composer-tools-goal = 목표
composer-tools-goal-about = 다음 메시지를 목표로 설정

## The message box

composer-placeholder = 에이전트에게 보낼 프롬프트 입력…
composer-chat-placeholder = 메시지 입력…
composer-read-only = Gasho에서는 이 세션에 입력할 수 없습니다
composer-shell = 셸
composer-shell-tip = ‘!’로 시작하는 입력은 Claude Code의 셸 모드에서 셸 명령으로 실행됩니다
composer-send = 보내기
composer-send-run = 실행
composer-send-schedule = 예약
composer-send-stop = 중지(Esc)
composer-session-starting = 세션이 시작되기를 기다리는 중…
composer-session-ended = 이 세션은 종료되었습니다

## The line under the message box

composer-hint-send = { $keys }로 보내기
composer-hint-run = { $keys }로 셸 명령 실행
composer-hint-break = { $keys }로 줄바꿈
composer-hint-not-started-here = Gasho에서 시작한 세션이 아니므로 보낼 수 없습니다
composer-too-long = 메시지가 너무 깁니다. 20,000자 이하로 줄이세요.
composer-waiting-to-send = 보낼 메시지 { $count }개가 대기 중입니다. 작업이 끝나면 순서대로 보냅니다.
composer-waiting-elsewhere = 이 요청에는 Gasho에서 답변할 수 없습니다. 터미널이나 공식 앱에서 답변하세요.
composer-unsent = 연결이 끊어져 마지막 프롬프트가 전달되었는지 알 수 없습니다.
composer-unsent-put-back = 입력창으로 되돌리기
composer-unsent-put-back-of = 입력창으로 되돌리기({ $count }개 남음)
composer-session-no-model = 이 세션에서는 모델을 전환할 수 없습니다.
composer-session-no-effort = 이 세션에서는 Effort를 전환할 수 없습니다.
composer-session-no-ultracode = 이 세션에서는 Ultracode를 사용할 수 없습니다.
composer-session-no-fast = 이 세션에서는 Fast를 사용할 수 없습니다.
composer-model-no-model = 현재 모델에서는 모델을 전환할 수 없습니다.
composer-model-no-effort = 현재 모델에서는 Effort를 전환할 수 없습니다.
composer-model-no-ultracode = 현재 모델에서는 Ultracode를 사용할 수 없습니다.
composer-model-no-fast = 현재 모델에서는 Fast를 사용할 수 없습니다.

## Attachments (src/attachment.rs)

composer-attach = 파일 첨부
composer-plus-tip = 파일 첨부 등
composer-drop = 놓아서 첨부
composer-attach-not-to-shell = 셸 명령에는 파일을 첨부할 수 없습니다
composer-attach-shell = 셸 명령에는 파일을 첨부할 수 없습니다.
composer-attach-shell-remove = 셸 명령에는 파일을 첨부할 수 없습니다. 첨부 파일을 제거하세요.
composer-attach-too-many = 파일은 { $count }개까지 첨부할 수 있습니다
composer-attach-too-large = { $name }: { $size } MB를 초과합니다
composer-attach-too-large-together = 파일은 모두 합쳐 { $size } MB까지 첨부할 수 있습니다
composer-attach-too-large-to-send = 파일은 모두 합쳐 { $size } MB까지 첨부할 수 있습니다.
composer-attach-unreadable = { $name } 파일을 읽지 못했습니다: { $error }
composer-attach-folder = { $name }: 폴더는 첨부할 수 없습니다
composer-attach-not-a-file = { $name }: 일반 파일이 아니므로 첨부할 수 없습니다
composer-attach-problems = { $first }(외 { $count }개)

## What was sent and waits, at the top of the message box

composer-waiting-heading = 보낸 프롬프트 { $count }개
composer-waiting-cancel = 취소
composer-waiting-sending = 보내는 중…
composer-waiting-until-done = 작업이 끝나면 보냅니다
composer-waiting-until-done-turn = 작업이 끝나면 보냅니다 · { $turn }번째 턴이 됩니다
composer-waiting-for-step = 현재 단계가 끝나면 전달됩니다 · 취소할 수 없습니다
composer-waiting-until-step = 현재 단계가 끝나면 전달됩니다
composer-waiting-for-answer = 요청에 답변하면 전달됩니다
composer-waiting-to-join = 앞 프롬프트의 작업에 합쳐집니다

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = 메시지 예약
composer-schedule-at = { $date } { $hour }:{ $minute }
composer-schedule-sending = { $time }에 전송({ $left })
composer-schedule-soon = 곧
composer-schedule-in-minutes = { $count }분 후
composer-schedule-in-hours = { $count }시간 후
composer-schedule-in-hours-minutes = { $hours }시간 { $minutes }분 후
composer-schedule-in-days = { $count }일 후
composer-schedule-in-days-hours = { $days }일 { $hours }시간 후
composer-schedule-sends-note = { $sending }. 이 화면을 닫아 두어도 전송됩니다.
composer-schedule-failed = { $time }에 예약한 메시지를 보내지 못했습니다
composer-schedule-change = 변경
composer-schedule-cancel = 취소
composer-schedule-dismiss = 지우기
composer-schedule-no-files = 첨부 파일이 있는 메시지는 예약할 수 없습니다. 첨부 파일을 제거하거나 ‘예약 안 함’을 선택하세요.
composer-schedule-no-goal = 목표는 예약할 수 없습니다. 목표를 끄거나 ‘예약 안 함’을 선택하세요.
composer-schedule-past = 보낼 시간이 지났습니다. 다른 시간을 선택하세요.
composer-schedule-not-kept = 예약하지 못했습니다.
composer-schedule-not-canceled = 취소하지 못했습니다.
composer-schedule-heading = 메시지 예약
composer-schedule-edit-heading = 예약 시간 변경
composer-schedule-time = 시간
composer-schedule-pick-later = 지난 시간은 선택할 수 없습니다.
composer-schedule-confirm = 확인
composer-schedule-not-changed = 시간을 변경하지 못했습니다.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = 턴 { $turn } · { $heading }
composer-next-if-stopped = 답변하지 않고 중지하면, 보내 둔 프롬프트 중 첫 번째가 다음 프롬프트가 됩니다
composer-next-if-denied = 거부하면, 보내 둔 프롬프트 중 첫 번째가 다음 프롬프트가 됩니다

## A permission request

composer-permission-heading = 권한 요청
composer-permission-input = 입력
composer-permission-allow = 허용
composer-permission-always = 항상 허용({ $what })
composer-permission-always-tip = 앞으로 묻지 않고 허용합니다: { $what }
composer-permission-deny = 거부
composer-permission-deny-claude = Claude가 작업을 중지하고 다음 프롬프트를 기다립니다
composer-permission-deny-agent = 거부했다는 사실을 { $agent }에게 전달하고, { $agent }이(가) 이에 따라 응답합니다
composer-permission-old-daemon = 이 작업 서버의 gasho-daemon이 오래되어 Gasho에서 답변할 수 없습니다. 터미널이나 공식 앱에서 답변하세요.

## A question

composer-question-from = { $agent }의 질문
composer-question-many = 여러 개 선택할 수 있습니다
composer-question-as-message = 이 질문에는 Gasho에서 직접 답변할 수 없습니다. 답변하면 터미널의 질문을 닫고, 답변을 다음 메시지로 Claude에게 보냅니다.
composer-question-answered = { $total }개 중 { $answered }개 답변함
composer-question-sent = 보냈습니다
composer-question-answer = 답변
composer-question-answer-all = 모든 질문에 답변하세요
composer-question-stop = 답변하지 않고 중지
composer-question-stop-claude = 질문에 답변하지 않고 Claude의 작업을 중지합니다. Claude는 다음 프롬프트를 기다립니다.
composer-question-stop-agent = 질문에 답변하지 않고 { $agent }에게 차례를 넘깁니다
composer-question-bubble = ✋ 질문

## A question to answer in the terminal

composer-terminal-badge = 터미널에서 답변
composer-terminal-expired = 질문 시간이 초과되어 더 이상 Gasho에서 답변할 수 없습니다. 터미널에서 답변하세요.
composer-terminal-undelivered = 이 질문은 Gasho에 전달되지 않아 여기에서 답변할 수 없습니다. 터미널에서 답변하세요.
composer-terminal-unanswerable = 이 질문은 더 이상 Gasho에서 답변할 수 없습니다. 터미널에서 답변하세요.
composer-terminal-attach = 작업 서버에서 이 명령을 실행하면 이 세션의 터미널이 열립니다(나가려면 Ctrl+]).
composer-terminal-list = 작업 서버에서 이 명령을 실행하면 세션의 터미널 목록이 표시됩니다.
composer-terminal-pick = 목록에서 이 세션의 폴더({ $folder })에 해당하는 이름을 찾아 { $command } 명령으로 여세요(나가려면 Ctrl+]).
composer-terminal-pick-command = gasho-daemon attach <이름>
composer-open-official-app = 공식 앱에서 열기

## A plan to approve

composer-plan-heading = 계획 승인
composer-plan-question = { $agent }이(가) 계획을 세웠습니다. 이 계획으로 진행하시겠습니까?
composer-plan-auto = 예, auto 모드로 진행
composer-plan-edits = 예, 편집은 매번 승인
composer-plan-edits-tip = 파일을 편집할 때마다 권한을 요청합니다
composer-plan-revise = 고칠 점 알려 주기
composer-plan-send = 보내기
composer-plan-stop = 중지
composer-plan-stop-tip = 계획을 승인하지 않고 Claude의 작업을 중지합니다. Claude는 다음 프롬프트를 기다립니다.

## The work running in the background

composer-background-heading = 백그라운드에서 실행 중
composer-background-show = 백그라운드에서 실행 중인 항목 표시
composer-background-hide = 백그라운드에서 실행 중인 항목 숨기기
composer-background-stop = 중지
composer-background-stop-tip = Claude Code의 작업 목록에서 중지합니다. 중지했다는 사실은 Claude에게 전달됩니다.
composer-background-stop-all = 모두 중지
composer-background-stop-all-tip = 백그라운드에서 실행 중인 항목을 모두 중지합니다
composer-background-stopping = 중지하는 중…

## A paused session coming back

composer-resuming = { $agent } 재개 중입니다.
composer-not-resumed = 재개하지 못했습니다: { $error }
composer-resume-again = 다시 시도
