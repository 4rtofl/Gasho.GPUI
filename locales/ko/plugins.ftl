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
plugins-permissions = 권한: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = 작업 서버에서 실행되고 있지 않습니다.
plugins-old-daemon = gasho-daemon이 오래된 작업 서버가 있습니다.
plugins-not-in-catalog = GashoPlugins 카탈로그에 없습니다.
plugins-absorbed = 이제 Gasho에 포함된 기능입니다. 플러그인을 제거하세요.
plugins-two-themes = 테마가 두 개 이상 활성화되어 있으며, 적용 중인 테마는 { $theme }입니다. 사용하지 않는 테마를 비활성화하세요.
plugins-version-needs-api = { $version }에는 API { $api } 버전이 필요합니다.
plugins-needs-api = 이 Gasho에서는 사용할 수 없습니다(플러그인 API { $api } 필요).
plugins-disabled = 비활성화되어 있습니다.
plugins-in-development = 개발 중(폴더에 연결됨)
plugins-web-part = 화면에 추가되는 부분은 Gasho 데스크톱 앱에서 실행되지 않습니다(브라우저의 Gasho에서 사용하세요).

## Its detail

plugins-asks-nothing = 세션이나 worktree를 조작하지 않습니다
plugins-where = 실행 위치
plugins-where-everywhere = 앱과 모든 작업 서버
plugins-where-app = 앱에서만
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
plugins-waiting = 다른 변경이 끝나기를 기다리고 있습니다.
plugins-is-missing = 플러그인이 설치되어 있지 않습니다.
plugins-is-disabled = 플러그인이 비활성화되어 있습니다.
plugins-api-unsupported = 이 버전의 플러그인 API는 지원하지 않습니다.
plugins-result-unknown = Gasho 서버와의 연결이 끊어져 결과를 알 수 없습니다.
