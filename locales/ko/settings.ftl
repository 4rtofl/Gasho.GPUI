# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = 설정
settings-none-found = 일치하는 설정이 없습니다.
settings-agents-heading = 새 세션의 기본값
settings-agents = 에이전트

## 一般

settings-general = 일반
settings-general-value-on = Ctrl+Enter로 보내기: 켬
settings-general-value-off = Ctrl+Enter로 보내기: 끔
settings-general-words = Ctrl+Enter로 보내기 Enter 줄바꿈 전송 Return

settings-ctrl-enter-send = Ctrl+Enter로 보내기
settings-ctrl-enter-send-description = 켜면 입력창에서 Enter는 줄바꿈이 되고, Ctrl+Enter(macOS는 ⌘+Enter)로 보냅니다. 끄면 Enter로 보내고, Shift+Enter로 줄바꿈합니다. 이 기기에만 적용되는 설정입니다.
settings-ctrl-enter-send-not-saved = 보내기 방식을 저장하지 못했습니다. { $error }

## 表示

settings-display = 화면 표시
settings-display-value = 대화 글자 { $size }px
settings-display-words = 대화 글자 크기 글꼴 폰트 미리 보기 기본값으로 재설정

settings-theme = 테마
settings-theme-description = 화면 전체의 색상입니다. 테마를 선택하기 전까지는 활성화한 테마 플러그인의 색상이 적용됩니다. 이 기기에만 적용되는 설정입니다.
settings-theme-gasho = Gasho(기본)
settings-theme-light = 라이트
settings-theme-not-saved = 테마를 저장하지 못했습니다. { $error }
settings-theme-plugin-note = 테마는 설정의 ‘화면 표시’에서 선택할 수 있습니다.
settings-theme-words = 테마 색상 배색 색 구성

settings-island-header = 헤더를 Dynamic Island로 표시
settings-island-header-description = 세션 화면의 헤더를 대화 위에 떠 있는 Dynamic Island로 표시합니다. 평소에는 접혀 있고, 포인터를 올리면 열립니다. 이 기기에만 적용되는 설정입니다.
settings-island-header-not-saved = 헤더 설정을 저장하지 못했습니다. { $error }

settings-text-size = 대화 글자 크기
settings-text-size-description = 세션 화면에 표시되는 대화의 글자 크기입니다. 입력창의 글자 크기는 바뀌지 않습니다. 이 기기에만 적용되는 설정입니다.
settings-text-size-description-plugins = 세션 화면의 대화와 플러그인 화면에서 읽는 글자의 크기입니다. 입력창과 버튼의 글자 크기는 바뀌지 않습니다. 이 기기에만 적용되는 설정입니다.
settings-text-size-standard = (기본값)
settings-text-size-reset = 기본값으로 재설정
settings-text-size-smaller = 작게
settings-text-size-larger = 크게
settings-text-size-sample = 미리 보기
settings-text-size-not-saved = 글자 크기를 저장하지 못했습니다. { $error }

settings-sample-request = 로그인 버튼이 가끔 안 눌려. 원인을 찾아서 고쳐 줘
settings-sample-cause = 원인은 버튼을 비활성화하는 조건이었습니다. 이메일 주소 앞뒤에 **공백**이 있으면 잘못된 형식으로 처리되고 있었습니다.
settings-sample-trimmed = 앞뒤 공백을 제거한 뒤 확인하도록 수정했습니다
settings-sample-tested = `LoginForm` 테스트를 1개 추가했습니다

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = { $title } 설명

## 通知

settings-notifications = 알림
settings-notifications-on = 켬 · { $count }가지
settings-notifications-off = 끔
settings-notifications-words = 벨 종 데스크톱 알림 이 기기에서 알림 받기 홈에 표시할 알림 완료 확인 대기 입력 대기 오류

settings-notify = 이 기기에서 알림 받기
settings-notify-description = Gasho가 실행되는 동안 세션 이름과 알림 종류만 시스템 알림으로 표시합니다. 대화 내용은 표시하지 않습니다. Gasho가 맨 앞에 있는 동안에는 이 기기에 알리지 않습니다. 이 기기에만 적용되는 설정입니다.
settings-notify-choose = 켜면 알림 종류를 선택할 수 있습니다.
settings-notify-not-saved = 알림 설정을 저장하지 못했습니다. { $error }
settings-notify-not-shown = 이 기기에 알림을 표시하지 못했습니다: { $why }

settings-home-notify = 홈에 표시할 알림
settings-home-notify-description = 홈의 알림 목록, ‘홈’ 옆의 숫자, 사이드바와 탭의 종 아이콘에 표시할 종류입니다. 끈 종류의 알림도 계속 보관됩니다. 이 기기에서 받을 알림은 ‘이 기기에서 알림 받기’에서 정합니다. 모든 기기에 동일하게 적용됩니다.

