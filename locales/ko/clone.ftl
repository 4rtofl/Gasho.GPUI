# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = 새 세션 시작
clone-launch-note = 작업 서버에서 세션을 시작합니다. Gasho에서 입력할 수 있습니다.
clone-launch-note-claude = 작업 서버에서 { $command }을 시작합니다. Gasho에서 입력할 수 있고, 공식 앱에서도 사용할 수 있습니다.
clone-launch-no-server = 세션을 시작할 수 있는 작업 서버가 없습니다. 연결되어 있고 세션용 터미널을 열 수 있는 작업 서버가 필요합니다(gasho-daemon doctor에서 터미널 항목을 확인하세요).
clone-launch-server = 작업 서버
clone-launch-name = 이름(선택 사항)
clone-launch-name-claude = 이름(선택 사항, 공식 앱에 이 이름으로 표시)
clone-launch-name-by-codex = 비워 두면 Codex가 이름을 정합니다
clone-launch-name-by-message = 비워 두면 첫 메시지로 정합니다
clone-launch-name-example = 예: Bobert 조사
clone-launch-agent = 에이전트
clone-launch-account-default = { $name }(기본)
clone-launch-other-folder = 다른 폴더 입력…
clone-launch-folder-example = /home/rg/repos/…(절대 경로)
clone-launch-folders-note = 목록에는 Claude Code가 신뢰하는 폴더와 그 상위 폴더가 표시됩니다. Claude Code가 아직 신뢰하지 않는 폴더라면, 세션을 시작하기 전에 신뢰할지 먼저 묻습니다.
clone-launch-folders-note-old = 목록에는 Claude Code가 이미 신뢰하는 폴더가 표시됩니다. 다른 폴더를 사용하려면 터미널을 열어 그 폴더에서 claude를 한 번 시작하고 폴더를 신뢰하세요.
clone-launch-start = 시작
clone-launch-starting = 시작하는 중…(최대 30초)
clone-launch-started = 세션을 시작했습니다.
clone-launch-open = 세션 열기

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = 폴더를 만들거나 저장소를 복제하려면 { $server }의 gasho-daemon을 0.10.0 이상으로 업데이트하세요.
clone-launch-new-folder = 새 폴더
clone-launch-from-github = GitHub에서 복제
clone-launch-new-folder-name = 선택한 폴더 안에 만들 폴더의 이름
clone-launch-make = 만들기
clone-launch-making = 만드는 중…
clone-launch-made = 폴더를 만들고 선택했습니다
clone-launch-not-made = 폴더를 만들지 못했습니다.
clone-launch-repo = 저장소(owner/name 또는 GitHub URL)
clone-launch-repo-example = 예: owner/repo
clone-launch-clone-name = 폴더 이름(선택 사항, 비워 두면 저장소 이름)
clone-launch-clone-name-empty = 복제할 폴더의 이름을 입력하세요.
clone-launch-clone-note = { $server }의 GitHub CLI로 { $command }을 실행합니다. gh에 로그인되어 있어야 합니다. 큰 저장소는 몇 분 정도 걸립니다.
clone-launch-clone = 복제
clone-launch-cloning = 복제하는 중…
clone-launch-cloned = { $repo } 저장소를 복제했습니다
clone-launch-pick-made = 이 폴더 사용

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code가 아직 이 폴더를 신뢰하지 않습니다
clone-trust-note = 신뢰하면 Claude Code가 이 폴더의 파일을 읽고 쓰고 명령을 실행할 수 있습니다. 폴더 안의 설정(.claude/settings.json의 권한과 hooks 등)도 사용됩니다. 직접 만든 폴더나 잘 아는 저장소만 신뢰하세요. 선택한 내용은 Claude Code에 저장되며, 다음부터는 묻지 않습니다.
clone-trust-warnings = Claude Code의 경고
clone-trust-mcp = 폴더의 .mcp.json에 MCP 서버가 있어도 Gasho는 활성화하지 않습니다(꺼진 상태로 세션을 시작합니다).
clone-trust-start = 신뢰하고 시작

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = 폴더 이름을 입력하세요.
clone-folder-name-spaces = 폴더 이름의 앞뒤에는 공백을 사용할 수 없습니다.
clone-folder-name-reserved = 이 이름은 사용할 수 없습니다.
clone-folder-name-slash = 폴더 이름에는 /를 사용할 수 없습니다.
clone-folder-name-control = 폴더 이름에는 줄바꿈이나 제어 문자를 사용할 수 없습니다.
clone-folder-name-dash = 이름 맨 앞에는 ‘-’ 기호를 사용할 수 없습니다.
clone-folder-name-long = 폴더 이름이 너무 깁니다.
clone-repo-empty = 복제할 저장소를 입력하세요.
clone-repo-long = 저장소의 이름 또는 URL이 너무 깁니다.
clone-repo-form = 저장소는 ‘owner/name’ 또는 GitHub URL로 입력하세요.
clone-parent-empty = 복제할 위치의 폴더를 입력하세요.
clone-parent-not-absolute = 복제할 위치의 폴더를 절대 경로로 입력하세요.

