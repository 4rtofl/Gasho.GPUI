# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = 브랜치 그래프
graph-branches-not-kept = 브랜치 목록의 펼침 상태를 저장하지 못했습니다. { $error }

## The folder as it is now, under the title

graph-detached = 브랜치를 가리키지 않음(detached HEAD)
graph-read-at = { $time }에 불러옴
graph-changes = 커밋하지 않은 변경 사항: { $changes }
graph-staged = 스테이징됨 { $count }
graph-unstaged = 스테이징 안 됨 { $count }
graph-untracked = 추적 안 됨 { $count }
graph-no-changes = 커밋하지 않은 변경 사항 없음

## Branches

graph-branches = 브랜치({ $count })
graph-checked-out = 체크아웃됨
graph-open-on-github = GitHub에서 열기
graph-no-upstream = 업스트림 없음
graph-upstream-gone = 업스트림 삭제됨
graph-upstream-gone-tip = { $upstream } 브랜치가 삭제되었습니다
graph-in-sync = 동기화됨
graph-in-sync-tip = { $upstream } 브랜치와 같음
graph-ahead = { $upstream } 브랜치에 아직 푸시하지 않은 커밋 { $count }개
graph-behind = { $upstream } 브랜치에서 아직 풀하지 않은 커밋 { $count }개

## Commits

graph-commits = 커밋
graph-no-commits = 아직 커밋이 없습니다.
graph-truncated = 최신 { $count }개를 표시하고 있습니다.
graph-open-commit = GitHub에서 커밋 열기
graph-head-detached = HEAD(브랜치를 가리키지 않음)
graph-ref-checked-out = { $name }(체크아웃됨)
graph-ref-synced = { $name }. { $upstream } 브랜치와 같은 커밋
graph-ref-checked-out-synced = { $name }(체크아웃됨). { $upstream } 브랜치와 같은 커밋
graph-ref-remote = { $name }(원격)
graph-ref-tag = 태그 { $name }
