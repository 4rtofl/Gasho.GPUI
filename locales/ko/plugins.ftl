# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = 플러그인
plugins-search = 이름 또는 기능으로 검색
plugins-tab-installed = 설치됨
plugins-tab-find = 찾아보기
plugins-tab-updates = 업데이트
plugins-none-match = 일치하는 플러그인이 없습니다.
plugins-none-to-update = 업데이트할 플러그인이 없습니다.
plugins-none-installed = 아직 설치된 플러그인이 없습니다.
plugins-no-catalog = GashoPlugins 카탈로그가 없습니다.
plugins-catalog-loading = 카탈로그를 불러오는 중…
plugins-catalog-empty = GashoPlugins에 플러그인이 없습니다.
plugins-catalog-not-loaded = 아직 카탈로그를 불러오지 않았습니다.
plugins-on-server = Gasho 서버에 설치된 플러그인입니다.
plugins-catalog-failed = 카탈로그를 불러오지 못했습니다: { $why }

## Updating them all

plugins-update-all = 모두 업데이트({ $count })
plugins-updating-all = 업데이트 중({ $index }/{ $total }): { $name }
plugins-update-all-ask = 플러그인 { $count }개를 업데이트하시겠습니까?
plugins-update-all-how = GashoPlugins에서 새 버전을 다운로드하여 하나씩 차례로 교체합니다. 교체하면 열려 있는 화면과 gasho-daemon에서 바로 새 버전이 실행됩니다.
plugins-update-all-failed-one = 업데이트하지 못한 플러그인은 그대로 두고 나머지를 계속합니다.
plugins-update-all-leaving = 이 화면을 벗어나면 진행 중인 플러그인 업데이트는 끝까지 진행되지만, 그다음 플러그인은 업데이트되지 않습니다.
plugins-confirm-update = 업데이트

## A card and its button

plugins-actions = 동작 { $count }개
plugins-asks = Gasho에 요청하는 동작
plugins-runs = 실행하는 명령
plugins-install = 설치
plugins-installing = 설치 중…
plugins-installed = 설치 완료
plugins-is-installed = 설치됨
plugins-update = 업데이트
plugins-updating = 업데이트 중…
plugins-updated = 업데이트 완료

## What a plugin may do, one to a line

plugins-may-input = 세션에 메시지 보내기
plugins-may-launch = 세션 시작
plugins-may-remove-session = 세션 삭제
plugins-may-remove-worktree = worktree 삭제
plugins-may-notification = 세션 알림 받기
plugins-may-terminal = 터미널 열기
plugins-may-process = 명령 실행
plugins-may-github-read = GitHub 읽기
plugins-may-github-write = GitHub에 쓰기
plugins-may-files-read = 저장소의 파일 읽기
plugins-may-session-read = 세션의 대화 읽기
plugins-may-session-ask = 세션 복사본에 질문하기
plugins-may-process-only = { $name }({ $commands })
plugins-permissions = 권한: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = 작업 서버에서 실행되고 있지 않습니다.
plugins-old-daemon = gasho-daemon이 오래된 작업 서버가 있습니다.
plugins-old-daemons = { $servers }의 gasho-daemon이 오래되어 이 버전은 그곳에서 실행되지 않습니다. 먼저 gasho-daemon을 업데이트하세요.
plugins-old-daemons-of-all = { $servers }의 gasho-daemon이 오래되어 다음 플러그인의 새 버전은 그곳에서 실행되지 않습니다: { $plugins }. 먼저 gasho-daemon을 업데이트하세요.
plugins-not-in-catalog = GashoPlugins 카탈로그에 없습니다.
plugins-absorbed = 이제 Gasho에 포함된 기능입니다. 플러그인을 제거하세요.
plugins-two-themes = 테마가 두 개 이상 활성화되어 있으며, 적용 중인 테마는 { $theme }입니다. 사용하지 않는 테마를 비활성화하세요.
plugins-version-needs-api = { $version }에는 API { $api } 버전이 필요합니다.
plugins-needs-api = 이 Gasho에서는 사용할 수 없습니다(플러그인 API { $api } 필요).
plugins-disabled = 비활성화되어 있습니다.
plugins-in-development = 개발 중(폴더에 연결됨)
plugins-web-part = 화면에 추가되는 부분은 Gasho 데스크톱 앱에서 실행되지 않습니다(브라우저의 Gasho에서 사용하세요).
plugins-component-views = 화면에 추가되는 부분은 이 Gasho에서 실행되지 않습니다(Gasho Canary에서 사용할 수 있습니다).

## Its detail

