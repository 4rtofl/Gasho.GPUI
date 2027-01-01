# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = 홈
sidebar-devices = 기기
sidebar-devices-update = 업데이트
sidebar-plugins = 플러그인
sidebar-automations = 자동화
sidebar-more = 기타 도구
sidebar-more-plugin = { $name } 플러그인
sidebar-more-settings = 사이드바 항목 설정
sidebar-settings = 설정
sidebar-accounts = 계정
sidebar-accounts-login = 로그인 필요
sidebar-mark-updates = 업데이트 { $count }개 있음
sidebar-mark-notices = 알림 { $count }개 있음
sidebar-mark-update = 업데이트 있음
sidebar-reconnecting = 다시 연결 중…

## The Reactions

sidebar-reactions-none = 아직 Reaction이 없습니다
sidebar-reactions-unfold = 펼치기
sidebar-reactions-fold = 접기
sidebar-reactions-by-run = 최근 실행순
sidebar-reactions-not-run = 아직 실행되지 않음

## The list of worktrees

sidebar-worktrees = worktree
sidebar-worktrees-of = worktree · { $repos }
sidebar-clone = 저장소 복제
sidebar-order-reset = 최근 사용순으로 되돌리기
sidebar-list-not-started = 아직 시작되지 않았습니다
sidebar-list-not-shown = { $plugin }의 목록을 표시할 수 없어 worktree를 표시하고 있습니다(이유는 플러그인 화면에서 확인하세요).
sidebar-list-trouble = 사이드바의 세션 목록: { $why }
sidebar-worktree-deleting = 삭제 중
sidebar-worktree-waiting = 확인 대기
sidebar-worktree-unfold = 펼치기
sidebar-worktree-fold = 접기
sidebar-worktree-branch = 브랜치 { $branch }
sidebar-worktree-folder = 폴더 { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = 저장소로 필터
sidebar-filter-grouping = 그룹화 기준
sidebar-filter-flat = 없음
sidebar-filter-by-repo = 저장소
sidebar-filter-by-status = 작업 중/유휴
sidebar-filter-by-hand = 직접 정한 상태
sidebar-filter-view = 보기
sidebar-filter-nest = worktree 중첩 표시
sidebar-filter-manage = 저장소 추가 또는 제거…
sidebar-filter-button = 필터 및 그룹화
sidebar-filter-button-on = 필터 및 그룹화({ $states })
sidebar-filter-on-repos = 필터: { $repos }
sidebar-filter-on-grouping = 그룹화 기준: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = 확인 대기
sidebar-group-waiting-tip = 권한 요청이나 질문에 대한 답변, 계획 승인을 기다리는 세션이 있는 worktree
sidebar-group-busy = 작업 중
sidebar-group-busy-tip = Claude가 작업 중인 세션이 있는 worktree
sidebar-group-idle = 유휴
sidebar-group-idle-tip = Claude가 다음 프롬프트를 기다리는 worktree
sidebar-group-offline-tip = 연결되지 않은 작업 서버에 세션이 있는 worktree
sidebar-group-none = 세션 없음
sidebar-group-none-tip = 세션이 없는 worktree(세션이 종료된 worktree와 추가한 저장소의 worktree이며, 연결되지 않은 작업 서버의 worktree도 포함)
sidebar-group-other = 기타
sidebar-group-outside = 저장소 외부
sidebar-group-outside-tip = { $machine } · 저장소 외부의 폴더
sidebar-group-folder-unknown = 알 수 없는 폴더
sidebar-group-waiting-count = 확인 대기 { $count }

## Starting a session from a heading

sidebar-launch-in = { $group }에서 새 세션 시작
sidebar-launch-with-agent = 에이전트를 선택하여 시작
sidebar-launch-with-account = 에이전트와 계정을 선택하여 시작
sidebar-launch-failed = 세션을 시작하지 못했습니다.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = 재개 중
sidebar-state-waiting = 확인 대기
sidebar-state-failed = 오류
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = 그 외 { $count }개

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = 이름을 입력하세요.
sidebar-name-too-long = 이름은 { $count }자까지 입력할 수 있습니다.
sidebar-name-control = 이름에는 줄바꿈이나 제어 문자를 사용할 수 없습니다.
sidebar-delete-outside = Git 저장소 외부의 폴더는 Gasho에서 삭제할 수 없습니다.
sidebar-delete-main = 저장소의 main worktree(저장소 폴더 자체)는 삭제할 수 없습니다.
sidebar-delete-outdated = { $machine }의 gasho-daemon이 오래되어 worktree를 삭제할 수 없습니다. gasho-daemon을 업데이트하세요.
sidebar-remove-outdated = { $machine }의 gasho-daemon이 오래되어 저장소를 제거할 수 없습니다. gasho-daemon을 업데이트하세요.
sidebar-remove-not-added = { $machine }에 추가하지 않은 저장소입니다.
