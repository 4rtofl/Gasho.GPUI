# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = 사용하려면 { $name }의 gasho-daemon을 0.9.0 이상으로 업데이트하세요.
dialogs-working-server = 작업 서버
dialogs-sessions = 세션 { $count }개
dialogs-rename-run = 변경
dialogs-renaming = 변경 중…
dialogs-not-renamed = 이름을 변경하지 못했습니다
dialogs-not-deleted = 삭제하지 못했습니다
dialogs-not-removed = ‘{ $name }’: { $error }
dialogs-session-gone = 세션을 찾지 못했습니다

## Registering repositories

dialogs-repos-title = 저장소 추가 또는 제거
dialogs-repos-note = 추가한 저장소의 worktree는 Gasho에 대화가 없어도 사이드바에 표시됩니다. 저장소는 작업 서버마다 따로 추가합니다.
dialogs-repos-no-server = 작업 서버가 없습니다.
dialogs-repos-old = 이 작업 서버의 gasho-daemon이 오래되어 저장소를 추가할 수 없습니다. gasho-daemon을 업데이트하세요.
dialogs-repos-offline = 연결되면 추가한 저장소가 여기에 표시됩니다.
dialogs-repos-none = 추가한 저장소가 없습니다.
dialogs-repos-worktrees = worktree { $count }개
dialogs-repos-unregister = 제거
dialogs-repos-unregistering = 제거 중…
dialogs-repos-not-unregistered = 제거하지 못했습니다.
dialogs-repos-offered = 추가할 저장소
dialogs-repos-search = 저장소 이름이나 경로로 필터
dialogs-repos-no-match = 일치하는 저장소가 없습니다.
dialogs-repos-offers-old = 이 작업 서버의 gasho-daemon이 오래되어 저장소를 추천할 수 없습니다. gasho-daemon을 업데이트하면 추천 목록이 표시됩니다.
dialogs-repos-none-trusted = Claude Code가 신뢰하는 폴더에 Git 저장소가 없습니다.
dialogs-repos-all-registered = Claude Code가 신뢰하는 폴더의 저장소를 모두 추가했습니다.
dialogs-repos-other-folder = 목록에 없는 폴더 추가(worktree 폴더나 worktree를 모아 둔 폴더를 입력하면 그 저장소를 추가합니다)
dialogs-repos-register = 추가
dialogs-repos-not-absolute = 폴더를 절대 경로로 입력하세요.
dialogs-repos-registered = 추가했습니다: { $path }
dialogs-repos-not-registered = 추가하지 못했습니다.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = 이 저장소를 제거하시겠습니까?
dialogs-repo-unregister-does = { $server }에 추가한 저장소 목록에서 { $name }을(를) 제거합니다. 폴더와 파일은 삭제되지 않습니다.
dialogs-repo-unregister-staying = 세션이 있는 worktree { $count }개({ $sessions })는 제거한 뒤에도 목록에 남습니다.
dialogs-repo-unregister-leaving = 세션이 없는 worktree { $count }개는 목록에서 사라집니다.
dialogs-repo-unregister-run = 제거
dialogs-repo-unregister-running = 제거 중…
dialogs-repo-unregister-failed = 저장소를 제거하지 못했습니다.

## Naming a worktree, and several at once

