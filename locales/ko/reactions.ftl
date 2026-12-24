# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = 자동화
reactions-automations-list = 모든 자동화
reactions-automations-none = 자동화가 없습니다. 세션에서 ‘PR에 리뷰가 달리면 /auto-review-triage를 실행해 줘’처럼 요청하면 만들어집니다.
reactions-with-chrome = Chrome 사용
reactions-with-chrome-tip = 시작하는 세션에서 Claude in Chrome을 사용할 수 있습니다
reactions-draft = 초안(언제 무엇을 할지 아직 정하지 않음)
reactions-conditions = 조건: { $conditions }
reactions-folder-undecided = 아직 정하지 않음
reactions-prompt = 프롬프트
reactions-working-server = 작업 서버
reactions-last-run = 마지막 실행
reactions-never-ran = 없음

## The list of the Reactions

reactions-new = 새 Reaction
reactions-group-draft = 초안
reactions-group-enabled = 활성
reactions-group-paused = 일시 중지됨
reactions-enabled = 활성
reactions-paused = 일시 중지됨
reactions-none-yet = 아직 Reaction이 없습니다
reactions-none-yet-how = 이모지와 이름을 정해 만든 다음, 이어지는 대화에서 언제 무엇을 할지 정합니다.
reactions-older-daemon = { $names }의 gasho-daemon이 오래되어 해당 자동화는 여기에 표시되지 않습니다. gasho-daemon을 업데이트하면 Reaction으로 표시됩니다.

## A Reaction and its conversation

reactions-not-found = 이 Reaction을 찾을 수 없습니다. 삭제되었거나 해당 작업 서버가 오프라인입니다.
reactions-chat-preparing = 대화를 준비하는 중…
reactions-chat-failed = 대화를 준비하지 못했습니다.
reactions-offline = { $server }이(가) 오프라인입니다. 다시 연결되면 이어서 대화할 수 있습니다.
reactions-intro-draft = 이 대화에서 언제 무엇을 할지 정합니다. 예를 들어 ‘4rtofl/Gasho.Epic의 PR에 변경 요청 리뷰가 달리면, 그 worktree에서 /auto-review-triage를 실행해 줘’라고 적어 보세요.
reactions-intro = 이 대화에서 이벤트, 조건, 프롬프트를 변경하거나 일시 중지할 수 있습니다. 실행 결과는 매번 여기에 게시됩니다.
reactions-pause = 일시 중지
reactions-resume = 재개
reactions-resume-undecided = 언제 무엇을 할지 정하면 켤 수 있습니다
reactions-run-now = 지금 실행
reactions-run-undecided = 언제 무엇을 할지 정하면 실행할 수 있습니다
reactions-run-needs-pr = PR 브랜치의 worktree에서 실행되는 Reaction이라, 대상 PR 없이는 지금 실행할 수 없습니다
reactions-run-needs-session = 중지된 세션의 폴더에서 실행되는 Reaction이라, 대상 세션 없이는 지금 실행할 수 없습니다
reactions-edit = 이름과 이모지 변경
reactions-delete-note = 대화도 삭제됩니다.

## Its dialog

reactions-new-note = 사이드바와 목록에 표시할 이모지와 이름을 정합니다. 언제 무엇을 할지는 만든 뒤 대화에서 정합니다.
reactions-edit-note = 사이드바와 목록에 표시되는 이모지와 이름을 변경합니다.
reactions-emoji = 아이콘 이모지
reactions-no-emoji = 이모지 없음(이름의 첫 글자)
reactions-create = 만들기
reactions-creating = 만드는 중…
reactions-name-empty = 이름을 입력하세요.
reactions-name-long = 이름은 { $max }자까지 입력할 수 있습니다.
reactions-name-taken = 이 작업 서버에 같은 이름의 Reaction이 이미 있습니다.
reactions-not-created = 만들지 못했습니다.
reactions-not-run = 실행하지 못했습니다.

## What starts it (src/automation.rs)

