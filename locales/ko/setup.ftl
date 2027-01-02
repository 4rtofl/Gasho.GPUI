# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = 시작하기
setup-method = 구축 방법
setup-method-note = 서버 구축은 언제든지 할 수 있습니다.
setup-quick = 빠른 구축
setup-quick-note-mac = 이 Mac에 Gasho를 구축합니다.
setup-quick-note-pc = 이 PC에 Gasho를 구축합니다.
setup-servers = 서버 구축
setup-servers-note = SSH로 서버에 연결하여 Gasho를 구축합니다.
setup-have-server = 이미 Gasho 서버가 있습니까?
setup-daemon-stopped = Daemon이 중지되어 있습니다
setup-daemon-not-ready = Daemon을 준비하지 못했습니다.
setup-back = 서버 구축으로 돌아가기

## The machines

setup-step-machines = 머신
setup-step-software = 관련 소프트웨어
setup-machines-title = 에이전트를 실행할 머신
setup-machines-note = 에이전트의 작업 공간이 될 머신을 SSH 연결로 추가합니다.
setup-machines-none = 연결한 적이 있는 머신을 찾을 수 없습니다.
setup-machine-add = 머신 추가
setup-os-unknown = OS 알 수 없음
setup-connecting = 연결 중
setup-ssh-unreachable = { $host }에 연결할 수 없습니다. 주소와 SSH 서버가 실행 중인지 확인하세요.
setup-next = 다음

## Adding a machine

setup-add-title = 머신 추가
setup-add-name = 표시 이름
setup-add-host = 호스트 이름
setup-add-more = 고급 설정
setup-add-port = 포트(선택 사항)
setup-add = 추가
setup-add-required = 표시 이름과 호스트 이름을 입력하세요.
setup-port-invalid = 포트는 1~65535 사이의 숫자로 입력하세요.
setup-add-already = 이미 추가된 머신입니다: { $host }

## Editing how a machine is connected to

setup-edit = 연결 정보 편집
setup-edit-user = 사용자 이름
setup-edit-address = 머신 주소
setup-edit-port = 포트
setup-edit-rejoins = 저장하면 새 정보로 다시 연결합니다.
setup-edit-required = 사용자 이름과 머신 주소를 입력하세요.
setup-edit-listed = 이미 목록에 있습니다: { $host }

## Connecting to a machine

setup-connect-title = 머신에 연결
setup-ssh-going = SSH로 연결하는 중…
setup-trust = 처음 연결하는 머신입니다. 지문을 확인하세요. 계속 연결하시겠습니까?
setup-trust-yes = 예
setup-trust-no = 아니요
setup-checking = 확인 중
setup-print-write = 지문 입력
setup-print-label = 머신에서 확인한 지문
setup-print-match = 대조 후 연결
setup-print-required = 지문을 입력하세요.
setup-print-differs = 지문이 일치하지 않습니다.
setup-password = 비밀번호
setup-connect = 연결
setup-password-required = 비밀번호를 입력하세요.
setup-password-wrong = 비밀번호가 올바르지 않습니다. 다시 입력하세요.
setup-refused = SSH 키로 연결하지 못했고, 비밀번호 인증도 허용되지 않습니다.
setup-refused-mac = 이 Mac의 공개 키를 머신에 등록한 후 다시 연결하세요.
setup-refused-pc = 이 PC의 공개 키를 머신에 등록한 후 다시 연결하세요.

## What is to be installed, before it is