## The clone dialog: its box, and the steps under its list

clone-search-repo = 복제할 저장소(owner/name 또는 URL)
clone-search-place = 폴더를 찾거나 /로 시작하는 경로 입력
clone-search-name = 폴더 이름
clone-step-repo = 저장소
clone-step-place = 위치
clone-step-name = 이름
clone-step-clone = 복제
clone-status-cloning = 복제 중
clone-status-registering = 사이드바에 추가 중
clone-status-done = 완료
clone-status-not-registered = 추가하지 못했습니다

## Its list where no working server can clone

clone-no-server = 복제할 수 있는 작업 서버가 없습니다
clone-no-server-note = 연결되어 있고 gasho-daemon이 0.10.0 이상인 작업 서버가 필요합니다.
clone-servers = 작업 서버
clone-server-old = gasho-daemon이 0.10.0보다 오래됨

## Its list of the repositories

clone-repos-mine = 내 GitHub 저장소
clone-repos-loading = 불러오는 중
clone-repos-matching = 일치하는 저장소
clone-repos-no-match = 일치하는 저장소가 없습니다. owner/name 또는 URL을 입력하면 그대로 복제할 수 있습니다.
clone-repos-failed = 저장소 목록을 가져오지 못했습니다
clone-repos-failed-hint = owner/name 또는 URL을 입력하면 그대로 복제할 수 있습니다.
clone-repo-typed = 입력한 그대로 복제합니다

## Its list of the folders to clone into

clone-place-typed = 입력한 폴더
clone-place-repos = 추가한 저장소 { $count }개가 있는 폴더
clone-place-holder = 신뢰하는 폴더 { $count }개가 있는 폴더
clone-place-trusted = Claude Code가 신뢰하는 폴더
clone-place-no-match = 일치하는 폴더가 없습니다. /로 시작하는 경로를 입력하면 그 폴더에 복제할 수 있습니다.
clone-place-server-offline = 오프라인이라 지금은 복제할 수 없음
clone-place-server-old = 지금은 복제할 수 없음: gasho-daemon이 0.10.0보다 오래됨

## Its folder's name

clone-name-at = 복제할 위치
clone-name-does = { $repo } 저장소를 { $server }에 복제합니다
clone-name-taken = 이 폴더는 이미 있습니다. 다른 이름을 사용하세요.
clone-name-server-offline = { $server }이(가) 오프라인이라 지금은 복제할 수 없습니다. 다른 위치를 선택하세요.
clone-name-server-old = { $server }의 gasho-daemon이 0.10.0보다 오래되어 지금은 복제할 수 없습니다. 다른 위치를 선택하세요.

## The clone as it goes, and how it ended

