# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App을 업데이트할 수 있습니다
machines-can-update-both = Gasho App과 머신 { $count }대를 업데이트할 수 있습니다
machines-can-update = 머신 { $count }대를 업데이트할 수 있습니다
machines-update-all = 모두 업데이트
machines-checking = 최신 버전 확인 중
machines-all-latest = 모두 최신 버전입니다
machines-updating = 업데이트 중
machines-restarting = 다시 시작하는 중
machines-coming = Daemon 설치 중

## The page of a machine

machines-not-reached = 전원과 네트워크에 문제가 없으면 Daemon을 다시 시작하세요.
machines-restart = Daemon 다시 시작
machines-software = 소프트웨어
machines-screen = 화면 제어
machines-connection = 연결 및 버전
machines-edit = 편집
machines-unregister-title = ‘{ $name }’의 등록을 해제하시겠습니까?

## The devices that are no machine

machines-devices = 다른 기기
machines-device-add = 기기 추가
machines-devices-none = 등록된 기기가 없습니다.
machines-device-add-title = 기기 추가
machines-device-add-note = 새 기기에서 Gasho를 열고 중계 서버 주소와 이 코드를 입력하세요.
machines-device-address = 주소
machines-device-code = 등록 코드

## Updating (src/ui/trial/update_together.rs)

machines-update-to = { $version } 버전으로 업데이트하시겠습니까?
machines-update-one = { $name }: { $version } 버전으로 업데이트하시겠습니까?
machines-update-one-close = { $name }: { $version } 버전으로 업데이트하시겠습니까?
machines-update-lock = 끝날 때까지(1~2분) Gasho를 사용할 수 없습니다.
machines-update-goes-on = 세션은 계속 실행됩니다.
machines-update-app-last = 마지막으로 Gasho App을 다시 엽니다.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = 머신 업데이트 Gasho App Daemon Senju 에이전트 로그인 등록 코드
machines-shown-once-connected = 중계 서버에 연결되면 표시됩니다.
machines-none = 아직 머신이 없습니다
machines-count = 머신 { $count }대
machines-lost-relay = 중계 서버에 연결할 수 없습니다
machines-offline = 중계 서버에 연결되어 있지 않습니다
machines-db-failing = 중계 서버가 데이터베이스에 쓰지 못하고 있습니다
machines-does-not-check = 이 중계 서버는 최신 버전을 확인하지 않습니다
machines-lost-note = 다시 시작한 지 2분이 넘었는데도 연결할 수 없습니다. 머신의 로그를 확인하세요.
machines-lost-relay-note = 다시 시작한 지 2분이 넘었는데도 연결할 수 없습니다. 중계 서버의 머신에서 로그를 확인하세요.
machines-db-failed = { $elapsed } 전부터 데이터베이스(hub.db)에 쓰지 못하고 있습니다(마지막 실패: { $ago }). 화면은 계속 업데이트되고 사용할 수 있지만, 그동안의 이벤트, 알림, 활동은 기록되지 않습니다. 중계 서버 머신의 디스크 여유 공간과 hub.db에 쓸 수 있는지 확인하세요.
machines-agy-needs-relay = 중계 서버를 { $version } 이상으로 업데이트하면 사용할 수 있습니다
machines-update-relay-title = 중계 서버를 { $version } 버전으로 업데이트하시겠습니까?
machines-revert-relay-title = 중계 서버를 { $version } 버전으로 되돌리시겠습니까?
machines-restart-note = 세션은 중지되지 않습니다. 다시 시작하는 동안(약 10초)에는 이 머신의 상태를 받을 수 없습니다.

machines-gassho-on = 합장 모드 켬
machines-gassho-turn-off = 끄기
machines-gassho-switched-on = 합장 모드를 켰습니다. 응답의 이모지는 🙏만 쓰입니다.
machines-gassho-switched-off = 합장 모드를 껐습니다.
machines-gassho-not-saved = 합장 모드 설정을 저장하지 못했습니다. { $error }