plugins-asks-nothing = 세션이나 worktree를 조작하지 않습니다
plugins-where = 실행 위치
plugins-where-everywhere = 앱과 모든 작업 서버
plugins-where-app = 앱에서만
plugins-where-hub = 앱과 Gasho 서버
plugins-where-hub-and-everywhere = 앱, Gasho 서버, 모든 작업 서버
plugins-where-unknown = 앱 밖에서도 실행될 수 있음
plugins-open-settings = 이 플러그인의 설정 열기
plugins-enabled-at-once = 설치하면 바로 활성화됩니다.
plugins-detail-installing = 설치 중…
plugins-detail-updating = 업데이트 중…
plugins-detail-changing = 변경 중…
plugins-update-to = v{ $version } 버전으로 업데이트
plugins-enable = 활성화
plugins-disable = 비활성화
plugins-remove = 제거
plugins-remove-link = 제거(링크 삭제)
plugins-disabled-everywhere = 비활성화되어 있어 어떤 작업 서버에서도 실행되지 않습니다.
plugins-no-working-servers = 아직 등록된 작업 서버가 없습니다.

## How its part on a working server stands

plugins-state-running = 실행 중
plugins-state-stopped = 시작 중
plugins-state-off = 꺼짐
plugins-state-old = gasho-daemon이 오래됨
plugins-state-failed = 실패

## Before it is installed

plugins-install-ask = { $name }을(를) 설치하시겠습니까?
plugins-version-description = { $version } · { $description }
plugins-install-note = 설치하면 바로 활성화됩니다. 플러그인은 Gasho 화면과 같은 권한으로 실행됩니다.
plugins-install-servers = 작업 서버에서 실행되는 부분은 모든 작업 서버에서 실행됩니다(나중에 등록하는 작업 서버도 포함).

## Removing it, with 元に戻す

plugins-removed = { $name }을(를) 제거했습니다
plugins-restored = { $name }을(를) 복원했습니다

## Its settings

plugins-setting-shared = 모든 기기에 공통으로 적용
plugins-not-a-number = 숫자를 입력하세요.

## Errors

