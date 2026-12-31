# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = 도구 호출 { $count }회
conversation-tool-input = 입력
conversation-tool-result = 결과({ $count }자)
conversation-tool-error = 오류({ $count }자)
conversation-tool-result-label = 결과
conversation-tool-no-result = (아직 없음)
conversation-tool-no-output = (출력 없음)
conversation-tool-failed = 오류
conversation-tools-failed = 오류 { $count }개
conversation-subagent = 서브에이전트
conversation-copy = 복사
conversation-copied = 복사됨

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = 작업 서버 ‘{ $server }’이(가) 오프라인입니다. 연결되면 나머지를 불러옵니다.
conversation-not-loaded = 대화를 불러오지 못했습니다: { $error }
conversation-empty = 아직 메시지가 없습니다
conversation-loading-older = 이전 메시지를 불러오는 중…

## Lines of the conversation

conversation-unreadable = 이 줄을 표시할 수 없습니다
conversation-interrupted = 중단됨
conversation-summarized = 대화를 요약했습니다
conversation-link-disabled = 안전을 위해 링크를 비활성화했습니다

## What the person sent

conversation-sent = 보낸 메시지
conversation-image = 이미지
conversation-pending-command = 실행 대기 중(작업이 끝나면 실행)
conversation-pending-running = 실행 중…
conversation-pending-message = 전송 대기 중(작업이 끝나면 전송)
conversation-pending-step = 전송 대기 중(현재 단계가 끝나면 전달)

## Files and images

conversation-press-to-show = { $name }(클릭하여 보기)
conversation-press-to-save = { $name }(클릭하여 저장)
conversation-press-to-enlarge = { $name }(클릭하여 크게 보기)
conversation-files-offline = 작업 서버가 오프라인이라 파일을 저장할 수 없습니다.
conversation-media-offline = 작업 서버가 오프라인이라 이미지와 동영상을 표시할 수 없습니다.
conversation-media-files-offline = 작업 서버가 오프라인이라 이미지와 동영상을 표시하거나 파일을 저장할 수 없습니다.
conversation-files-not-sent = 보내지 못했습니다: { $error }
conversation-no-reason = (이유가 기록되지 않음)
conversation-image-named = 이미지: { $name }
conversation-image-unsupported = { $name }: 이 형식은 표시할 수 없습니다({ $type })
conversation-image-missing = { $name }: 표시할 수 없습니다(파일이 삭제되었거나 이동되었을 수 있습니다)
conversation-type-unknown = 알 수 없는 형식

## An image over the whole window

conversation-viewer-previous = 이전(←)
conversation-viewer-next = 다음(→)
conversation-viewer-unsupported = 이 형식은 표시할 수 없습니다({ $type })
conversation-viewer-missing = 표시할 수 없습니다(파일이 삭제되었거나 이동되었을 수 있습니다)
conversation-viewer-unreadable = 이미지를 읽지 못했습니다. 파일이 없거나 작업 서버가 연결되어 있지 않을 수 있습니다.
conversation-viewer-scale = 배율
conversation-viewer-fit = 화면에 맞춤
conversation-viewer-fit-tip = 이미지 전체가 보이는 크기로 되돌리기
conversation-subtasks = 맡긴 작업
conversation-subtask-open = 열기
conversation-subtask-stop = 중지
conversation-subtask-stopping = 중지하는 중…
conversation-subtask-stop-tip = 이 작업을 중단합니다. 대화는 남아 있어 나중에 열 수 있습니다
conversation-subtask-not-stopped = 중지하지 못했습니다
conversation-subtask-full = 전체 화면으로 열기
conversation-subtasks-given = 맡긴 작업 { $count }개
conversation-subtask-working = 작업 중
conversation-subtask-done = 완료
conversation-subtask-stopped = 중지했습니다
conversation-subtask-unfinished = 완료되지 않음
conversation-subtask-not-started = 시작하지 못했습니다: { $error }
conversation-subtasks-used = 작업을 맡긴 에이전트
conversation-subtasks-more = 그 외 { $count }개
