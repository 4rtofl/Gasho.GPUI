# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = 파일
files-new = 새 파일
files-new-tip = 이 폴더에 새 파일 만들기
files-edit = 편집
files-edit-tip = 이 파일 편집
files-edit-read-only = 이 파일에는 쓸 수 없습니다(읽기 전용)
files-stop-editing = 취소
files-save-tip = 저장(Ctrl+S, ⌘S)

## A new file

files-new-name = 새 파일 이름(이 폴더에 만듭니다)
files-create = 만들기
files-creating = 만드는 중…
files-not-created = 파일을 만들지 못했습니다.
files-name-missing = 파일 이름을 입력하세요.
files-name-spaces = 파일 이름의 앞뒤에는 공백을 사용할 수 없습니다.
files-name-not-allowed = 이 이름은 사용할 수 없습니다.
files-name-slash = 이름에는 /를 사용할 수 없습니다. 다른 폴더에 만들려면 먼저 그 폴더를 여세요.
files-name-control = 파일 이름에는 줄바꿈이나 제어 문자를 사용할 수 없습니다.
files-name-long = 파일 이름이 너무 깁니다.

## The files of a folder

files-empty-folder = 빈 폴더입니다.
files-truncated = 이름순으로 처음 { $count }개를 표시하고 있습니다.
files-read-at = { $time }에 불러옴
files-outside = 폴더 외부
files-outside-tip = 세션 폴더의 외부를 가리키는 링크는 열 수 없습니다.
files-broken-link = 깨진 링크
files-cannot-open = 열 수 없음
files-unsaved = 저장 안 됨

## A file

files-changed = { $time } 수정됨
files-lines = { $count }줄
files-crlf = 줄바꿈이 CRLF인 파일입니다. 저장할 때도 CRLF를 유지합니다.
files-read-only = 읽기 전용
files-unsaved-changes = 저장하지 않은 변경 사항
files-saved = 저장됨({ $time })
files-view = 미리 보기
files-source = 텍스트
files-wrap = 자동 줄바꿈
files-wrap-tip = 긴 줄을 자동으로 줄바꿈
files-too-large = 파일이 너무 커서 표시할 수 없습니다({ $size }). 텍스트는 1 MB, 이미지는 5 MB까지 표시할 수 있습니다.
files-not-text = 텍스트 파일이 아니므로(바이너리이거나 인코딩이 UTF-8이 아님) 표시하지 않습니다.
files-empty-file = 빈 파일입니다.
files-encoding-auto = 자동
files-view-only = 보기 전용
files-view-only-tip = UTF-8로 올바르게 읽을 수 있는 파일만 편집하고 저장할 수 있습니다
files-crlf-view-only = 줄바꿈이 CRLF인 파일입니다.
files-loading = 불러오는 중…
files-line-too-long = 한 줄이 너무 길어 표시하지 않습니다. 문자 인코딩이 다르면 위의 칸에서 다시 선택하세요.
files-not-text-in-encoding = 텍스트로 읽을 수 없어 표시하지 않습니다. 위의 칸에서 다른 문자 인코딩을 선택하면 읽을 수도 있습니다.

## Saving a file

files-not-saved = 파일을 저장하지 못했습니다.
files-conflict = 편집을 시작한 뒤에 이 파일이 변경되었습니다(Claude가 변경했을 수 있습니다). 덮어쓰면 그 변경 사항은 사라집니다.
files-conflict-refused = 파일을 저장하지 않았습니다. 편집을 시작한 뒤에 이 파일이 변경되었습니다(Claude가 변경했을 수 있습니다). 덮어쓰면 그 변경 사항은 사라집니다.
files-overwrite = 덮어쓰기
files-discard-and-reload = 편집 내용을 버리고 다시 불러오기
files-discard-and-reload-question = 편집한 내용을 버리고 현재 파일을 다시 불러오시겠습니까?
files-discard-question = 저장하지 않은 변경 사항을 버리고 편집을 끝내시겠습니까?
files-leave-title = 사이트에서 나가시겠습니까?
files-leave-detail = 변경 사항이 저장되지 않을 수 있습니다.
files-leave = 나가기
files-view-not-kept = 파일 표시 방식을 저장하지 못했습니다. { $error }

## A picture

files-image-loading = 이미지를 불러오는 중…
files-image-format = 이 형식의 이미지는 표시할 수 없습니다({ $type }).
files-image-unreadable = 이미지 데이터를 읽지 못했습니다.
files-image-not-decoded = 이미지를 디코딩하지 못했습니다. { $error }
files-image-not-read = 이미지로 읽을 수 없어 표시하지 않습니다.
files-image-too-large = 이미지가 너무 커서 표시할 수 없습니다({ $size }). 이미지는 5 MB까지 표시할 수 있습니다.
files-image-previous = 이전 이미지(←)
files-image-next = 다음 이미지(→)
files-image-scale = 배율
files-image-fit = 화면에 맞춤
files-image-fit-tip = 이미지 전체가 보이는 크기로 되돌리기

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = 세션으로 돌아가기
files-panel-width-not-kept = 패널 너비를 저장하지 못했습니다. { $error }
files-session-not-found = 이 세션을 찾을 수 없습니다. 세션이 종료되었거나 { $name }의 gasho-daemon이 연결되어 있지 않습니다.
files-session-not-found-unnamed = 이 세션을 찾을 수 없습니다. 세션이 종료되었거나 이 작업 서버의 gasho-daemon이 연결되어 있지 않습니다.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = 터미널
files-terminal-end = 셸 종료
files-terminal-opening = 여는 중…
files-terminal-reopen = 다시 열기
files-terminal-reconnecting = Gasho 서버에 다시 연결하는 중…
files-terminal-exited = 셸이 종료되었습니다.
files-terminal-exited-code = 셸이 종료되었습니다(종료 코드 { $code }).
files-terminal-exited-error = 터미널이 종료되었습니다: { $error }
files-terminal-not-opened = 터미널을 열지 못했습니다.
files-terminal-hub-old = 이 gasho-hub는 터미널을 지원하지 않습니다. gasho-hub를 업데이트하세요.
files-terminal-not-permitted = { $plugin }에는 터미널을 열 권한이 없습니다(gasho-plugin.json의 permissions).
files-terminal-server-unknown = 이 작업 서버를 알 수 없습니다.
files-terminal-daemon-old = 이 작업 서버의 gasho-daemon이 오래되어 터미널을 열 수 없습니다. gasho-daemon을 업데이트하세요.
files-terminal-no-session = 이 세션은 작업 서버에 없습니다.