reactions-when-review = { $repo }의 PR에 리뷰가 달리면
reactions-when-checks = { $repo }의 PR에서 CI가 끝나면
reactions-when-comment-issue = { $repo }의 이슈에 댓글이 달리면
reactions-when-comment-pr = { $repo }의 PR에 댓글이 달리면
reactions-when-comment = { $repo }의 이슈나 PR에 댓글이 달리면
reactions-when-review-request = { $repo }의 PR에 리뷰가 요청되면
reactions-when-days = 매주 { $days }요일 { $time }
reactions-when-every-day = 매일 { $time }
reactions-when-stopped-question = 세션이 질문을 남기고 중지되면
reactions-when-stopped-ended = 세션이 턴을 마치면
reactions-when-stopped-either = 세션이 질문을 남기고 중지되거나 턴을 마치면
reactions-when-stopped = 세션이 중지되면
reactions-when-unknown = 이 버전의 Gasho에서 읽을 수 없는 트리거
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = PR 브랜치의 worktree
reactions-folder-of-stopped = 중지된 세션의 폴더

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = { $author }의 리뷰
reactions-if-approved = 승인 리뷰
reactions-if-changes-requested = 변경 요청 리뷰
reactions-if-commented = 댓글 리뷰
reactions-if-verdict = { $state } 리뷰
reactions-if-body = 본문에 ‘{ $body }’ 포함
reactions-if-success = 검사 통과
reactions-if-failure = 검사 실패
reactions-if-result = 검사 결과 { $state }
reactions-if-comment-by = { $author }의 댓글
reactions-requested-of = { $reviewer }에게 요청
reactions-requested-of-me = 나에게 요청
reactions-pr-of = { $author }의 PR
reactions-if-session-in = { $folder } 안의 세션
reactions-if-question = 질문에 ‘{ $body }’ 포함
reactions-if-last-reply = 마지막 응답에 ‘{ $body }’ 포함
reactions-if-question-or-reply = 질문이나 마지막 응답에 ‘{ $body }’ 포함

## The event that ran it

reactions-event-review = 리뷰
reactions-event-checks = CI 종료
reactions-event-comment = 댓글
reactions-event-review-request = 리뷰 요청
reactions-event-question = 세션의 질문
reactions-event-turn-ended = 턴 종료
reactions-event-stopped = 세션 중지
reactions-event-schedule = 예약 시간: { $time }
reactions-event-manual = 직접 실행
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event }({ $detail })
reactions-verdict-approved = 승인
reactions-verdict-changes-requested = 변경 요청
reactions-verdict-commented = 댓글
reactions-result-success = 통과
reactions-result-failure = 실패

## What came of a run

reactions-skipped-no-worktree = worktree가 없어 건너뛰었습니다
reactions-skipped-daily-limit = 하루 실행 한도를 넘어 건너뛰었습니다
reactions-not-started = 시작하지 못했습니다
reactions-running = 실행 중
reactions-no-reply = 응답 내용 없음
reactions-open-session = 세션 열기
reactions-session-ended = 종료된 세션

## The records of the runs

reactions-history = 기록
reactions-history-note = Reaction이 실행된 기록
reactions-filter-automations = 자동화 이름이나 이벤트로 필터
reactions-filter = Reaction 이름이나 이벤트로 필터
reactions-runs = { $count }회
reactions-no-runs = 아직 기록이 없습니다.
reactions-runs-shown = { $total }개 중 { $shown }개 표시
reactions-runs-more = { $count }개 더 보기
reactions-column-time = 시간
reactions-column-automation = 자동화
reactions-column-event = 이벤트
reactions-column-result = 결과
reactions-sort-none = 정렬: 기본 순서
reactions-sort-time = 정렬: 시간
reactions-sort-automation = 정렬: 자동화
reactions-sort-reaction = 정렬: Reaction
reactions-name-deleted = { $name }(삭제됨)
reactions-history-not-loaded = 기록을 불러오지 못했습니다.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = 이벤트:{ " " }
reactions-post-skipped = 건너뜀
reactions-post-done = 완료
reactions-post-working = 작업 중…
reactions-post-no-reply = 응답 내용이 없습니다.
