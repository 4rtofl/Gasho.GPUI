# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = 기기
devices-machines = 작업 서버
devices-browsers = 브라우저
devices-add-machine = 작업 서버 등록
devices-add-browser = 브라우저 등록
devices-shown-once-connected = Gasho 서버에 연결되면 표시됩니다.
devices-no-machines = 아직 작업 서버가 없습니다
devices-no-senju = 아직 Senju가 없습니다

## The sentence at the top, and what it offers

devices-see-changes = 변경 사항 보기
devices-update-all = 모두 업데이트({ $count })
devices-updating-all = 업데이트 중({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = { $version } 버전으로 업데이트 중
devices-lost-machine = { $name }에 연결할 수 없습니다
devices-lost-machine-latin = { $name }에 연결할 수 없습니다
devices-lost-machine-since = 다시 시작한 지 2분이 넘었습니다
devices-lost-hub = Gasho 서버에 연결할 수 없습니다
devices-lost-hub-since = 다시 시작한 지 2분이 넘었습니다
devices-offline = Gasho 서버에 연결되어 있지 않습니다
devices-offline-note = 다시 연결되면 현재 상태가 표시됩니다
devices-some-not-updated = 업데이트하지 못한 항목이 있습니다
devices-some-not-updated-to = { $version } 버전으로 업데이트하지 못한 항목이 있습니다
devices-still-previous = { $count }개는 아직 이전 버전입니다
devices-not-logged-in = { $agent }에 로그인되어 있지 않습니다
devices-not-logged-in-note = { $machine }에서 { $agent }을(를) 사용할 수 없습니다
devices-db-failing = Gasho 서버가 데이터베이스에 쓰지 못하고 있습니다
devices-db-failing-note = 그동안의 이벤트, 알림, 활동은 기록되지 않습니다
devices-checking = 최신 버전 확인 중
devices-update-out = { $version } 버전이 나왔습니다
devices-can-update = 업데이트 가능: { $names }
devices-update-by-command = 해당 머신에서 명령으로 업데이트: { $names }
devices-machine-count = 작업 서버 { $count }대
devices-updated-to = { $version } 버전으로 업데이트했습니다
devices-does-not-check = 이 Gasho 서버는 최신 버전을 확인하지 않습니다
devices-check-failed = 최신 버전을 확인하지 못했습니다
devices-latest-unknown = 아직 최신 버전을 알 수 없습니다
devices-all-latest = 모두 최신 버전입니다
devices-checked = { $ago } 확인함
devices-check-now = 지금 확인

## The steps of an update

devices-step-install = 새 버전 설치 중
devices-step-check = 시작할 수 있는지 확인 중
devices-step-wait = 대기 중인 프롬프트가 전송되기를 기다리는 중
devices-step-restart = 전환하고 다시 시작하는 중
devices-step-trial = 새 버전이 작동하는지 확인 중
devices-step-unknown = 진행 중
devices-hub-step-check = 시작하고 데이터베이스를 열 수 있는지 확인 중
devices-hub-step-drain = 진행 중인 명령이 끝나기를 기다리는 중
devices-hub-step-restart = 전환하고 다시 시작하는 중
devices-hub-step-trial = 새 버전이 작동하는지 확인 중(약 1분, 시작하지 못하면 자동으로 이전 버전으로 돌아갑니다)
devices-trial = 새 버전이 작동하는지 확인 중(시작하지 못하면 자동으로 이전 버전으로 돌아갑니다)
devices-trial-for = 새 버전이 작동하는지 확인 중(약 { $length }, 시작하지 못하면 자동으로 이전 버전으로 돌아갑니다)
devices-minutes = { $count }분
devices-seconds = { $count }초

## The cards

devices-hub-version-unknown = gasho-hub · 버전 알 수 없음
devices-version-unknown = 버전 알 수 없음
devices-not-connected-yet = 아직 연결되지 않음
devices-this-device = 이 기기
devices-last-seen = 마지막 연결
devices-queued = 순서 대기 중

## What a card says when something is to be done about it

devices-lost-machine-note = 다시 시작한 지 2분이 넘었는데도 연결할 수 없습니다. 작업 서버의 로그를 확인하세요.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = 다시 시작한 지 2분이 넘었는데도 연결할 수 없습니다. Gasho 서버의 머신에서 로그를 확인하세요.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = 이 버전은 Gasho에서 업데이트할 수 없습니다. 이 명령으로 한 번 업데이트하면 다음부터는 Gasho에서 업데이트할 수 있습니다.
devices-machine-install-to = 이 버전은 Gasho에서 { $version } 버전으로 업데이트할 수 없습니다. 이 명령으로 한 번 업데이트하면 다음부터는 Gasho에서 업데이트할 수 있습니다.
devices-hub-install = 이 버전은 Gasho에서 업데이트할 수 없습니다. 이 명령을 한 번 실행하면 다음부터는 Gasho에서 업데이트할 수 있습니다.
devices-cannot-update = Gasho에서는 업데이트할 수 없습니다.
devices-update-failed = { $version } 버전으로 업데이트하지 못했습니다({ $ago }). 변경된 내용은 없습니다.
devices-rolled-back = { $from } 버전이 시작되지 않아 { $to } 버전으로 자동으로 되돌렸습니다({ $ago }).
devices-db-failed = { $elapsed } 전부터 데이터베이스(hub.db)에 쓰지 못하고 있습니다(마지막 실패: { $ago }). 화면은 계속 업데이트되고 사용할 수 있지만, 그동안의 이벤트, 알림, 활동은 기록되지 않습니다. Gasho 서버 머신의 디스크 여유 공간과 hub.db에 쓸 수 있는지 확인하세요.
devices-codex-old = Gasho에서 테스트한 { $version } 버전보다 오래됨
devices-agy-missing = agy를 찾을 수 없습니다(PATH에 두거나 GASHO_AGY_BIN으로 지정하세요)
devices-agy-needs-hub = Gasho 서버를 { $version } 이상으로 업데이트하면 사용할 수 있습니다

## The menu of a card

devices-menu-update = { $version } 버전으로 업데이트
devices-menu-revert = { $version } 버전으로 되돌리기
devices-unregister = 등록 해제

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = ‘{ $name }’의 gasho-daemon을 { $version } 버전으로 업데이트하시겠습니까?
devices-revert-machine-title = ‘{ $name }’의 gasho-daemon을 { $version } 버전으로 되돌리시겠습니까?
devices-update-hub-title = Gasho 서버를 { $version } 버전으로 업데이트하시겠습니까?
devices-revert-hub-title = Gasho 서버를 { $version } 버전으로 되돌리시겠습니까?
devices-update-all-title = { $count }개를 업데이트하시겠습니까?
devices-update-all-title-to = { $count }개를 { $version } 버전으로 업데이트하시겠습니까?
devices-update-run = 업데이트
devices-revert-run = 되돌리기
devices-update-starting = 시작하는 중…
devices-changes-since = { $version } 이후의 변경 사항을 GitHub에서 보기
devices-changes-tip = 변경 사항을 GitHub에서 보기
devices-machine-switches = 이미 설치된 { $version } 버전으로 전환하고 gasho-daemon을 다시 시작합니다.
devices-machine-installs = { $version } 버전을 설치하고 시작할 수 있는지 확인한 다음, 새 버전으로 전환하고 gasho-daemon을 다시 시작합니다. 문제가 생기면 아무것도 변경하지 않습니다.
devices-machine-restart = 세션은 중지되지 않습니다. 다시 시작하는 동안(약 10초)에는 이 작업 서버의 상태를 받을 수 없습니다.
devices-machine-goes-back = 새 버전이 제대로 시작되지 않으면({ $length } 안에 중지되면) 자동으로 이전 버전으로 돌아갑니다.
devices-inputs-wait = 전송을 기다리는 프롬프트가 { $count }개 있습니다. 모두 보낸 뒤에 전환합니다. 5분이 지나도 남아 있으면 업데이트를 취소합니다.
devices-inputs-wait-one = 전송을 기다리는 프롬프트가 { $count }개 있습니다. 모두 보낸 뒤에 전환합니다. 5분이 지나도 남아 있으면 이 작업 서버의 업데이트를 취소합니다.
devices-requests-wait = 답변을 기다리는 권한 요청이 { $count }개 있습니다. 다시 시작한 뒤에는 Gasho에서 답변할 수 없으므로 터미널이나 공식 앱에서 답변하세요.
devices-hub-switches = 이미 설치된 { $version } 버전으로 전환하고 Gasho 서버를 다시 시작합니다.
devices-hub-installs = { $version } 버전을 설치하고, 시작할 수 있는지와 데이터베이스(복사본)를 열 수 있는지 확인한 다음, 새 버전으로 전환하고 Gasho 서버를 다시 시작합니다. 문제가 생기면 아무것도 변경하지 않습니다.
devices-hub-drains = 진행 중인 명령(세션으로 보내기, 세션 시작, 플러그인 추가 등)이 끝나기를 기다린 뒤에 다시 시작합니다. 그동안에는 새 명령을 받지 않으며, 2분이 지나도 끝나지 않으면 업데이트를 취소합니다.
devices-hub-restart = 다시 시작하는 동안(몇 초)에는 Gasho에 연결할 수 없습니다. 세션은 작업 서버에서 계속 실행됩니다.
devices-hub-goes-back = 새 버전이 제대로 시작되지 않으면(1분 안에 중지되면) 자동으로 이전 버전으로 돌아갑니다.
devices-hub-reloads = 열려 있는 페이지는 다시 연결되면 새로 고침되어 새 화면이 표시됩니다. 입력창에 작성 중인 내용이 있는 페이지는 새로 고칠지 먼저 묻습니다.
devices-update-all-note = 위에서부터 순서대로 업데이트합니다. 세션은 중지되지 않습니다. 이 화면을 벗어나면 나머지는 업데이트하지 않습니다.

## Why an update did not go

devices-already-starting = 업데이트를 이미 시작하고 있습니다
devices-start-unconfirmed = 업데이트가 시작되었는지 확인하지 못했습니다.
devices-start-failed = 업데이트를 시작하지 못했습니다.
devices-start-failed-why = 업데이트를 시작하지 못했습니다
devices-not-started = { $version } 버전으로의 업데이트를 시작하지 못했습니다. { $why }
devices-gave-up = { $version } 버전으로의 업데이트가 10분이 지나도 끝나지 않아, 기다리지 않고 다음으로 넘어갔습니다.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = 기기 목록과 사이드바에 표시되는 이름을 변경합니다. 모든 기기에 같은 이름이 표시됩니다.
devices-rename-note = 기기 목록에 표시되는 이름을 변경합니다. 모든 기기에 같은 이름이 표시됩니다.
devices-unregistering = 등록 해제 중…
devices-unregister-this-title = 이 기기의 등록을 해제하시겠습니까?
devices-unregister-this-note = 지금 사용 중인 기기(‘{ $name }’)입니다. 등록을 해제하면 등록 화면으로 돌아가며, 다시 등록할 때까지 이 기기에서 Gasho를 사용할 수 없습니다.
devices-unregister-title = { $device }의 등록을 해제하시겠습니까?
devices-unregister-note = 등록을 해제하면 다시 등록할 때까지 사용할 수 없습니다.
devices-named = { $kind } ‘{ $name }’
devices-kind-machine = 작업 서버
devices-kind-browser = 브라우저

## Registering a device (src/ui/devices/register.rs)

devices-register-title = 기기 등록
devices-tab-browser = 브라우저
devices-tab-machine = 작업 서버
devices-code-new = 코드 발급
devices-code-issuing = 코드를 발급하는 중…
devices-code-failed = 코드를 발급하지 못했습니다.
devices-code-left = { $time } 남음
devices-code-expired = 만료됨
devices-code-again = 새 코드 발급
devices-register-browser = 새 기기에서 Gasho를 열고 이 코드를 입력하세요.
devices-register-machine = 등록할 머신에서 이 명령을 실행하세요.
devices-register-copy = 등록 코드 복사

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = 대화 { $count }개의 Claude Code를 종료했습니다. 탭 왼쪽의 지난 대화에서 Gasho로 다시 열 수 있습니다.
