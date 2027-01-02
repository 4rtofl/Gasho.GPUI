# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } 세션의 응답이 끝났습니다
app-notification-error = { $session } 세션이 오류로 중지되었습니다
app-notification-question = { $session } 세션에 답변할 질문이 있습니다
app-notification-plan = { $session } 세션이 계획 승인을 기다리고 있습니다
app-notification-permission = { $session } 세션이 권한 확인을 기다리고 있습니다
app-notification-idle = { $session } 세션이 입력을 기다리고 있습니다
app-notice-done = 응답이 끝났습니다
app-notice-permission = 확인을 기다리고 있습니다
app-notice-idle = 입력을 기다리고 있습니다
app-notice-error = 오류로 중지되었습니다
app-notification-open = 열기

## Before the connection (src/ui/auth.rs)

app-connecting = Gasho 서버에 연결하는 중…
app-connect-failed = Gasho 서버에 연결할 수 없습니다
app-connect-failed-note = 자동으로 다시 시도하고 있습니다. URL을 변경했다면 ‘다시 연결’을 누르세요.
app-server-url = 서버 URL
app-reconnect = 다시 연결
app-register-again = 다시 등록
app-register-title = 이 기기 등록
app-register-note = Gasho를 사용하려면 등록 코드로 이 기기를 등록하세요.
app-registration-code = 등록 코드
app-device-name = 이 기기의 이름
app-code-how = 등록 코드는 다음 중 한 가지 방법으로 발급받으세요. 코드는 10분 동안 유효하며 한 번만 사용할 수 있습니다.
app-code-by-command = Gasho 서버에서 { $command } 실행
app-code-by-device = 등록된 기기에서 Gasho의 ‘기기’ 화면 열기
app-connects-to = 연결할 서버: { $url }
app-change-server = 변경

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho 서버(gasho-hub)가 이 앱보다 오래된 버전이라 일부 기능이 제대로 작동하지 않습니다. ‘기기’ 화면에서 Gasho 서버를 업데이트하세요.
app-outdated = GPUI 앱(gasho-gpui)이 Gasho 서버보다 오래된 버전이라 일부 기능이 제대로 작동하지 않습니다. GPUI 앱을 업데이트하세요.
app-open-devices = ‘기기’ 화면 열기
app-open-releases = GPUI 앱 릴리스 열기
app-list-unread-newer = Gasho 서버(gasho-hub)에서 받은 새 목록을 읽지 못했습니다. 이전에 받은 목록을 표시하고 있어 일부 내용이 최신이 아닙니다.
app-list-unread-first = Gasho 서버(gasho-hub)에서 받은 목록을 읽지 못해 작업 서버와 세션을 표시할 수 없습니다.
app-list-unread-update = { $told } GPUI 앱과 Gasho 서버를 최신 버전으로 업데이트하세요.
app-list-unread = 목록을 읽지 못했습니다.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } 버전이 나왔습니다. 설치할 때와 같은 방법으로 업데이트하세요.
app-update-by-package = { $version } 버전이 나왔습니다. 다음 명령으로 업데이트할 수 있습니다.
app-update-move-app = { $version } 버전이 나왔습니다. { $app }.app을 ‘응용 프로그램’ 폴더로 옮긴 뒤 다시 열면 여기서 업데이트할 수 있습니다.
app-update-downloading = { $version } 버전 다운로드 중({ $percent }%)
app-update-checking = { $version } 버전 확인 중…
app-update-ready = { $version } 버전이 준비되었습니다. 앱을 다시 열면 아직 보내지 않은 글이 사라집니다.
app-update-ready-unsaved = { $version } 버전이 준비되었습니다. 앱을 다시 열면 아직 보내지 않은 글과 저장하지 않은 파일 변경 사항이 사라집니다.
app-update-leave = 다시 열기
app-update-leaving = { $version } 버전으로 다시 여는 중…
app-update-failed = { $version } 버전으로 업데이트하지 못했습니다. { $why }.
app-update-again = 다시 시도
app-update-open-release = 릴리스 열기
app-update-did-not-start = { $version } 버전이 시작되지 않아 { $this } 버전으로 되돌렸습니다.
app-update-not-put = { $version } 버전으로 교체하지 못해 { $this } 버전 그대로 다시 열었습니다.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = 홈
app-worktree-not-listed = 이 worktree는 사이드바에 없습니다.
app-worktree-empty = 이 worktree에는 세션이 없습니다. 탭 오른쪽의 +로 새 세션을 시작하거나, 왼쪽 기록에서 지난 대화를 다시 열 수 있습니다.
app-worktree-empty-without-tabs = 이 worktree에는 세션이 없습니다. 새 세션을 시작하거나, 위쪽 줄 왼쪽의 기록에서 지난 대화를 다시 열 수 있습니다.
app-worktree-of-registered = 추가한 저장소의 worktree이므로, Git 목록에 있는 동안에는 사이드바에 표시됩니다.
app-worktree-of-registered-named = 추가한 저장소({ $repo })의 worktree이므로, Git 목록에 있는 동안에는 사이드바에 표시됩니다.
app-worktree-forget = 사이드바에서 제거
app-session-starting = 세션을 시작하고 있습니다. 곧 표시됩니다.
app-session-not-gasho = 이 세션은 Gasho에서 시작하지 않았으므로 표시하지 않습니다.
app-session-missing = 이 세션을 찾을 수 없습니다. 세션이 종료되었거나 이 작업 서버의 gasho-daemon이 연결되어 있지 않습니다.
app-session-missing-on = 이 세션을 찾을 수 없습니다. 세션이 종료되었거나 { $server }의 gasho-daemon이 연결되어 있지 않습니다.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = worktree, 세션, 동작 검색
app-palette-none = ‘{ $query }’에 대한 결과가 없습니다
app-palette-move = 이동
app-palette-run = 실행
app-palette-toggle = 열기/닫기
app-palette-actions = 동작
app-palette-pages = 페이지
app-palette-worktrees = worktree
app-palette-sessions = 세션
app-palette-open-sidebar = 사이드바 펼치기
app-palette-fold-sidebar = 사이드바 접기
app-palette-next = 다음 worktree로 이동
app-palette-no-next = 사이드바의 마지막 worktree입니다.
app-palette-previous = 이전 worktree로 이동
app-palette-no-previous = 사이드바의 첫 번째 worktree입니다.
app-palette-next-session = 다음 세션으로 이동
app-palette-no-next-session = 사이드바의 마지막 세션입니다.
app-palette-previous-session = 이전 세션으로 이동
app-palette-no-previous-session = 사이드바의 첫 번째 세션입니다.
app-palette-delete-session = 열려 있는 세션 삭제…
app-palette-no-session = 세션이 열려 있을 때 사용할 수 있습니다.
app-palette-new-session = 새 세션…
app-palette-repos = 저장소 추가 또는 제거…
app-palette-clone = 저장소 복제…
app-palette-settings = 설정
app-palette-accounts = 계정
app-palette-branch = 브랜치 { $branch }
app-palette-folder = 폴더 { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = 새 섹션 이름
app-heading-name = 섹션 이름
app-filter-conversations = 프롬프트 또는 첫 줄로 필터
app-search-settings = 설정 검색
app-login-code = 코드
app-api-name = 예: 사내 추론 서버
app-reaction-name = 예: epic-review
app-folder-name = 예: my-workspace
app-clone-repo = owner/name 또는 GitHub URL
app-clone-folder = 비워 두면 저장소 이름 사용
app-other-answer = 기타(직접 답변 입력)
app-plan-feedback = 고칠 점을 적으면 Claude가 계획을 다시 세웁니다
app-screen-feedback = 거부하는 이유나 대신 할 일을 { $agent }에게 알려 주세요(선택 사항)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = 사용하려면 { $server }의 ~/.qwen/에 모델과 API 키를 설정하세요.
app-agent-needs-login = 사용하려면 { $server }에서 { $command } 명령을 실행하세요.
app-agent-not-checked = { $server }의 { $agent } 상태를 확인할 수 없습니다.
app-launch-tip = { $action }: { $agent }(오른쪽 클릭하거나 길게 누르면 에이전트를 선택할 수 있습니다)
app-folder-missing = 폴더를 입력하세요.
app-launched = 시작했습니다
app-launched-warning = 시작했습니다({ $warning })
app-not-launched = 시작하지 못했습니다.
app-not-launched-in = ‘{ $worktree }’의 새 세션: { $why }
app-unknown-reason = 알 수 없는 이유
app-register-folder-in-panel = 사이드바의 ‘저장소 추가’에서 이 폴더를 추가할 수 있습니다.
app-register-folder-in-menu = 필터 메뉴의 ‘저장소 추가 또는 제거…’에서 이 폴더를 추가할 수 있습니다.

## The open session (src/ui/mod.rs)

app-send-failed = 보내지 못했습니다
app-not-sent = 보내지 못했습니다.
app-task-not-stopped = 중지하지 못했습니다.
app-not-answered = 답변을 보내지 못했습니다.
app-cancel-failed = 취소하지 못했습니다.
app-background-not-kept = 백그라운드 목록의 펼침 상태를 저장하지 못했습니다. { $error }
app-skills-outdated = 이 작업 서버의 gasho-daemon이 오래되어 스킬을 추천할 수 없습니다. gasho-daemon을 업데이트하세요.
app-skills-failed = 스킬을 불러오지 못했습니다: { $error }
app-skills-not-loaded = 알 수 없는 이유
app-skills-loading = 스킬을 불러오는 중…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = 이 세션에는 파일을 첨부할 수 없습니다.
app-attach-remove = 이 세션에는 파일을 첨부할 수 없습니다. 첨부 파일을 제거하세요.
app-attach-pick = 첨부할 파일 선택
app-attach-pick-failed = 파일 선택 창을 열지 못했습니다: { $error }
app-save-where-failed = 저장 대화 상자를 열지 못했습니다: { $error }
app-file-saved = 저장했습니다: { $path }
app-file-not-saved = 저장하지 못했습니다: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = 지난 대화를 불러오지 못했습니다.
app-history-not-reopened = 대화를 다시 열지 못했습니다.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = 로그아웃하지 못했습니다: { $error }
app-worktree-not-moved = { $worktrees }을(를) 옮기지 못했습니다({ $reason }).
app-worktree-not-moved-first = ‘{ $worktree }’
app-worktree-not-moved-next = { $worktrees }, ‘{ $worktree }’
app-sidebar-not-kept = 사이드바 상태를 저장하지 못했습니다. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = 사용 가능
app-agent-logged-out = 로그인되어 있지 않음
app-agent-unknown = 상태를 확인하지 못했습니다
app-agy-missing = agy를 찾을 수 없습니다(PATH에 두거나 GASHO_AGY_BIN으로 지정하세요)
app-agy-hub-outdated = Gasho 서버를 { $version } 이상으로 업데이트하면 사용할 수 있습니다

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = 열림
app-ref-draft = 초안
app-ref-done = 완료
app-ref-not-planned = 계획되지 않음
app-ref-merged = 병합됨
app-ref-closed = 닫힘
app-ref-issue-opened = 님이 { $date }에 이슈를 열었습니다
app-ref-pr-opened = 님이 { $date }에 PR을 열었습니다
app-ref-pr-merged = · { $date }에 닫힘
app-ref-files = 파일 { $count }개
app-ref-no-changes = 변경 사항 없음
app-ref-sub-issues = 하위 이슈 { $done }/{ $total }
app-ref-no-sub-issues = 하위 이슈 없음
app-ref-comments = 댓글 { $count }개
app-ref-closed-on = { $date }에 닫힘
app-ref-missing = #{ $number } 항목을 찾을 수 없습니다
app-ref-failed = GitHub에서 불러오지 못했습니다
app-ref-gh-logged-out = 이 머신의 gh가 로그인되어 있지 않습니다. 터미널에서 gh auth login을 실행하면 표시됩니다.
app-ref-rate-limit = API 한도에 도달했습니다. 잠시 후 다시 시도하세요.
app-ref-gh-missing = 이 머신에 gh가 설치되어 있지 않습니다.

## Small parts

app-resize-tip = 드래그하여 너비 조절(두 번 클릭하면 원래 너비로)
app-undo = 실행 취소
app-badge = 확인 대기 중인 세션 { $count }개
app-desktop-comment = { $name } 네이티브 앱

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = 설정 파일의 위치를 정할 수 없습니다({ $variable } 변수를 설정하세요)
app-config-failed = 설정 파일을 읽거나 쓸 수 없습니다: { $error }
app-settings-not-kept = 설정을 저장하지 못했습니다. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = 이 기기는 등록되어 있지 않습니다.
app-hub-shuts-out = Gasho 서버가 이 기기의 네트워크에서 들어오는 연결을 허용하지 않습니다. 서버 설정(GASHO_ALLOW_NETS)을 확인하거나 https:// URL을 사용하세요.
app-hub-too-old = 연결한 gasho-hub가 너무 오래되었습니다. gasho-hub의 프로토콜은 { $protocol }이고, 이 앱이 지원하는 범위는 { $from }~{ $to }입니다.
app-hub-too-new = 이 GPUI 앱이 너무 오래되었습니다. gasho-hub의 프로토콜은 { $protocol }이고, 이 앱이 지원하는 범위는 { $from }~{ $to }입니다.
app-hub-url = URL은 http:// 또는 https://로 시작해야 합니다: { $url }
app-hub-not-there = { $url }에서 Gasho 서버가 응답하지 않습니다({ $why }). { $then }
app-hub-not-where-told = { $url }에서 안내한 { $hub }에서 Gasho 서버가 응답하지 않습니다({ $why })
app-hub-unreachable = Gasho 서버에 연결할 수 없습니다.
app-hub-status = { $path }에서 { $status } 상태를 반환했습니다
app-hub-status-alone = Gasho 서버에서 { $status } 상태를 반환했습니다
app-hub-status-why = Gasho 서버에서 { $status } 상태를 반환했습니다: { $why }
app-hub-odd-answer = { $path }의 응답이 Gasho 서버의 형식이 아닙니다
app-hub-not-ok = { $path }에서 ok: false를 반환했습니다
app-hub-not-json = { $path }의 응답이 { "{" }"hub"{ "}" } 형식의 JSON이 아닙니다
app-hub-not-url = { $path }의 hub가 URL이 아닙니다: { $value }
app-hub-redirect-not-followed = { $path }의 리디렉션 대상으로 자동 전환하지 않습니다. 서버를 옮겼다면 새 URL로 다시 등록하세요.
app-hub-not-followed = { $path }에서 안내한 주소({ $hub })로 자동 전환하지 않습니다. 서버를 옮겼다면 새 URL로 다시 등록하세요.
app-hub-no-cookie = Gasho 서버의 응답에 gasho_device 쿠키가 없습니다
app-hub-refused-too-often = 시도 횟수가 너무 많습니다. 몇 분 뒤에 코드를 다시 입력하세요.
app-hub-refused-code = 코드가 올바르지 않거나, 이미 사용되었거나, 만료되었습니다.
app-hub-refused = 오류({ $status }): { $why }
app-hub-answer-unread = 응답을 읽을 수 없습니다: { $error }
app-hub-file-unread = 파일을 읽지 못했습니다({ $status })
app-hub-file-unread-why = 파일을 읽지 못했습니다({ $status }): { $why }
app-hub-file-cut = 파일을 끝까지 읽지 못했습니다: { $error }
app-hub-file-cut-or-changed = 통신이 도중에 끊겼거나 읽는 동안 파일이 바뀌었습니다
app-hub-file-size-unknown = 파일 크기를 확인하지 못했습니다
app-hub-file-refused = 작업 서버가 이 파일을 읽지 못했습니다(403)
app-hub-file-gone = 파일이 없습니다(삭제되었거나 이동됨)
app-hub-file-offline = 작업 서버가 오프라인이라 파일을 읽지 못했습니다(503)
app-hub-file-no-answer = 작업 서버가 응답하지 않았습니다(504)
app-hub-file-too-large = 파일이 너무 큽니다(최대 { $limit } MiB)
app-hub-image-failed = 이미지를 읽지 못했습니다: { $error }
app-hub-image-unread = 이미지를 읽지 못했습니다({ $status })
app-hub-download-failed = 파일을 다운로드하지 못했습니다({ $status })
app-hub-download-failed-why = 파일을 다운로드하지 못했습니다({ $status }): { $why }
app-hub-save-cut = 파일을 끝까지 저장하지 못했습니다: { $error }
app-hub-save-not-placed = 저장할 위치에 파일을 두지 못했습니다: { $error }
app-hub-no-temporary = 임시 파일을 만들지 못했습니다
app-hub-no-temporary-why = 임시 파일을 만들지 못했습니다: { $error }
app-hub-no-connection = gasho-hub에 연결할 수 없습니다: { $error }
app-hub-component-refused = 컴포넌트를 다운로드하지 못했습니다({ $status })
app-hub-component-refused-why = 컴포넌트를 다운로드하지 못했습니다({ $status }): { $why }
app-hub-component-failed = 컴포넌트를 다운로드하지 못했습니다: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = 다른 업데이트가 진행 중입니다. 끝날 때까지 기다리세요.
app-update-unreachable = 다운로드 사이트에 연결할 수 없습니다: { $error }
app-update-status = 다운로드 사이트에서 { $status } 상태를 반환했습니다
app-update-answer-unread = 다운로드 사이트의 응답을 읽을 수 없습니다: { $error }
app-update-cut = 다운로드가 중간에 끊겼습니다: { $error }
app-update-no-folder = 업데이트용 폴더를 만들 수 없습니다: { $error }
app-update-no-lock = 업데이트용 잠금을 얻을 수 없습니다: { $error }
app-update-not-written = 다운로드한 파일을 저장할 수 없습니다: { $error }
app-update-wrong-size = { $file }의 크기({ $came } B)가 다운로드 사이트에서 안내한 크기({ $told } B)와 다릅니다
app-update-wrong-sha256 = { $file }의 SHA-256이 다운로드 사이트에서 안내한 값과 다릅니다
app-update-not-unpacked = { $file }의 압축을 풀 수 없습니다: { $error }
app-update-bad-path = 압축 파일에 링크나 압축 파일 밖을 가리키는 경로가 있습니다: { $path }
app-update-without-app = { $file }에 이 앱이 들어 있지 않습니다
app-update-no-program = 압축 파일에 실행할 수 있는 프로그램이 없습니다
app-update-not-run = 새 버전을 실행할 수 없습니다: { $error }
app-update-run-failed = 새 버전을 실행할 수 없습니다({ $status })
app-update-says-nothing = 새 버전에서 어떤 앱인지 응답하지 않습니다
app-update-says-unread = 새 버전의 응답을 읽을 수 없습니다
app-update-other-app = 압축 파일의 내용이 { $told }이(가) 아니라 { $found }입니다
app-update-not-started = 업데이트 프로세스를 시작할 수 없습니다: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = { $url }에 연결할 수 없습니다: { $error }
app-ws-cookie = 저장된 토큰을 쿠키에 넣을 수 없습니다
app-ws-no-wait = WebSocket 대기를 준비할 수 없습니다: { $error }
app-ws-no-thread = WebSocket 스레드를 시작할 수 없습니다: { $error }
app-ws-handshake = 핸드셰이크 시간이 초과되었습니다
app-ws-ping = gasho-hub가 ping에 응답하지 않습니다
app-ws-closed = gasho-hub가 연결을 닫았습니다
app-ws-closed-code = gasho-hub가 연결을 닫았습니다({ $code })
app-ws-closed-why = gasho-hub가 연결을 닫았습니다({ $code }: { $reason })
app-ws-cut = gasho-hub와의 연결이 끊어졌습니다
app-ws-kind = 이 종류의 연결은 기다릴 수 없습니다
app-ws-address = { $host }의 주소를 찾을 수 없습니다
app-ws-full = gasho-hub가 메시지를 받지 않아 보내지 못했습니다
app-ws-too-large = 메시지가 너무 커서 보내지 못했습니다

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = 페이지에 gashoHost가 없습니다
app-page-version = gashoHost의 버전이 일치하지 않습니다(페이지: { $page }, 이 앱: { $app })
app-page-stopped = 앱이 중지되었습니다: { $error }
app-page-no-reason = 페이지에서 이유를 알려 주지 않았습니다
app-page-no-answer = 페이지가 응답하지 않았습니다
app-direct-registers-both = 이 컴퓨터의 gasho-daemon도 함께 등록되며, 섹션과 설정은 그대로 유지됩니다.
app-direct-back = 등록하지 않고 사용
app-direct-moved = 이 컴퓨터의 gasho-daemon이 Gasho 서버에 등록되었습니다. 이어서 사용하려면 이 기기도 등록하세요.
app-direct-not-registered = 이 컴퓨터의 gasho-daemon을 등록하지 못했습니다: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Android 앱이 호스트를 제공하지 않았습니다