dialogs-worktree-name-note = 모든 기기의 사이드바에 브랜치 이름 대신 이 이름이 표시됩니다. 이름을 지우면 브랜치 이름으로 돌아갑니다.
dialogs-worktree-name-clear = 이름 지우기
dialogs-worktree-names-title = worktree { $count }개의 이름 변경
dialogs-worktree-names-note = 현재 이름(이름이 없으면 브랜치 이름)에 있는 ‘찾을 텍스트’를 모두 ‘바꿀 텍스트’로 바꿉니다.
dialogs-worktree-names-search = 찾을 텍스트
dialogs-worktree-names-replace = 바꿀 텍스트
dialogs-worktree-names-cleared = { $branch }(이름 지움)
dialogs-worktree-names-unchanged = 변경 없음
dialogs-worktree-names-run = { $count }개 변경

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = 이 worktree를 삭제하시겠습니까?
dialogs-worktree-remove-does = 디스크에서 worktree 폴더를 삭제합니다(git worktree remove).
dialogs-worktree-remove-ends = 안에 있는 세션 { $count }개를 종료하고, 디스크에서 worktree 폴더를 삭제합니다(git worktree remove).
dialogs-worktree-remove-ends-claude = 안에 있는 세션 { $count }개의 Claude Code를 종료하고, 디스크에서 worktree 폴더를 삭제합니다(git worktree remove).
dialogs-worktree-remove-stops = { " " }작업 중인 세션은 도중에 중지됩니다.
dialogs-worktree-remove-kept = 대화 기록은 { $server }에 남습니다.
dialogs-worktree-remove-branch = 로컬 브랜치 { $branch }도 삭제
dialogs-worktree-remove-forced = 변경 사항을 버리고 삭제
dialogs-worktree-no-branch = (없음)
dialogs-changes-uncommitted = 커밋하지 않은 변경 사항 { $count }개
dialogs-changes-unpushed = 푸시하지 않은 커밋 { $count }개
dialogs-worktree-kept = { $changes }가 있어 삭제하지 않았습니다. 삭제하면 이 내용은 사라집니다.
dialogs-worktree-removing = 삭제하고 있습니다.
dialogs-worktree-server-gone = 해당 작업 서버가 목록에서 제거되었습니다.
dialogs-bulk-remove-title = worktree { $count }개를 삭제하시겠습니까?
dialogs-bulk-remove-kept = 대화 기록은 각 작업 서버에 남습니다.
dialogs-bulk-remove-left-out = 삭제하지 않는 worktree
dialogs-bulk-remove-branches = 각 로컬 브랜치도 삭제
dialogs-bulk-remove-has = { $changes }가 있습니다
dialogs-bulk-remove-with-changes = worktree { $count }개는 커밋하지 않은 변경 사항이나 푸시하지 않은 커밋이 있어 삭제하지 않았습니다. 삭제하면 이 내용은 사라집니다.
dialogs-bulk-remove-done = 삭제됨
dialogs-bulk-remove-run = worktree { $count }개 삭제
dialogs-bulk-remove-running = 삭제 중…({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = 이 worktree의 대화를 Gasho로 옮기시겠습니까?
dialogs-end-outside-note = Gasho 외부(Orca나 터미널)에서 열려 있는 다음 대화의 Claude Code를 종료합니다.
dialogs-end-outside-working = Gasho 외부(Orca나 터미널)에서 열려 있는 다음 대화의 Claude Code를 종료합니다. 작업 중인 대화는 도중에 중지됩니다.
dialogs-end-outside-kept = 대화 기록은 { $server }에 남습니다. 계속할 대화는 탭 왼쪽의 지난 대화에서 Gasho로 다시 열 수 있습니다.
dialogs-end-outside-run = Claude Code 종료
dialogs-end-outside-running = 종료 중…
dialogs-end-outside-failed = Claude Code를 종료하지 못했습니다
dialogs-end-outside-changed = 대상 대화나 작업 상태가 바뀌었습니다. 목록을 확인한 뒤 ‘Claude Code 종료’를 다시 누르세요.
dialogs-end-outside-none-left = Gasho 외부에 종료할 세션이 더 이상 없습니다.
dialogs-end-outside-no-server = 해당 작업 서버를 찾지 못했습니다.
dialogs-end-outside-offline = 해당 작업 서버가 오프라인입니다.
dialogs-end-outside-old = 이 작업 서버는 Gasho 외부의 세션을 종료하는 기능을 지원하지 않습니다.

## Forking a session

dialogs-fork-title = 포크
dialogs-fork-note = 지금까지의 대화를 이어받은 새 세션을 같은 폴더에서 시작합니다. 원래 세션도 계속 사용할 수 있습니다.
dialogs-fork-name = 새 세션 이름(공식 앱에도 이 이름으로 표시)
dialogs-fork-name-codex = 새 세션 이름(Codex에도 이 이름으로 표시)
dialogs-fork-name-of = { $name }(포크)
dialogs-fork-name-empty = 이름을 입력하세요.
dialogs-fork-name-long = 이름은 60자까지 입력할 수 있습니다.
dialogs-fork-name-control = 이름에는 줄바꿈이나 제어 문자를 사용할 수 없습니다.
dialogs-fork-account-own = { $name }(원래 세션과 같음)
dialogs-fork-run = 포크
dialogs-fork-running = 시작하는 중…
dialogs-fork-failed = 세션을 포크하지 못했습니다.
dialogs-fork-opened = 포크한 세션을 열었습니다.

## Renaming a session

dialogs-session-rename-claude = Gasho와 공식 앱에 표시되는 이름을 변경합니다. Claude Code에는 /rename으로 전달합니다(작업 중이면 작업이 끝난 뒤).
dialogs-session-rename-codex = Gasho와 Codex에 표시되는 이름을 변경합니다.
dialogs-session-rename-antigravity = Gasho에 표시되는 이름을 변경합니다. Antigravity의 대화 제목은 그대로 유지됩니다.
dialogs-session-rename-qwen = Gasho에 표시되는 이름을 변경합니다. Qwen Code의 대화 제목은 그대로 유지됩니다.
dialogs-session-renamed = 이름을 변경했습니다.
dialogs-session-not-renamed = 이름을 변경하지 못했습니다.

## Deleting a session

dialogs-session-remove-title = 이 세션을 삭제하시겠습니까?
dialogs-session-remove-does = Gasho의 목록에서 ‘{ $name }’을(를) 제거합니다.
dialogs-session-remove-does-claude = ‘{ $name }’의 Claude Code를 종료하고 Gasho의 목록에서 제거합니다.
dialogs-session-remove-stops = { " " }진행 중인 작업은 도중에 중지됩니다.
dialogs-session-remove-unsent = { " " }전송을 기다리는 메시지 { $count }개는 보내지 않습니다.
dialogs-session-remove-kept = 대화 기록은 { $server }에 남습니다. 탭 왼쪽의 지난 대화에서 다시 열 수 있습니다.
dialogs-session-remove-kept-terminal = 대화 기록은 { $server }에 남습니다. 터미널에서 { $command } 명령으로 다시 열 수 있습니다.
dialogs-session-remove-kept-codex = 대화는 Codex에 남습니다. { $server }에서 codex resume으로 열 수 있습니다.
dialogs-session-remove-kept-agent = 대화는 { $server }의 { $agent }에 남습니다. 탭 왼쪽의 지난 대화에서 다시 열 수 있습니다(보낸 이미지는 복원되지 않습니다).

## The menus a right click opens

dialogs-menu-rename = 이름 변경…
dialogs-menu-delete = 삭제…
dialogs-menu-unregister = 제거…
dialogs-menu-unregister-named = { $name } 제거…
dialogs-menu-worktrees = 선택한 worktree { $count }개
dialogs-menu-worktrees-kept = 선택한 worktree 중 삭제할 수 있는 것이 없습니다.
dialogs-menu-fork = 포크…
dialogs-menu-pin = 탭 고정
dialogs-menu-unpin = 탭 고정 해제
dialogs-menu-account-add = { $server }에 추가
dialogs-menu-account-add-old = 사용하려면 gasho-daemon을 업데이트하세요
dialogs-menu-account-default = { $provider }의 기본 계정으로 설정
dialogs-menu-account-cvp = CVP 켜짐
dialogs-menu-account-cvp-note = Opus, Sonnet, Mythos 세션의 모델 이름에 ‘CVP’ 표시
dialogs-menu-account-remove = 제거…
dialogs-menu-account-logout = 로그아웃…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = 확인
dialogs-plugin-button-yes = 계속
