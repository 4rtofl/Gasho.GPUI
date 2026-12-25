# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = 완료
turns-state-ask = 질문
turns-state-wait = 확인 대기
turns-state-working = 작업 중
turns-state-progress = 진행 중
turns-state-post = 게시

## What the message box says while it is empty

turns-placeholder-reaction = 언제 무엇을 할지 입력
turns-placeholder-next = 이어서 프롬프트 보내기
turns-placeholder-next-number = 보내면 { $turn }번째 턴이 시작되고 최신 턴으로 이동합니다
turns-placeholder-interrupt = 작업 중에 프롬프트 보내기
turns-placeholder-interrupt-number = 보내면 { $turn }번째 턴의 작업에 추가됩니다
turns-placeholder-after-work = 이 작업이 끝난 뒤 보낼 프롬프트
turns-placeholder-after-work-number = 보내면 이 작업이 끝난 뒤 { $turn }번째 턴이 시작됩니다

## The button to the latest turn, over the message box

turns-latest = 최신(턴 { $turn })으로 돌아가기
turns-latest-working = 턴 { $turn } 작업 중 · 보기
turns-latest-waiting = 턴 { $turn } 확인 대기 · 보기
turns-latest-ask = 턴 { $turn } 질문 있음 · 보기
turns-latest-done = 턴 { $turn } 완료 · 보기

## The row of the turns, and what shows over one the pointer is on

turns-earlier = 이전 { $count }개
turns-preview = 턴 { $turn } · { $from } → { $to }
turns-preview-state = 턴 { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = 나: { $prompt }

## The list of the turns

turns-list = 목록
turns-list-all = 턴 { $count }개, 최신순
turns-list-found = 턴 { $count }개
turns-list-none = 일치하는 턴이 없습니다
turns-list-gap = — { $from }부터 { $to }까지 활동 없음

## A turn's page

turns-heading = 턴 { $turn } · 나
turns-heading-at = 턴 { $turn } · 나 · { $time }
turns-heading-post = 턴 { $turn } · { $name } 실행됨 · { $time }
turns-post-event = 이벤트: { $event }
turns-post-ran = { $name } 실행됨
turns-answers-ask = { $turn }번째 턴의 질문에 대한 답변
turns-answered-by = 내 답변: ‘{ $prompt }’(턴 { $turn })
turns-took = { $time } · { $minutes }분
turns-added = 추가
turns-added-at = 추가 · { $time }에 전달됨
turns-stop-hook = Stop hook으로 계속됨
turns-steps-hidden = 표시하지 않음: 중간 메시지 { $said }개, 도구 호출 { $tools }회
turns-steps-show = 중간 메시지 보기
turns-steps-hide = 숨기기

## A turn just sent, or under way

turns-sent-sending = 보내는 중…
turns-sent-starting = 작업을 시작하는 중…
turns-working-tool = 작업 중 · { $call }번째 도구 호출
turns-answer-comes = 작업이 끝나면 여기에 응답이 표시됩니다.
turns-waiting = 확인을 기다리는 중
turns-waiting-tip = 입력창에서 답변하세요

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = { $what } 허용
turns-answer-always = { $what } 항상 허용
turns-answer-deny = { $what } 거부
turns-answer-question = 질문에 답변: { $what }
turns-answer-approve = 계획 승인
turns-answer-revise = 계획 수정 요청: { $what }

## Skills

turns-skill = 스킬
turns-skill-started = { $skill } 시작됨
turns-skills-used = 사용한 스킬
turns-skill-by-person = 직접 입력함
turns-skill-by-claude = Claude가 사용함
turns-skill-args = 인수
turns-skill-tools = 실행 중 도구 호출 { $count }회
turns-skill-using = { $skill } 사용 중
turns-skill-using-since = { $skill } 사용 중 · { $time }부터

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = 생성 중
turns-reply-complete = 완료
turns-reply-error = 오류
turns-reply-cancelled = 중단됨
turns-working-since = 작업 중 · { $time }부터
turns-reply-haiku = Haiku가 붙인 제목
turns-reply-regenerate = 다시 생성
turns-reply-not-regenerated = 응답을 다시 생성하지 못했습니다: { $error }
turns-reply-not-sent = 프롬프트를 보내지 못했습니다.
turns-reply-maybe-sent = 프롬프트가 전송되었는지 알 수 없습니다. 대화에 없으면 다시 시도하세요.
turns-cvp = CVP({ $tier })
turns-cvp-account = 계정 설정에서 CVP가 켜져 있음
turns-cvp-on = CVP 켜짐

## What the agent does while it works

turns-now = 현재 상황
turns-awaiting-what = 기다리는 것
turns-awaiting-then = 끝난 뒤
turns-told = 작성한 내용
turns-activity-empty = 아직 한 일이 없습니다
turns-activity-waiting = 대기 중
turns-activity-more = 그 외 작업 { $count }개
turns-activity-less = 접기

## Its steps, and the tool calls in them

turns-steps = 단계
turns-steps-done = { $count }개 중 { $done }개 완료
turns-waiting-steps = 단계
turns-waiting-steps-at = 단계 { $step } / { $steps }
turns-step-tools = 도구 호출 { $count }회
turns-step-errors = 오류 { $count }개
turns-step-running = 실행 중
turns-step-success = 성공
turns-step-error = 오류
turns-step-stopped = 중지됨
turns-step-no-result = 결과 없음
turns-step-said = 중간 메시지
turns-step-args = 인수
turns-step-no-args = (없음)

## What runs in the background

turns-background = 백그라운드에서 실행 중
turns-background-still = 계속 실행 중
turns-task-monitor = 모니터
turns-task-agent = 서브에이전트
turns-task-workflow = 워크플로
turns-task-shell = 셸
turns-task-since = { $time }째
turns-task-stop = 중지
turns-task-stopping = 중지하는 중…
turns-task-stop-tip = Claude Code의 작업 목록에서 중지하고, 중지했다는 사실을 Claude에게 전달합니다
