# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho 서버
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = 작업 서버 { $count }대
together-names-senju = Senju { $count }대
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } 버전이 나왔습니다
# { $names }: the list above, which ends in Latin letters…
together-summary-can = 업데이트 가능: { $names }
# …or does not.
together-summary-can-close = 업데이트 가능: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count }개를 { $version } 버전으로 업데이트하시겠습니까?
# Where they do not all go to one version.
together-ask-all = { $count }개를 업데이트하시겠습니까?
together-ask-together = 동시에 업데이트합니다. 끝날 때까지(1~2분) Gasho를 사용할 수 없습니다. 세션은 계속 실행됩니다.
together-ask-back = 제대로 시작되지 않은 항목은 자동으로 이전 버전으로 되돌립니다.
# Only when this app is one of them.
together-ask-app-last = 마지막으로 이 앱을 다시 엽니다. 아직 보내지 않은 글이 있으면 그 전에 물어봅니다.
# The last line of the dialog of one card's update.
together-ask-lock = 끝날 때까지 Gasho를 사용할 수 없습니다.
together-ask-senju = ‘{ $name }’의 gasho-senju를 { $version } 버전으로 업데이트하시겠습니까?
together-ask-senju-does = { $version } 버전을 설치하고 새 버전으로 전환한 다음 gasho-senju를 다시 시작합니다. 문제가 생기면 아무것도 변경하지 않습니다.
together-ask-senju-meanwhile = 다시 시작하는 동안(몇 초)에는 세션이 이 Senju를 제어할 수 없습니다.
# Under a working server in the list, where something waits on it.
together-ask-inputs = 전송을 기다리는 프롬프트가 { $count }개 있습니다. 모두 보낸 뒤에 전환합니다. 5분이 지나도 남아 있으면 이 작업 서버의 업데이트를 취소합니다.
together-ask-requests = 답변을 기다리는 권한 요청이 { $count }개 있습니다. 다시 시작한 뒤에는 Gasho에서 답변할 수 없으므로 터미널이나 공식 앱에서 답변하세요.
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = 변경 사항을 GitHub에서 보기
together-ask-run = 업데이트

## The panel over the whole window while the updates run

together-lock-title = { $count }개 업데이트 중
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = { $name } 업데이트 중
# …or does not.
together-lock-title-one-close = { $name } 업데이트 중
together-lock-sub = 끝날 때까지 Gasho를 사용할 수 없습니다. 세션은 계속 실행됩니다.
together-lock-leaving = { $version } 버전으로 다시 여는 중…
together-lock-failed = { $version } 버전으로 업데이트하지 못한 항목이 있습니다
together-lock-failed-sub = { $count }개는 아직 이전 버전입니다
together-lock-ready = { $version } 버전이 준비되었습니다
together-lock-ready-sub = 앱을 다시 열면 아직 보내지 않은 글이 사라집니다.
together-lock-ready-sub-files = 앱을 다시 열면 아직 보내지 않은 글과 저장하지 않은 파일 변경 사항이 사라집니다.
together-lock-done = { $version } 버전으로 업데이트했습니다
together-lock-later = 나중에
together-lock-reopen = 다시 열기
together-lock-close = 닫기

## A line of the panel: the step one update is at

together-step-starting = 업데이트 시작 중
together-step-install = 새 버전 설치 중
together-step-check = 시작할 수 있는지 확인 중
together-step-check-hub = 시작하고 데이터베이스를 열 수 있는지 확인 중
together-step-wait = 대기 중인 프롬프트가 전송되기를 기다리는 중
together-step-drain = 진행 중인 명령이 끝나기를 기다리는 중
together-step-restart = 전환하고 다시 시작하는 중
together-step-restart-hub = 전환하고 다시 시작하는 중
together-step-trial = 새 버전이 작동하는지 확인 중
# A step this version of the app does not know.
together-step-other = 진행 중
together-step-download = { $version } 버전 다운로드 중({ $percent }%)
together-step-checking = { $version } 버전 확인 중…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = 다른 업데이트가 끝나기를 기다리는 중
together-step-ready = { $version } 버전이 준비되었습니다
together-step-leaving = { $version } 버전으로 다시 여는 중…
together-step-done = 업데이트됨

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = { $version } 버전으로 업데이트하지 못했습니다({ $error }). 변경된 내용은 없습니다.
together-failed-plain = { $version } 버전으로 업데이트하지 못했습니다. 변경된 내용은 없습니다.
together-rolled-back = { $from } 버전이 시작되지 않아 { $to } 버전으로 자동으로 되돌렸습니다.
together-timed-out = { $version } 버전으로의 업데이트가 10분이 지나도 끝나지 않아 더 기다리지 않았습니다.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = { $version } 버전으로의 업데이트를 시작하지 못했습니다. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } 버전이 나왔습니다. 다시 업데이트하세요.
together-not-answered = 응답이 없었습니다.
together-gone = 등록이 해제되어 업데이트하지 못했습니다.

## A Senju's card

# In its 「…」.
together-senju-update = { $version } 버전으로 업데이트
together-senju-cannot = Gasho에서는 업데이트할 수 없습니다.