settings-notify-done = 완료
settings-notify-done-note = 에이전트가 응답을 마쳤을 때
settings-notify-permission = 확인 대기
settings-notify-permission-note = 권한 요청, 질문, 계획 승인에 답변이 필요할 때
settings-notify-idle = 입력 대기
settings-notify-idle-note = 응답한 뒤 한동안 입력이 없을 때
settings-notify-error = 오류
settings-notify-error-note = 오류로 세션이 중지되었을 때

## The agents' defaults

settings-agent-default = { $agent } 기본값
settings-no-effort = Effort 없음
settings-claude-words = 기본 에이전트 기본 모델 기본 Effort Opus Fable Sonnet Haiku
settings-agent-words = 기본 에이전트 모델 Effort
settings-qwen-words = 기본 에이전트 모델 Effort 사고 없음
settings-defaults-words = 기본 에이전트 모델 Effort 가격

settings-default-agent = 기본 에이전트로 설정
settings-default-agent-claude = ‘+’로 Claude Code를 시작합니다. 다른 에이전트를 기본으로 설정하면 꺼집니다. 모든 기기에 동일하게 적용됩니다.
settings-default-agent-other = ‘+’로 { $agent }을(를) 시작합니다. { $agent }을(를) 사용할 수 없는 작업 서버에서는 Claude Code를 시작합니다. 끄면 Claude Code로 돌아갑니다. 모든 기기에 동일하게 적용됩니다.
settings-defaults-agent = 기본 에이전트
settings-defaults-agent-description = ‘+’로 시작하는 에이전트입니다. 선택한 에이전트를 사용할 수 없는 작업 서버에서는 Claude Code를 시작합니다. 모든 기기에 동일하게 적용됩니다.
settings-defaults-claude-description = 화면, 플러그인, gasho-daemon session launch에서 새로 시작하는 Claude Code 세션의 모델과 Effort입니다. 모델에 해당 Effort가 없으면 그 모델에서 가장 가까운 Effort로 시작합니다. 시작한 뒤에는 입력창에서 해당 세션의 모델과 Effort만 전환할 수 있습니다. 세션을 다시 열거나 포크할 때는 사용하지 않습니다. 모든 기기에 동일하게 적용됩니다.
settings-defaults-pick-model = 모델 선택
settings-defaults-models = { $agent } 모델
settings-defaults-price = 입력 ${ $input } · 출력 ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = 화면, 플러그인, gasho-daemon session launch에서 새로 시작하는 Claude Code 세션의 모델입니다. 시작한 뒤에는 입력창에서 해당 세션의 모델만 전환할 수 있습니다. 세션을 다시 열거나 포크할 때는 사용하지 않습니다. 모든 기기에 동일하게 적용됩니다.
settings-claude-effort-description = 새로 시작하는 Claude Code 세션의 Effort입니다. 모델에 해당 Effort가 없으면 그 모델에서 가장 가까운 Effort로 시작합니다. 세션을 다시 열거나 포크할 때는 사용하지 않습니다. 모든 기기에 동일하게 적용됩니다.
settings-agent-model-description = 화면, 플러그인, gasho-daemon session launch에서 새로 시작하는 { $agent } 세션의 모델과 Effort입니다. 작업 서버의 { $agent }에 없는 모델이나 Effort는 사용하지 않고 시작하며, 이 사실을 화면에 표시합니다. 세션을 다시 열거나 포크할 때는 사용하지 않습니다. 모든 기기에 동일하게 적용됩니다.
settings-agent-model-description-near = 화면, 플러그인, gasho-daemon session launch에서 새로 시작하는 { $agent } 세션의 모델과 Effort입니다. 작업 서버의 { $agent }에 없는 모델은 사용하지 않고 시작합니다. 모델에 해당 Effort가 없으면 가장 가까운 Effort를 사용합니다. 두 경우 모두 이 사실을 화면에 표시합니다. 세션을 다시 열거나 포크할 때는 사용하지 않습니다. 모든 기기에 동일하게 적용됩니다.

settings-model-own = 작업 서버의 { $agent } 설정대로
settings-model-not-listed = 목록에 없음
settings-model-not-anywhere = 어떤 작업 서버의 목록에도 없음
settings-model-not-on-pro = Pro 요금제에서는 사용할 수 없음
settings-more-models = 다른 모델
settings-no-fable-on-pro = Pro 요금제를 사용하는 작업 서버에서는 Fable을 사용할 수 없습니다. 기본 모델이 Fable이어도 Claude Code의 기본 모델로 시작합니다.
settings-no-models-yet = { $agent } 세션을 열면 { $agent }의 모델 목록에서 선택할 수 있습니다.

