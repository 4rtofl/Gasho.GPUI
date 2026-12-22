# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = 계정
accounts-note = 작업 서버별 Claude Code, Codex, Antigravity, API 연결 계정입니다.
accounts-note-two-agents = 작업 서버별 Claude Code와 Codex 계정입니다.
accounts-no-machines = 아직 작업 서버가 없습니다.
accounts-awaiting-machines = 작업 서버 목록을 기다리는 중…
accounts-no-agents = Claude Code와 Codex를 찾지 못했습니다.
accounts-agents-untold = 이 gasho-daemon은 에이전트의 상태를 알려 주지 않습니다.
accounts-daemon-too-old = 이 gasho-daemon은 이 화면에서 로그인하거나 계정을 전환하는 기능을 지원하지 않습니다. 업데이트하면 사용할 수 있습니다.
accounts-log-in-by-command = 로그인하려면 작업 서버에서 이 명령을 실행하세요.
accounts-none = 계정이 없습니다.
accounts-none-add = 계정이 없습니다. + 버튼으로 추가하세요.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API 연결
accounts-how-claude = 브라우저에서 로그인한 뒤 코드 붙여넣기
accounts-how-codex = 브라우저에서 기기 코드 입력
accounts-how-antigravity = Google로 로그인한 뒤 코드 붙여넣기
accounts-how-api = URL, 모델, API 키 등록

## An account

accounts-home = 이 머신의 기존 로그인
accounts-no-address = 주소를 알 수 없는 계정
accounts-this-one = 이 계정
accounts-state-ready = 사용 가능
accounts-state-logged-out = 로그인되어 있지 않음
accounts-state-unchecked = 상태를 확인하지 못했습니다
accounts-state-unknown = 상태를 알 수 없음
accounts-no-limits = Claude.ai 요금제가 아니므로 사용량 한도가 없습니다
accounts-reading-usage = 사용량을 불러오는 중…

## The buttons of the list

accounts-add = 계정 추가
accounts-log-in = 로그인
accounts-log-out = 로그아웃
accounts-make-default = 기본으로 설정

## What is asked before it is done

accounts-ask-switch = 지금 실행 중인 Codex 턴이 { $count }개 있습니다. 전환하면 Codex가 다시 시작되어 해당 턴이 중지됩니다. 전환하시겠습니까?
accounts-ask-log-out = { $name }에서 로그아웃하시겠습니까?
accounts-ask-log-out-default = { $name }에서 로그아웃하시겠습니까? 기본 계정이므로, 로그아웃하면 이 머신의 기존 로그인이 다시 기본 계정이 됩니다.
accounts-ask-log-out-of = { $name }({ $provider })에서 로그아웃하시겠습니까?
accounts-ask-log-out-in-use = 아래 세션이 { $name }을(를) 사용하고 있습니다. 로그아웃하면 이 세션들은 이 계정으로 계속할 수 없습니다. 그래도 로그아웃하시겠습니까?
accounts-ask-remove-api = API 연결 ‘{ $name }’을(를) 제거하시겠습니까? 키도 이 머신에서 삭제됩니다.
accounts-ask-remove-api-in-use = 아래 세션이 API 연결 ‘{ $name }’을(를) 사용하고 있습니다. 제거하면 이 세션들은 이 API 연결로 계속할 수 없습니다. 그래도 제거하시겠습니까?
accounts-switch-now = 중지하고 전환
accounts-log-out-now = 로그아웃
accounts-remove-now = 제거

## What was done, under the accounts

accounts-logged-in = 로그인했습니다.
accounts-logged-out = { $name }에서 로그아웃했습니다.
accounts-removed = { $name }을(를) 제거했습니다.
accounts-added = { $name }을(를) 추가했습니다.
accounts-cvp-on = { $name }의 CVP를 켰습니다. 이 계정의 Opus, Sonnet, Mythos 세션에서는 모델 이름에 ‘CVP’가 표시됩니다.
accounts-cvp-off = { $name }의 CVP를 껐습니다.
accounts-switched = { $name }(으)로 전환했습니다. 새로 시작하는 세션부터 사용합니다.
accounts-switched-stopped = { $name }(으)로 전환했습니다. Codex 턴 { $count }개가 중지되었습니다.
accounts-default-set = { $name }을(를) { $provider }의 기본 계정으로 설정했습니다. 새로 시작하는 세션부터 사용합니다.
accounts-default-set-stopped = { $name }을(를) { $provider }의 기본 계정으로 설정했습니다. Codex 턴 { $count }개가 중지되었습니다.
accounts-failed = 완료하지 못했습니다.

