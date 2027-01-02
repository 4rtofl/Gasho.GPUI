# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = 오케스트레이션

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = 이 세션이 오케스트레이터가 되어 다른 에이전트와 모델의 세션에 작업을 맡기고 결과를 정리합니다.
orchestration-commander-model = 오케스트레이터의 모델
orchestration-launch = 오케스트레이션으로 시작…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $agent } { $limit }
orchestration-limit-of-account = { $agent }({ $account }) { $limit }
orchestration-limit-of-model = { $model } 한도
orchestration-reached = { $limit }에 도달했습니다.
orchestration-used = { $limit }의 { $percent }%를 사용했습니다.
orchestration-near = { $limit }에 거의 도달했습니다.
orchestration-as-reached = { $limit }에 도달했기 때문
orchestration-as-used = { $limit }의 { $percent }%를 사용했기 때문
orchestration-as-near = { $limit }에 거의 도달했기 때문
orchestration-resets = { " " }{ $reset }됩니다.
orchestration-reset-done = { " " }이미 초기화되었습니다.
orchestration-stays-once-usable = 다시 사용할 수 있게 되면 이 대화에서 계속할 수 있습니다
orchestration-stays-after-reset = 초기화된 뒤에 이 대화에서 계속할 수 있습니다
orchestration-stays = 이 대화에서 그대로 계속할 수 있습니다
orchestration-not-switched = ‘전환 안 함’: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = 오케스트레이터 인계
orchestration-handoff-about = ‘인계하고 계속’을 누르면 선택한 모델이 새 오케스트레이터가 되어, 단계별 진행 상황과 진행 중인 작업을 이어받아 계속합니다. 이 대화는 그대로 남습니다.
orchestration-handoff-none = 지금 이어받을 수 있는 모델이 없습니다. 모두 사용할 수 없거나 남은 사용량이 적습니다. 이 대화는 그대로 남습니다.
orchestration-handoff-best = 권장
orchestration-handoff-keep = 전환 안 함
orchestration-handoff-go = 인계하고 계속
orchestration-handoff-going = 인계하는 중…
orchestration-handoff-failed = 처리하지 못했습니다. 다시 시도하세요.
orchestration-handoff-notice = ‘{ $session }’ 인계: { $says }
orchestration-rerouted = { $from }에서 { $to }(으)로 전환했습니다
orchestration-trust = 폴더 신뢰 확인
orchestration-trust-asks = 이 폴더를 신뢰하고 ‘{ $name }’ 작업을 시작할까요?
orchestration-trust-about = 신뢰하면 Claude Code가 이 폴더의 파일을 읽고 쓰고 명령을 실행할 수 있습니다. 폴더 안의 설정과 hooks가 확인 없이 실행될 수 있습니다. 선택한 내용은 Claude Code에 저장되며, 다음부터는 묻지 않습니다.
orchestration-trust-changed = Claude Code의 경고가 바뀌어 아직 폴더를 신뢰하지 않았습니다. 새 경고를 확인하고 다시 답하세요.
orchestration-trust-refusing = ‘신뢰 안 함’: 이 작업을 시작하지 않고 오케스트레이터에 알립니다
orchestration-trust-refuse = 신뢰 안 함
orchestration-trust-go = 신뢰하고 시작
orchestration-trust-going = 시작하는 중…
orchestration-trust-notice = ‘{ $name }’ 폴더 신뢰: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent }이(가) 설치되어 있지 않습니다
orchestration-logged-out = { $agent }에 로그인되어 있지 않습니다
orchestration-untold = { $agent }의 상태를 확인하지 못했습니다
orchestration-no-account = 이 API 연결이 없습니다

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = 역할 { $count }개 · { $changed }
orchestration-value-built-in = 내장 설정
orchestration-value-changed = 변경됨
orchestration-needs-update = 업데이트 필요
orchestration-old-hub = 이 설정을 저장할 수 있는 버전의 Gasho 서버(gasho-hub)가 필요합니다. gasho-hub를 업데이트하면 여기에서 변경할 수 있습니다.
orchestration-old-daemon = 이 설정을 지원하는 gasho-daemon을 사용하는 작업 서버가 없습니다. gasho-daemon을 업데이트하면 여기에서 변경할 수 있습니다.
orchestration-not-saved-yet = 여기에 표시된 내용은 아직 저장되지 않았습니다. 다른 기기와 gasho-daemon에는 이전 설정이 그대로 적용됩니다.
orchestration-not-kept = 저장하지 못했습니다: { $why }
orchestration-discard = 변경 사항 버리기
orchestration-save-again = 다시 저장
orchestration-reset = 기본값으로 재설정
orchestration-reset-ask = 오케스트레이션 설정을 모두 지우고 내장 기본값으로 재설정하시겠습니까? 추가한 역할과 수정한 특징도 지워집니다.
orchestration-reset-confirm = 내장 기본값으로 재설정