settings-claude-effort-own = 작업 서버의 Claude Code 설정(effortLevel)대로 시작합니다.
settings-agent-effort-own = { $agent } 설정대로 시작합니다.
settings-model-without-effort = { $model }에는 Effort가 없습니다.
settings-effort-none = 사고 없음
settings-effort-none-note = 생각하지 않고 응답
settings-effort-minimal-note = 거의 생각하지 않고 응답
settings-effort-ultra-note = 가장 깊이 생각하고, 작업을 자동으로 나누어 진행

settings-default-model-gone = 기본 모델 ‘{ $model }’은(는) 어떤 작업 서버의 { $agent } 목록에도 없습니다. 이 모델 대신 { $agent }의 기본 모델로 세션을 시작합니다.
settings-default-effort-without = { $model }에는 Effort가 없습니다. 기본 Effort ‘{ $effort }’을(를) 사용하지 않고 세션을 시작합니다.
settings-default-effort-near = { $model }에는 기본 Effort ‘{ $effort }’이(가) 없습니다. { $model }에서 가장 가까운 Effort로 세션을 시작합니다.
settings-default-effort-not-on-model = 기본 Effort ‘{ $effort }’은(는) { $model }에서 사용할 수 없습니다. 대신 { $agent }의 기본 Effort로 세션을 시작합니다.
settings-default-effort-not-on-any = 기본 Effort ‘{ $effort }’은(는) { $agent }의 어떤 모델에서도 사용할 수 없습니다. 대신 { $agent }의 기본 Effort로 세션을 시작합니다.

## サイドバー

settings-sidebar = 사이드바
settings-sidebar-value-no-headings = worktree 섹션 없음
settings-sidebar-value-headings = worktree 섹션 { $count }개
settings-sidebar-value-items = 항목 { $count }개 · 숨김 { $hidden }개
settings-sidebar-words = worktree 섹션 직접 정한 상태 사이드바 항목 순서 변경 기타 도구 원래 순서로 되돌리기

settings-item-look = 사이드바 항목 표시 방식
settings-item-look-description = 사이드바 위쪽에 있는 홈부터 설정까지의 항목을 표시하는 방식입니다. 이 기기에만 적용되는 설정입니다.
settings-item-look-names = 이름도 표시
settings-item-look-standard = (기본값)
settings-item-look-tiles = 아이콘만
settings-item-look-not-saved = 사이드바 항목 표시 방식을 저장하지 못했습니다. { $error }
settings-item-look-words = 사이드바 항목 표시 방식 이름도 표시 아이콘만 타일

settings-items = 사이드바 항목
settings-items-description = 드래그하거나 ↑↓로 순서를 변경합니다. 플러그인이 추가한 항목은 끄면 사이드바에서 숨겨지며, ‘설정’ 위의 ‘기타 도구’에서 계속 열 수 있습니다. 모든 기기에 동일하게 적용됩니다.
settings-items-reset = 원래 순서로 되돌리기
settings-items-drag = 드래그하여 순서 변경
settings-items-show = 사이드바에 { $item } 표시
settings-items-of-gasho = Gasho 항목
settings-items-of-plugin = { $plugin } 플러그인
settings-items-of-plugin-hidden = { $plugin } 플러그인 · ‘기타 도구’에 있음
settings-items-more = 기타 도구
settings-items-more-holds = 숨긴 항목 { $count }개가 들어 있습니다. 항상 ‘설정’ 위에 표시됩니다
settings-items-more-empty = 숨긴 항목이 있을 때만 표시됩니다
settings-items-last = 항상 마지막에 표시됩니다

settings-headings = worktree 섹션
settings-headings-description = 사이드바의 worktree를 ‘직접 정한 상태’로 그룹화할 때 사용하는 섹션입니다. 사이드바의 worktree 목록에 있는 ▤ 메뉴에서 그룹화 기준을 ‘직접 정한 상태’로 선택하면 섹션이 이 순서대로 표시됩니다. worktree를 섹션으로 드래그하면 그 섹션에 들어갑니다. 섹션에 넣지 않은 worktree와 삭제된 섹션에 있던 worktree는 맨 끝의 ‘기타’에 표시됩니다. 섹션과 각 섹션에 넣은 worktree는 모든 기기에서 동일합니다.
settings-headings-count = 섹션 { $count }개
settings-headings-none = 섹션이 없습니다. 모든 worktree가 ‘기타’에 표시됩니다.
settings-headings-add = 섹션 추가
settings-headings-delete = 삭제
settings-headings-too-long = 섹션 이름은 { $max }자까지 입력할 수 있습니다.
settings-move-up = 위로 이동
settings-move-down = 아래로 이동

## プラグイン