## A login under way

accounts-open-login-page = 로그인 페이지 열기
accounts-copy-url = URL 복사
accounts-login-page = 1. 로그인 페이지를 열고 로그인하세요.
accounts-login-enter-code = 2. 페이지에서 이 코드를 입력하세요.
accounts-login-paste-code = 2. 로그인한 뒤 페이지에 표시되는 코드를 붙여넣으세요.
accounts-code = 코드
accounts-send-code = 보내기
accounts-login-waiting = 로그인이 끝나기를 기다리는 중…
accounts-cancel-login = 취소

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = { $provider } 계정 추가
accounts-add-api-title = API 연결 등록
accounts-add-saved-on = { $machine }에 저장됩니다
accounts-add-done = { $detail }을(를) 추가했습니다
accounts-step-page = 로그인 페이지를 열고 로그인
accounts-step-google = Google 계정으로 로그인
accounts-step-enter-code = 페이지에서 이 코드 입력
accounts-step-paste-code = 로그인한 뒤 페이지에 표시되는 코드 붙여넣기
accounts-step-paste-code-google = 페이지에 표시된 인증 코드 붙여넣기
accounts-step-wait = 로그인이 끝날 때까지 기다리기
accounts-login-starting = 로그인을 시작하는 중…
accounts-login-again = 다시 시작
accounts-login-not-started = 로그인을 시작하지 못했습니다.
accounts-code-refused = 이 코드로 로그인하지 못했습니다.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = Anthropic 호환 API의 URL
accounts-api-model = 모델 이름
accounts-api-context = 컨텍스트(선택 사항)
accounts-api-key = API 키
accounts-api-key-note = 이 작업 서버에만 저장됩니다. Gasho 서버에는 남지 않습니다.
accounts-api-key-show = 키 표시
accounts-api-key-hide = 키 숨기기
accounts-api-name-wrong = 이름은 제어 문자 없이 1~{ $max }자여야 합니다.
accounts-api-model-wrong = 모델 이름은 제어 문자 없이 1~{ $max }자여야 합니다.
accounts-api-context-wrong = 컨텍스트는 1~{ $max }토큰이어야 합니다.
accounts-api-key-wrong = API 키는 공백과 제어 문자가 없는 1~{ $max }바이트의 한 줄이어야 합니다.
accounts-api-url-wrong = URL이 올바르지 않습니다.
accounts-api-url-scheme = URL은 https:// 또는 http://로 시작해야 합니다.
accounts-api-url-login = 사용자 이름이나 비밀번호가 들어 있는 URL은 사용할 수 없습니다.
accounts-api-url-far = http URL은 이 머신, 사설 주소, Tailscale 주소에만 사용할 수 있습니다. 그 외에는 https를 사용하세요.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = 계정 전환
accounts-switch-about = 이 세션을 일시 중지하고, 선택한 계정으로 같은 대화를 재개합니다. 프롬프트 캐시가 사라지므로 다음 응답은 더 오래 걸리고 사용량도 늘어납니다.
accounts-switch-about-paused = 일시 중지된 세션입니다. 다음에 재개할 때 선택한 계정을 사용합니다.
accounts-switch-current = 현재 계정: { $name }
accounts-switch-run = 전환
accounts-switch-running = 전환 중…
accounts-switch-failed = 계정을 전환하지 못했습니다.
accounts-switch-not-claude = Claude Code 세션만 계정을 전환할 수 있습니다.
accounts-switch-api-stays = API 연결로 진행 중인 대화는 다른 계정으로 전환할 수 없습니다(대화 내용을 다른 서비스로 보내지 않기 위해서입니다).
accounts-switch-in-turn = 턴이 진행되는 동안에는 계정을 전환할 수 없습니다. 세션이 입력 대기 상태가 되면 전환하세요.
accounts-switch-input-waits = 보낼 차례를 기다리는 프롬프트가 있습니다. 전송이 끝나고 세션이 입력 대기 상태가 되면 전환하세요.
accounts-switch-background = 백그라운드 작업이 실행 중입니다. 작업이 끝나거나 작업을 중지한 뒤에 전환하세요.
accounts-switch-no-target = 전환할 수 있는 계정이 없습니다. ‘계정’ 화면에서 로그인하세요.
