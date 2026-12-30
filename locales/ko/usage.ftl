# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5시간
usage-week = 주간
usage-model-week = { $model } 주간
usage-limit = 한도
usage-span-minutes = { $count }분
usage-span-hours = { $count }시간
usage-span-days = { $count }일

## The limits' names where there is room

usage-five-hour-limit = 5시간 한도
usage-week-limit = 주간 한도
usage-week-limit-all = 주간 한도(모든 모델)
usage-week-limit-of = 주간 한도({ $name })
usage-five-hour-limit-of = 5시간 한도({ $name })
usage-plan-limit = 사용량 한도
usage-span-limit = { $span } 한도
usage-span-limit-of = { $span } 한도({ $name })

## When a limit starts again

usage-reset-done = 초기화됨
usage-reset-at = { $time }에 초기화
usage-reset-on = { $date }({ $weekday }) { $time }에 초기화
usage-reset-in = { $time } 후
usage-reset-until = { $time }까지
usage-week-day = 현재: 7일 중 { $day }일째

## The footer

usage-reconnecting = 다시 연결 중…
usage-connected-tip = Gasho 서버에 연결됨
usage-reconnecting-tip = Gasho 서버에 다시 연결하는 중
usage-context = 컨텍스트
usage-machine-memory = { $machine } 메모리
usage-memory-unsupported = 미지원

## The details the footer opens on

usage-memory-of = { $machine }의 메모리
usage-context-tokens = { $used } / { $size } 토큰
usage-from-reply = 마지막 응답 시점({ $when })
usage-from-claude = Claude.ai에서 읽은 값({ $when })
usage-from-agy = agy usage에서 읽은 값({ $when })
usage-from-codex = Codex에서 받은 값({ $when })
usage-from-codex-plan = Codex({ $plan } 요금제)에서 받은 값({ $when })
usage-offline = 작업 서버가 오프라인입니다. 마지막으로 받은 값을 표시하고 있습니다.
usage-reading = 사용량 한도를 읽는 중…
usage-reading-models = 모델별 주간 한도를 읽는 중…
usage-none-yet = Claude.ai 요금제를 사용하는 경우, 첫 응답 뒤에 사용량 한도가 표시됩니다.
usage-no-plan = 이 작업 서버의 Claude Code는 Claude.ai 요금제를 사용하지 않으므로 사용량 한도가 없습니다.
usage-models-by-login = 이 작업 서버의 Claude Code 로그인으로는 모델별 주간 한도를 읽을 수 없습니다.
usage-models-outdated = 이 작업 서버의 gasho-daemon이 오래되어 모델별 주간 한도를 읽을 수 없습니다.
usage-models-not-shown = { $problem } 모델별 주간 한도를 표시할 수 없습니다.
usage-read-again = 다시 시도

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = { $since } 전부터 데이터베이스(hub.db)에 쓰지 못하고 있습니다(마지막 실패: { $last }). 화면은 계속 업데이트되고 사용할 수 있지만, 그동안의 이벤트, 알림, 활동은 기록되지 않습니다. Gasho 서버 머신의 디스크 여유 공간과 hub.db에 쓸 수 있는지 확인하세요. { $error }