plugins-not-installed-now = 설치하지 못했습니다.
plugins-not-updated = 업데이트하지 못했습니다.
plugins-not-updated-to = { $version } 버전으로 업데이트하지 못했습니다.
plugins-not-removed = 제거하지 못했습니다.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = 플러그인이 설치되어 있지 않습니다.
plugins-is-disabled = 플러그인이 비활성화되어 있습니다.
plugins-api-unsupported = 이 버전의 플러그인 API는 지원하지 않습니다.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = 이 플러그인에는 앱에서 실행되는 컴포넌트(app)가 없습니다.
plugins-part-newer-api = 이 Gasho는 플러그인 API { $api } 버전까지의 app 부분만 실행할 수 있습니다(이 플러그인은 { $wanted } 버전용).
plugins-part-disabled = { $name }이(가) 비활성화되어 있습니다.
plugins-part-unavailable = 이 컴퓨터에서는 app 부분을 실행할 수 없습니다.
plugins-part-not-here = 이 화면에서는 플러그인의 app 부분을 실행할 수 없습니다.
plugins-part-no-wasmtime = wasmtime을 준비하지 못했습니다: { $error }
plugins-part-no-thread = 플러그인의 스레드를 시작할 수 없습니다: { $error }
plugins-part-no-runtime = 플러그인을 실행할 환경을 만들 수 없습니다: { $error }
plugins-part-stopped = 플러그인이 중지되었습니다.
plugins-part-panicked = Gasho에서 플러그인을 실행하는 중에 문제가 발생하여 플러그인을 중지했습니다.
plugins-part-failed = 처리하지 못했습니다. 자세한 내용은 Gasho의 로그를 확인하세요.
plugins-component-wrong-shape = 컴포넌트의 형식이 올바르지 않습니다: { $error }
plugins-component-too-large = 컴포넌트가 너무 큽니다({ $size }바이트).
plugins-component-unread = 컴포넌트를 읽지 못했습니다: { $error }
plugins-call-no-answer = Gasho 서버의 응답이 없었습니다.
plugins-call-not-sent = Gasho 서버로 보내지 못했습니다.
plugins-call-bad-json = 값이 JSON이 아닙니다.
plugins-log-call = { $name }: { $method }
plugins-view-missing = 이 화면은 더 이상 없습니다. 다시 여세요.
plugins-view-unknown-part = 이 버전의 Gasho에서는 이 요소를 표시할 수 없습니다
plugins-view-bad-tree = 화면 트리의 형식이 올바르지 않습니다.
plugins-view-no-part = 이 화면을 표시하는 플러그인 부분이 지금 실행되고 있지 않습니다.
plugins-view-starting = 시작하는 중…
plugins-view-old-daemon = 이 작업 서버의 gasho-daemon이 오래되어 이 플러그인을 실행할 수 없습니다. gasho-daemon을 업데이트하세요.
plugins-view-part-failed = 플러그인을 실행하지 못했습니다.
plugins-view-server-missing = 이 화면의 작업 서버를 찾을 수 없습니다.
plugins-view-server-offline = { $server }에 연결되어 있지 않아 이 화면을 표시할 수 없습니다.
plugins-view-unusable = { $server }에서 { $plugin } 플러그인을 사용할 수 없어 이 화면을 표시할 수 없습니다({ $why }).
plugins-view-why-old = 화면을 표시할 수 없는 버전이 실행 중
plugins-view-why-not-there = 설치되어 있지 않음
plugins-view-too-many = 열려 있는 플러그인 화면이 너무 많습니다. 다른 화면을 닫으세요.
plugins-view-timed-out = 시간이 너무 오래 걸려 중지했습니다.
plugins-view-offline = 작업 서버가 오프라인입니다. 다시 연결되면 이어서 사용할 수 있습니다.
plugins-view-still-loading = 화면을 불러오는 중입니다. 잠시 후 다시 시도하세요.
plugins-view-not-sent-why = 보내지 못했습니다. { $why }
plugins-view-hub-lost-unsent = Gasho 서버와의 연결이 끊어져 보내지 못했습니다.
plugins-view-server-lost = 작업 서버와의 연결이 끊어져 결과를 알 수 없습니다.
plugins-view-server-lost-unsent = 작업 서버와의 연결이 끊어져 보내지 못했습니다.
plugins-view-part-lost = 플러그인이 중지되어 결과를 알 수 없습니다.
plugins-view-part-lost-unsent = 플러그인이 중지되어 보내지 못했습니다.
plugins-view-no-terminal = 이 세션의 터미널이 열려 있지 않습니다.
plugins-number-between = { $min }에서 { $max } 사이의 숫자를 입력하세요.
plugins-number-at-least = { $min } 이상의 숫자를 입력하세요.
plugins-number-at-most = { $max } 이하의 숫자를 입력하세요.
plugins-view-board-keys = 화살표 키로 옮기고 Enter로 놓습니다. Esc를 누르면 제자리로 돌아갑니다.
plugins-view-menu = 메뉴
plugins-view-details = 자세히
plugins-view-pick = 선택
plugins-view-choose = 선택하세요
plugins-view-option = { $option }({ $hint })
plugins-view-remove = { $name } 제거
plugins-view-lines-before = 이전 { $count }줄 표시
plugins-view-lines-after = 나머지 { $count }줄 표시
plugins-view-bad-image = 읽을 수 없는 형식입니다
plugins-view-filter = 필터
plugins-view-create = ‘{ $name }’ 만들기
plugins-view-picker-loading = 불러오는 중…
plugins-view-picker-none = 일치하는 항목이 없습니다.
plugins-view-picker-more = 항목이 더 있습니다. 이름을 계속 입력하세요.
plugins-view-picker-apply = 적용
plugins-view-unknown-server = 알 수 없는 작업 서버입니다: { $server }.
plugins-view-no-session = 이 세션({ $id })을 찾을 수 없습니다. 세션이 종료되었거나 작업 서버의 gasho-daemon이 연결되어 있지 않습니다.
plugins-view-no-worktree = 이 worktree({ $path })를 찾을 수 없습니다.
plugins-view-one-talk = 한 화면에는 대화를 하나만 표시할 수 있습니다.
plugins-view-not-managed = 이 세션은 Gasho에서 시작하지 않았으므로 표시하지 않습니다.
plugins-view-may-not-send = { $plugin }에는 세션에 메시지를 보낼 권한이 없습니다(gasho-plugin.json의 permissions).
plugins-view-talk-unread = 대화를 읽지 못했습니다: { $why }
plugins-view-talk-waits = 확인을 기다리고 있습니다. 세션 화면에서 답변하세요.
plugins-view-talk-works = 작업 중…
plugins-no-page = 이 페이지는 없습니다.
plugins-no-panel = 이 패널은 없습니다.
plugins-no-settings = 설정 화면이 없습니다.
plugins-no-tile = 이 타일은 없습니다.
plugins-no-view = 이 화면은 없습니다.
plugins-not-on-server = 이 플러그인은 Gasho 서버에 설치되어 있지 않습니다.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = ‘{ $session }’을(를) 옮기지 못했습니다({ $why }).