setup-confirm-title = 설치 확인
setup-confirm-daemon = Daemon을 설치할 머신
setup-confirm-daemon-note = Daemon은 Gasho가 에이전트를 제어할 수 있도록 항상 실행되는 앱입니다.
setup-confirm-windows = Windows 머신에는 SSH로 Daemon을 설치할 수 없습니다.
setup-relay = 중계 서버
setup-relay-note = Gasho에는 각 Daemon을 하나로 묶는 중계 서버가 필요합니다.
setup-relay-windows = Windows 머신에는 중계 서버를 직접 설치합니다. 선택한 머신에서 다음 파일을 여세요. 다른 머신에서 연결하려면 그 머신의 Windows 방화벽에서 TCP 포트 7742를 허용하세요.
setup-relay-windows-off = { $machine }에서 중계 서버가 실행되고 있지 않습니다. 다운로드한 파일을 그 머신에서 연 뒤 다시 시도하세요.
setup-relay-best = 권장
setup-relay-find = 머신 검색
setup-relay-none = 머신을 찾을 수 없습니다.
setup-install = 설치
setup-terminal-run = { $machine }의 터미널에서 다음 명령을 실행하세요.

## The agents, Git and the GitHub CLI

setup-software-title = 관련 소프트웨어 설치
setup-software-none = Claude Code, Codex, Antigravity, Qwen Code 중 하나 이상이 필요합니다.
setup-install-all = 모든 머신에 설치
setup-login = 로그인
setup-git-set = 설정
setup-choose-machine = { $product } 머신 선택
setup-do-install = { $machine }에 설치
setup-do-login = { $machine }에서 로그인
setup-do-git = { $machine }에서 설정
setup-waiting = 대기 중
setup-installing = 설치 중
setup-failed = 실패
setup-logged-in = 로그인됨
setup-git-done = 설정됨
setup-optional = 선택 사항
setup-left = { $count }대 남음
setup-installing-on = { $machines }에 설치 중
setup-core-installing = 중계 서버와 Daemon 설치 중
setup-not-installed = { $machine }에 { $product }을(를) 설치하지 못했습니다.
setup-relay-unreachable = { $host }에 연결할 수 없습니다. 주소와 중계 서버가 실행 중인지 확인하세요.
setup-relay-shut-out = { $host }의 중계 서버가 Tailscale에서 들어오는 연결을 받지 않습니다. 해당 머신의 ~/.config/gasho/hub.env에 GASHO_ALLOW_NETS=lan,tailscale을(를) 추가하고 gasho-hub를 다시 시작하세요.
setup-relay-another = { $server }은(는) 선택한 중계 서버가 아닙니다. 주소를 확인하세요.
setup-daemon-left = { $machine }의 Daemon 등록을 해제하지 못했습니다. 해당 머신의 터미널에서 Daemon을 중지하세요.
setup-open = Gasho 열기
setup-quick-title-mac = 이 Mac에서 Gasho
setup-quick-title-pc = 이 PC에서 Gasho
setup-quick-installing-mac = 이 Mac에 설치 중
setup-quick-installing-pc = 이 PC에 설치 중
setup-quick-agent = 에이전트 설치
setup-quick-failed = { $count }개를 설치하지 못했습니다

## The terms agreed to before a product is installed

setup-terms-title = { $product } 설치
setup-terms-note = 다음 약관에 동의하고 설치합니다.
setup-terms-on = 설치할 머신: { $machines }
setup-terms-use = 이용약관
setup-terms-commercial = 상업용 이용약관
setup-terms-consumer = 소비자 이용약관
setup-terms-open = { $maker }의 { $terms } 열기
setup-agree = 동의하고 설치

## Logging in, and Git

setup-login-title = { $machine }에서 { $product }에 로그인
setup-quick-login = { $product }에 로그인
setup-login-next = 다음은 { $machines }에서 로그인합니다.
setup-git-title = Git 설정
setup-git-note = 이 이름과 이메일 주소는 커밋에 기록됩니다.
setup-git-on = 머신: { $machines }
setup-git-name = 이름
setup-git-email = 이메일 주소
setup-git-required = 이름과 이메일 주소를 입력하세요.
setup-git-email-invalid = 이메일 주소 형식을 확인하세요.

## The server the person has already

setup-hub-title = 중계 서버에 연결
setup-hub-address = 중계 서버 주소
setup-hub-required = 중계 서버 주소를 입력하세요.
setup-hub-invalid = 주소 형식을 확인하세요.
