# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = 홈
home-server-count = 작업 서버 { $count }대
home-session-count = 세션 { $count }개
home-new-session = 새 세션
home-reset-order = 배치 초기화
home-reset-order-tip = 타일을 처음 순서로 되돌립니다
home-order-not-saved = 타일 순서를 저장하지 못했습니다. { $error }
home-tile-move = 드래그하여 이동(화살표 키로도 이동 가능)

## The numbers at the top

home-busy = 작업 중
home-waiting = 확인 대기
home-idle = 유휴
home-sent = 보낸 프롬프트
home-tokens = 토큰
home-names-more = { $names } 외 { $count }개
home-names-none = 없음
home-last-day = 지난 24시간
home-last-day-both = 지난 24시간(Claude Code 및 Codex)
home-last-day-subagents = 지난 24시간(서브에이전트 포함)
home-day-before = 이전 24시간 대비
home-time-range = { $from }~{ $to }
home-hour-range = { $from }시~{ $to }시

## The sessions

home-sessions = 세션
home-sessions-none = 아직 Gasho에서 시작한 세션이 없습니다.
home-sessions-loading = 목록을 기다리는 중…
home-start-session = 세션 시작
home-show-less = 간단히 보기
home-show-all = 모두 보기({ $count })
home-queued = 전송 대기 { $count }
home-session-tokens = { $total } 토큰
home-session-tokens-with = 이 세션이 지금까지 사용한 토큰(서브에이전트 포함)
home-session-tokens-without = 이 세션이 지금까지 사용한 토큰(서브에이전트 제외)
home-cost = ${ $cost }
home-needs-permission = 권한 요청
home-needs-answer = 답변 대기
home-waits-for-answer = 질문에 대한 답변을 기다리고 있습니다
home-waits-for-plan = 계획 승인을 기다리고 있습니다
home-waits = 확인을 기다리고 있습니다

## The notifications

home-notifications = 알림
home-notifications-count = ({ $count })
home-notifications-spread = 모두 보기
home-notifications-stack = 겹쳐 보기
home-notifications-read = 모두 읽음으로 표시
home-notifications-none = 새 알림이 없습니다

## The tokens

home-breakdown = 토큰 내역(지난 24시간)
home-breakdown-none = 지난 24시간 동안 사용한 토큰이 없습니다.
home-tokens-input = 입력
home-tokens-output = 출력
home-tokens-cache-write = 캐시 쓰기
home-tokens-cache-read = 캐시 읽기
home-tokens-cache-read-note = 캐시 읽기는 그때까지의 대화를 매번 다시 읽은 양입니다.
home-heatmap = 토큰 히트맵
home-heatmap-loading = 불러오는 중…
home-heatmap-none = 아직 사용한 토큰이 없습니다. Gasho에서 시작한 세션이 토큰을 사용하면 날짜별 사용량이 여기에 표시됩니다.
home-heatmap-outdated = 날짜별 토큰 수를 보내는 gasho-daemon이 없습니다. gasho-daemon을 업데이트하면 여기에 표시됩니다.
home-heatmap-note = 하루는 일본 시간을 기준으로 합니다(서브에이전트 포함).
home-heatmap-note-both = 하루는 일본 시간을 기준으로 합니다. Claude Code에는 서브에이전트가 포함되고 Codex에는 포함되지 않습니다.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = 토큰
home-heatmap-less = 적음
home-heatmap-more = 많음
home-heatmap-best = 최고: { $date } ·{ " " }
home-heatmap-year = 지난 1년간 { $total } { $unit }
home-heatmap-months = 지난 { $count }개월간 { $total } { $unit }
home-heatmap-weeks = 지난 { $count }주간 { $total } { $unit }

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = 파일 { $count }개 전송
home-did-send-prompt = 프롬프트 전송
home-did-what = { $did }: { $what }
home-did-allow = 허용
home-did-allow-always = 항상 허용
home-did-deny = 거부
home-did-answer = 질문에 답변
home-did-approve = 계획 승인
home-did-revise = 계획 수정 요청
home-did-answer-permission = 권한 요청에 답변
home-did-stop-at-question = 질문에 답변하지 않고 중지
home-did-stop-at-plan = 계획을 승인하지 않고 중지
home-did-screen = 화면 제어
home-did-screen-times = 화면 제어 { $count }회
home-did-screen-times-on = 화면 제어 { $count }회 · { $device }
home-did-screen-times-on-others = 화면 제어 { $count }회 · { $device } 등
home-did-enable-plugin = 플러그인 활성화
home-did-disable-plugin = 플러그인 비활성화
home-did-move-plugin = 플러그인을 실행할 작업 서버 변경
home-did-set-plugin = 플러그인 설정 변경
home-did-add-plugin = 플러그인 추가
home-did-update-plugin = 플러그인 업데이트
home-did-remove-plugin = 플러그인 제거
home-did-update-daemon = gasho-daemon 업데이트
home-did-open-terminal = 터미널 열기
home-did-close-terminal = 터미널 닫기
home-did-end-terminal = 터미널 종료
home-did-create-folder = 폴더 생성
home-did-start = 시작
home-did-trust-and-start = 신뢰하고 시작
home-did-clone = 복제
home-did-add-repo = 저장소 추가
home-did-remove-repo = 저장소 제거
home-did-create-file = 파일 생성
home-did-save-file = 파일 저장
home-did-interrupt = 작업 중지
home-did-stop-task = 백그라운드 작업 중지
home-did-stop-tasks = 백그라운드 작업 모두 중지
home-did-rename = 이름 변경
home-did-rename-unnamed = 세션 이름 변경
home-did-fork = 포크
home-did-fork-unnamed = 세션 포크
home-did-delete = 삭제
home-did-delete-unnamed = 세션 삭제
home-did-pin = 탭 고정
home-did-unpin = 탭 고정 해제
home-did-end-outside = Gasho 외부의 대화 종료
home-did-delete-worktree = worktree 삭제
home-did-delete-worktree-force = worktree 삭제(변경 사항 버림)
home-operations = 최근 활동
home-operations-none = 아직 활동이 없습니다.
home-operation-of-plugin = 플러그인
home-operation-of-ended = 종료된 세션

## The working servers

home-machines = 작업 서버
home-machines-none = 등록된 작업 서버가 없습니다.
home-machine-sessions = 세션 { $count }개
home-machine-can-update = { $facts }(업데이트 가능)
home-machine-offline = 오프라인 · 마지막 연결 { $when }

## The memory

home-memory = 메모리
home-memory-caution = 주의
home-memory-warning = 경고
home-memory-unsupported = 미지원
