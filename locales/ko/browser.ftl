# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser 열기
browser-close = IntegratedBrowser 닫기

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = 새 탭
browser-close-tab = 탭 닫기
browser-widen = 대화 위로 넓히기
browser-put-beside = 대화 옆으로 되돌리기
browser-go-forward = 앞으로
browser-stop-loading = 중지
browser-more-actions = 더 보기
browser-address-hint = URL 또는 포트 번호

## The menu

browser-page-width = 페이지 너비
browser-width-of-panel = 패널 너비
browser-width-of-tablet = 태블릿
browser-width-of-phone = 휴대전화
browser-open-in-default = 기본 브라우저에서 열기
browser-clear-site-data = 쿠키 및 저장된 데이터 삭제

## The pages offered

browser-ports = 사용 중인 포트
browser-ports-of = { $server }에서 사용 중인 포트
browser-recent-pages = 최근 페이지

## Why there is no page

browser-starting = 브라우저 여는 중…
browser-not-opened = 브라우저를 열지 못했습니다
browser-no-chromium = Chromium이 설치되어 있지 않습니다
browser-needs-chromium = 브라우저를 사용하려면 { $server }에 Chromium을 다운로드해야 합니다.
browser-fetch-chromium = Chromium 다운로드
browser-fetching-chromium = Chromium 다운로드 중
browser-unreachable = { $place }에 연결할 수 없습니다
browser-port-unused = { $server }에 이 포트에서 연결을 기다리는 프로그램이 없습니다.
browser-open-place = { $place } 열기
browser-reconnecting = Gasho 서버에 다시 연결하는 중…
browser-server-unknown = 이 작업 서버에 대한 정보가 없습니다.
browser-old-daemon = 이 작업 서버의 gasho-daemon이 오래되어 브라우저를 열 수 없습니다. gasho-daemon을 업데이트하세요.
browser-session-gone = 이 세션은 작업 서버에 없습니다.

## Errors

browser-only-web = http 또는 https 주소만 열 수 있습니다.
browser-address-unreadable = 이 주소를 읽을 수 없습니다.
browser-address-too-long = 이 주소는 너무 깁니다.
browser-not-copied = 복사하지 못했습니다. { $error }
browser-copied-in-part = 선택한 텍스트가 길어 처음 100,000자만 복사했습니다.
browser-paste-too-long = 붙여넣을 텍스트가 너무 깁니다(최대 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = 처음 { $count }개 옵션만 표시 중

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = 댓글 추가
browser-comment-end = 끝내기(Esc)
browser-comment-hint = 댓글 쓰기
browser-comment-post-now = 바로 게시
browser-comment-post = 게시
browser-comment-put = 추가
browser-comment-delete = 삭제
browser-comment-maybe-sent = 전송되지 않았을 수 있음
browser-comments-show = 댓글 목록 보기
browser-comments-hide = 댓글 목록 닫기
browser-comments-post-all = 댓글 모두 게시
browser-comments-post-all-now = 모두 게시
browser-comments-count = 댓글 { $count }개
browser-comments-none = 댓글이 없습니다.
browser-comments-not-sent = 댓글을 보내지 못했습니다
browser-comments-not-sent-why = 댓글을 보내지 못했습니다. { $why }
browser-session-takes-none = 지금은 이 세션에 보낼 수 없습니다.
browser-comments-answer-first = 질문이나 권한 요청에 먼저 답변한 뒤 게시하세요.
browser-comments-too-long = 한 번에 { $max }자까지 보낼 수 있습니다. 댓글을 줄이거나 짧게 쓰세요.
browser-comment-post-now-not-kept = ‘바로 게시’ 설정을 저장하지 못했습니다. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = 화면을 캡처해 대화에 첨부
browser-console-attach = 대화에 첨부
browser-console-errors = 콘솔(오류 { $count }개)
browser-console-empty = 아직 아무것도 없습니다.

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = 쿠키와 저장된 데이터를 삭제하시겠습니까?
browser-data-note = ‘{ $session }’의 브라우저에서 연 사이트에서 로그아웃됩니다.
browser-data-clear-now = 삭제
browser-data-clearing = 삭제 중…
browser-data-not-open = 브라우저가 열려 있지 않습니다.