settings-plugins = 플러그인
settings-plugins-words = 플러그인 설정
settings-orchestration-words = 오케스트레이터 역할별 모델 후보 Effort 역할 추가 남은 사용량이 적을 때 한도 모델의 특징 기본값으로 재설정

## バージョン

settings-versions = 버전
settings-versions-words = 버전 gasho-hub gasho-daemon gasho-gpui 플러그인 API 복사 업데이트
settings-versions-hub = Gasho 서버(gasho-hub)
settings-versions-build = 앱 빌드
settings-versions-plugin-api = 플러그인 API
settings-versions-daemon = gasho-daemon({ $name })
settings-versions-plugin-api-of = 플러그인 API { $version }
settings-versions-line = { $version }({ $details })
settings-versions-copy = 버전 복사
settings-versions-copied = 복사됨
settings-versions-update = { $version } 버전으로 업데이트
settings-versions-newer = { $version } 버전이 나왔습니다
settings-versions-open-updates = ‘기기’ 화면의 업데이트 항목 열기

## ログ

settings-logs = 로그
settings-logs-words = 실행 로그 기록 오류 경고 내보내기
settings-logs-source = 로그를 읽을 대상
settings-logs-level = 레벨
settings-logs-level-all = 모든 레벨
settings-logs-level-info = 정보 이상
settings-logs-level-warn = 경고 이상
settings-logs-level-error = 오류만
settings-logs-since = 시작일
settings-logs-since-all = 처음부터
settings-logs-since-day = 시작: { $day }
settings-logs-until = 종료일
settings-logs-until-all = 최신까지
settings-logs-until-day = 끝: { $day }
settings-logs-search = 단어로 필터링
settings-logs-refresh = 새로 고침
settings-logs-export = 내보내기
settings-logs-offline = 연결되어 있지 않아 로그를 읽을 수 없습니다.
settings-logs-outdated = 다음을 업데이트하면 읽을 수 있습니다: { $programs }
settings-logs-off = 로그를 남기지 않도록 설정되어 있습니다.
settings-logs-unreadable = 로그를 읽지 못했습니다.
settings-logs-no-answer = 응답이 오지 않았습니다.
settings-logs-none = 일치하는 줄이 없습니다.
settings-logs-empty = 아직 로그가 없습니다.
settings-logs-end = 더 오래된 로그가 없습니다.
settings-logs-searched = 여기까지는 일치하는 줄이 없습니다.
settings-logs-search-on = 계속 찾기
settings-logs-skipped = 읽지 못한 줄: { $count }
settings-logs-saved = 저장했습니다: { $file }
settings-logs-not-saved = 저장하지 못했습니다: { $error }

## モニタ

settings-monitor = 모니터
settings-monitor-words = 하드웨어 모니터 CPU GPU 메모리 디스크 네트워크 부하 사용률
settings-monitor-every = 2초마다 업데이트
settings-monitor-outdated = gasho-daemon과 Gasho 서버를 업데이트하면 볼 수 있습니다.
settings-monitor-outdated-direct = gasho-daemon을 업데이트하면 볼 수 있습니다.
settings-monitor-behind = 창이 뒤에 있는 동안에는 업데이트를 멈춥니다.
settings-monitor-stopped = 업데이트가 멈췄습니다.
settings-monitor-cores = { $count }코어
settings-monitor-load = 부하 { $load }
settings-monitor-disk = 디스크
settings-monitor-network = 네트워크
settings-monitor-read = 읽기 { $speed }
settings-monitor-written = 쓰기 { $speed }
settings-monitor-received = 수신 { $speed }
settings-monitor-sent = 송신 { $speed }
settings-monitor-speed = { $amount }/초
settings-monitor-highest = 최대 { $speed }
settings-monitor-graph = 지난 5분: { $values }
settings-monitor-range = { $low }에서 { $high }
settings-monitor-gpus-unreadable = GPU 값을 읽을 수 없습니다
settings-monitor-no-gpu = GPU가 없습니다
settings-monitor-gpu-driver = nvidia-smi를 사용할 수 없어 사용률을 읽을 수 없습니다
settings-monitor-gpu-permission = 권한이 없어 사용률을 읽을 수 없습니다
settings-monitor-gpu-unsupported = 이 GPU의 사용률은 읽을 수 없습니다
settings-monitor-unreadable = 읽을 수 없습니다
settings-monitor-disk-space-unreadable = 사용량을 읽을 수 없습니다
settings-monitor-disk-speed-unreadable = 읽기 및 쓰기 속도를 읽을 수 없습니다

## Errors

settings-file-missing = 설정 파일을 찾을 수 없습니다.
settings-not-saved = 저장하지 못했습니다: { $error }
settings-refused = Gasho 서버가 거부했습니다.
settings-no-answer = 응답이 없었습니다.
