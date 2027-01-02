# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = 開始
setup-method = 架設方式
setup-method-note = 隨時都可以進行伺服器架設。
setup-quick = 快速架設
setup-quick-note-mac = 在這台 Mac 上架設 Gasho。
setup-quick-note-pc = 在這台 PC 上架設 Gasho。
setup-servers = 伺服器架設
setup-servers-note = 透過 SSH 連線到伺服器，並在上面架設 Gasho。
setup-have-server = 已經有 Gasho 伺服器？
setup-daemon-stopped = Daemon 未在執行
setup-daemon-not-ready = 無法準備 Daemon。
setup-back = 返回架設

## The machines

setup-step-machines = 機器
setup-step-software = 周邊軟體
setup-machines-title = 執行代理程式的機器
setup-machines-note = 透過 SSH 連線，新增要作為代理程式工作區的機器。
setup-machines-none = 找不到曾經連線過的機器。
setup-machine-add = 新增機器
setup-os-unknown = 作業系統不明
setup-connecting = 連線中
setup-ssh-unreachable = 無法連線到 { $host }。請檢查位址，以及 SSH 伺服器是否正在執行。
setup-next = 下一步

## Adding a machine

setup-add-title = 新增機器
setup-add-name = 顯示名稱
setup-add-host = 主機名稱
setup-add-more = 進階設定
setup-add-port = 連接埠（選填）
setup-add = 新增
setup-add-required = 請輸入顯示名稱和主機名稱。
setup-port-invalid = 連接埠請輸入 1 到 65535 之間的數字。
setup-add-already = { $host } 已新增。

## Editing how a machine is connected to

setup-edit = 編輯連線資訊
setup-edit-user = 使用者名稱
setup-edit-address = 機器位址
setup-edit-port = 連接埠
setup-edit-rejoins = 儲存後，會以新的資訊重新連線。
setup-edit-required = 請輸入使用者名稱和機器位址。
setup-edit-listed = { $host } 已在清單中。

## Connecting to a machine

setup-connect-title = 連線到機器
setup-ssh-going = 正在透過 SSH 連線…
setup-trust = 這是第一次連線到這台機器。請核對指紋。要繼續連線嗎？
setup-trust-yes = 是
setup-trust-no = 否
setup-checking = 檢查中
setup-print-write = 輸入指紋
setup-print-label = 在機器上查到的指紋
setup-print-match = 比對並連線
setup-print-required = 請輸入指紋。
setup-print-differs = 指紋不相符。
setup-password = 密碼
setup-connect = 連線
setup-password-required = 請輸入密碼。
setup-password-wrong = 密碼錯誤。請重新輸入。
setup-refused = 無法使用 SSH 金鑰連線，而且這台機器不允許密碼驗證。
setup-refused-mac = 請先將這台 Mac 的公開金鑰加入該機器，再重新連線。
setup-refused-pc = 請先將這台 PC 的公開金鑰加入該機器，再重新連線。

## What is to be installed, before it is

setup-confirm-title = 確認安裝
setup-confirm-daemon = 要安裝 Daemon 的機器
setup-confirm-daemon-note = Daemon 是常駐在背景的應用程式，讓 Gasho 能控制代理程式。
setup-confirm-windows = 無法透過 SSH 在 Windows 機器上安裝 Daemon。
setup-relay = 中繼伺服器
setup-relay-note = Gasho 需要一台中繼伺服器來串連各個 Daemon。
setup-relay-windows = 在 Windows 機器上，需要自行安裝中繼伺服器。請在所選機器上開啟此檔案。要讓其他機器連線，請在該機器的 Windows 防火牆中允許 TCP 連接埠 7742。
setup-relay-windows-off = { $machine } 上的中繼伺服器沒有執行。請在該機器上開啟下載的檔案，然後再試一次。
setup-relay-best = 建議
setup-relay-find = 搜尋機器
setup-relay-none = 找不到機器。
setup-install = 安裝
setup-terminal-run = 請在 { $machine } 的終端機中執行下列指令。

## The agents, Git and the GitHub CLI

setup-software-title = 安裝周邊軟體
setup-software-none = Claude Code、Codex、Antigravity、Qwen Code 至少需要安裝一個。
setup-install-all = 安裝到所有機器
setup-login = 登入
setup-git-set = 設定
setup-choose-machine = 選擇 { $product } 的機器
setup-do-install = 安裝到 { $machine }
setup-do-login = 在 { $machine } 上登入
setup-do-git = 在 { $machine } 上設定
setup-waiting = 等待中
setup-installing = 安裝中
setup-failed = 失敗
setup-logged-in = 已登入
setup-git-done = 已設定
setup-optional = 選用
setup-left = 還剩 { $count } 台
setup-installing-on = 正在安裝到 { $machines }
setup-core-installing = 正在安裝中繼伺服器和 Daemon
setup-not-installed = 無法在 { $machine } 上安裝：{ $product }
setup-relay-unreachable = 無法連線到 { $host }。請檢查位址，以及中繼伺服器是否正在執行。
setup-relay-shut-out = { $host } 上的中繼伺服器不接受來自 Tailscale 的連線。請在該機器的 ~/.config/gasho/hub.env 中寫入 GASHO_ALLOW_NETS=lan,tailscale，然後重新啟動 gasho-hub。
setup-relay-another = { $server } 不是所選的中繼伺服器。請檢查位址。
setup-daemon-left = 無法取消 { $machine } 上 Daemon 的註冊。請在該機器的終端機中停止 Daemon。
setup-open = 開啟 Gasho
setup-quick-title-mac = 這台 Mac 上的 Gasho
setup-quick-title-pc = 這台 PC 上的 Gasho
setup-quick-installing-mac = 正在這台 Mac 上安裝
setup-quick-installing-pc = 正在這台 PC 上安裝
setup-quick-agent = 安裝代理程式
setup-quick-failed = { $count } 項安裝失敗

## The terms agreed to before a product is installed

setup-terms-title = 安裝 { $product }
setup-terms-note = 安裝即表示同意下列條款。
setup-terms-on = 安裝到：{ $machines }
setup-terms-use = 使用條款
setup-terms-commercial = 商業條款
setup-terms-consumer = 消費者條款
setup-terms-open = 開啟 { $maker } 的{ $terms }
setup-agree = 同意並安裝

## Logging in, and Git

setup-login-title = 在 { $machine } 上登入 { $product }
setup-quick-login = 登入 { $product }
setup-login-next = 接下來會在 { $machines } 上登入。
setup-git-title = 設定 Git
setup-git-note = 這個名稱和電子郵件地址會記錄在 commit 中。
setup-git-on = 機器：{ $machines }
setup-git-name = 名稱
setup-git-email = 電子郵件地址
setup-git-required = 請輸入名稱和電子郵件地址。
setup-git-email-invalid = 請檢查電子郵件地址的格式。

## The server the person has already

setup-hub-title = 連線到中繼伺服器
setup-hub-address = 中繼伺服器位址
setup-hub-required = 請輸入中繼伺服器位址。
setup-hub-invalid = 請檢查位址的格式。