clone-stage-register = 사이드바에 추가
clone-stage-wait = 큰 저장소는 최대 10분까지 걸릴 수 있습니다. 끝날 때까지 이 화면을 닫을 수 없습니다.
clone-done-start = 여기서 세션 시작
clone-failed = 복제하지 못했습니다
clone-failed-unknown = 복제하지 못했습니다.
clone-failed-again = 다른 저장소 선택
clone-not-registered = 복제했지만 추가하지 못했습니다
clone-not-registered-unknown = 이유를 알 수 없습니다.
clone-not-registered-again = 다시 추가

## The clone whose end is not known: the connection was lost

clone-lost-cloning = 복제되었는지 알 수 없습니다
clone-lost-cloning-hub = 복제하는 동안 Gasho 서버와의 연결이 끊어졌습니다. 작업 서버에서는 복제가 계속되고 있을 수 있습니다.
clone-lost-cloning-server = 복제하는 동안 작업 서버와 Gasho 서버의 연결이 끊어졌습니다. 작업 서버에서는 복제가 계속되고 있을 수 있습니다.
clone-lost-cloning-hint = 복제가 끝나면 이 폴더가 생깁니다. { $register }
clone-lost-cloning-server-hint = 복제가 끝나면 이 폴더가 생깁니다. 작업 서버가 다시 연결될 때까지 기다리세요. { $register }
clone-lost-registering = 복제했지만 추가되었는지 알 수 없습니다
clone-lost-registering-hub = 추가하는 동안 Gasho 서버와의 연결이 끊어졌습니다.
clone-lost-registering-server = 추가하는 동안 작업 서버와 Gasho 서버의 연결이 끊어졌습니다.
clone-lost-registering-hint = 사이드바 목록에 표시되지 않으면 { $register }
clone-lost-registering-server-hint = 작업 서버가 다시 연결된 뒤에도 사이드바 목록에 표시되지 않으면 { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = 폴더를 만들었습니다: { $path }
clone-left-folder-not-made = 폴더를 만들지 못했습니다: { $why }
clone-left-cloned = 복제했습니다: { $path }
clone-left-not-cloned = 복제하지 못했습니다: { $why }
clone-left-needs-trust = Claude Code가 이 폴더를 신뢰할지 묻고 있습니다. 세션을 다시 시작해 답변하세요.

## The panel that adds a repository, beside the worktrees' title

clone-add = 저장소 추가
clone-add-search = 저장소를 찾거나 /로 시작하는 경로 입력
clone-add-from-github = GitHub에서 복제…
clone-add-offered = 추가할 저장소
clone-add-typed = 입력한 폴더
clone-add-unreadable = 읽을 수 없는 저장소
clone-add-unregister = 제거
clone-add-done = 추가됨
clone-add-start = 세션 시작
clone-add-registered = 이미 추가됨
clone-add-failed = 추가하지 못했습니다.
clone-add-refused = { $name } 추가: { $why }

## What the panel says in place of repositories

clone-add-no-server = 작업 서버가 없습니다.
clone-add-none-connected = 연결된 작업 서버가 없습니다.
clone-add-server-offline = { $server }이(가) 오프라인입니다. 연결되면 저장소를 추가할 수 있습니다.
clone-add-server-old = { $server }의 gasho-daemon이 오래되어 저장소를 추가할 수 없습니다. gasho-daemon을 업데이트하세요.
clone-add-offers-old = { $server }의 gasho-daemon이 오래되어 저장소를 추천할 수 없습니다. gasho-daemon을 업데이트하면 추천 목록이 표시됩니다.
clone-add-no-match =
    일치하는 저장소가 없습니다.
    /로 시작하는 경로를 입력하면 목록에 없는 폴더도 추가할 수 있습니다.
clone-add-none-trusted =
    Claude Code가 신뢰하는 폴더에 Git 저장소가 없습니다.
    /로 시작하는 경로를 입력하면 다른 폴더를 추가할 수 있습니다.
clone-add-all-registered =
    찾은 저장소를 모두 추가했습니다.
    /로 시작하는 경로를 입력하면 다른 폴더도 추가할 수 있습니다.

## The sidebar's list while it is empty

clone-add-none-yet = 아직 저장소가 없습니다.
clone-add-none-shown = 표시할 저장소가 없습니다.