## Its orchestrator

orchestration-commander = 오케스트레이터
orchestration-commander-about = ‘새 세션 시작’ 화면에서 ‘오케스트레이션’을 켰을 때 처음에 선택되는 모델
orchestration-commander-none = 지정 안 함(시작할 때 선택)
orchestration-own-model = 기본 모델
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model }(API 연결)
orchestration-api-of = { $agent }의 API 연결

## Its roles

orchestration-roles = 역할별 모델
orchestration-roles-about = 오케스트레이터가 맡기는 작업의 역할입니다. 위에서부터 보아 사용할 수 있는 첫 번째 후보가 역할을 맡습니다. 모든 기기에 동일하게 적용됩니다.
orchestration-role = 역할
orchestration-role-model = 담당 모델
orchestration-role-and-model = 역할과 담당 모델
orchestration-role-own = 사용자 지정
orchestration-role-changed = 변경됨
orchestration-role-no-model = 지금 사용할 수 있는 모델이 없습니다
orchestration-role-others = 외 { $count }개
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon은 { $agent }에 처음 작업을 맡길 때 모델 목록을 읽습니다
orchestration-unread-short = 사용 가능 여부를 아직 알 수 없음
orchestration-role-reset = 이 역할을 내장 설정으로 재설정
orchestration-role-delete = 이 역할 삭제
orchestration-candidate-add = 모델 추가…
orchestration-candidate-remove = 후보에서 제거
orchestration-role-new = 역할 추가
orchestration-role-new-name = 역할 이름(예: 번역)
orchestration-role-new-model = 담당 모델…
orchestration-role-new-add = 추가
orchestration-role-no-name = 역할 이름을 입력하세요.
orchestration-role-there = ‘{ $name }’은(는) 이미 있습니다.
orchestration-role-pick-model = 역할을 맡을 모델을 선택하세요.
orchestration-role-too-many = 변경하거나 추가한 역할은 모두 합쳐 { $max }개까지 저장할 수 있습니다.

## The Effort of a role

orchestration-effort-recommended = 권장
orchestration-effort-recommended-of = 권장({ $levels })
orchestration-effort-range = { $usual }~{ $hard }
orchestration-effort-fixed = 고정
orchestration-effort-as-role = 역할과 동일
orchestration-effort-fixed-about = 오케스트레이터의 판단과 관계없이 이 Effort로 실행합니다. 모델에 이 Effort가 없으면 가까운 Effort를 사용합니다.
orchestration-effort-about = 오케스트레이터가 작업의 난이도에 맞춰 정합니다.
orchestration-effort-usual-about = 보통은 { $usual }입니다. 오케스트레이터가 작업에 맞춰 변경할 수도 있습니다.
orchestration-effort-range-about = 보통은 { $usual }, 어려운 작업은 { $hard }입니다. 오케스트레이터가 변경할 수도 있습니다.

## What the models are good at

orchestration-models = 모델의 특징
orchestration-models-about = 오케스트레이터가 작업을 맡길 모델을 선택할 때 읽습니다. 모든 기기에 동일하게 적용됩니다.
orchestration-models-others = 다른 모델({ $count })
orchestration-models-none = 아직 작성된 특징이 없습니다
orchestration-tags = 잘하는 일(쉼표로 구분)
orchestration-tags-example = 예: 빠른 처리, 조사
orchestration-tags-too-many = 잘하는 일은 { $max }개까지 입력할 수 있습니다.
orchestration-tag-too-long = 잘하는 일은 하나당 { $max }자까지 입력할 수 있습니다.
orchestration-note = 메모
orchestration-note-example = 예: Rust 코드 리뷰를 잘함
orchestration-model-reset = 내장 설정으로 재설정
orchestration-model-clear = 특징 지우기

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = 남은 사용량이 적을 때
orchestration-limits-about = 한도에 도달해 작업이 중지되지 않도록, 한도를 얼마나 사용했을 때 다른 모델로 전환할지 정합니다. 맡긴 작업은 자동으로 전환되고, 오케스트레이터는 먼저 확인한 뒤 전환됩니다. 모든 기기에 동일하게 적용됩니다.
orchestration-limits-worker = 맡긴 작업
orchestration-limits-worker-about = 이 비율까지 사용하면 작업이 역할의 다음 후보로 자동으로 전환됩니다
orchestration-limits-commander-about = 이 비율까지 사용하면 다른 모델에 인계할지 대화 화면에서 묻습니다
orchestration-limits-default = { $share }%(기본값)
