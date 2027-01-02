# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = 开始
setup-method = 部署方式
setup-method-note = 随时都可以进行服务器部署。
setup-quick = 快速部署
setup-quick-note-mac = 在这台 Mac 上部署 Gasho。
setup-quick-note-pc = 在这台 PC 上部署 Gasho。
setup-servers = 服务器部署
setup-servers-note = 通过 SSH 连接到服务器，并在上面部署 Gasho。
setup-have-server = 已经有 Gasho 服务器？
setup-daemon-stopped = Daemon 未在运行
setup-daemon-not-ready = 无法准备 Daemon。
setup-back = 返回部署

## The machines

setup-step-machines = 机器
setup-step-software = 配套软件
setup-machines-title = 运行智能体的机器
setup-machines-note = 通过 SSH 连接，添加用作智能体工作区的机器。
setup-machines-none = 找不到曾经连接过的机器。
setup-machine-add = 添加机器
setup-os-unknown = 操作系统未知
setup-connecting = 正在连接
setup-ssh-unreachable = 无法连接到 { $host }。请检查地址，以及 SSH 服务器是否正在运行。
setup-next = 下一步

## Adding a machine

setup-add-title = 添加机器
setup-add-name = 显示名称
setup-add-host = 主机名
setup-add-more = 高级设置
setup-add-port = 端口（可选）
setup-add = 添加
setup-add-required = 请输入显示名称和主机名。
setup-port-invalid = 端口请输入 1 到 65535 之间的数字。
setup-add-already = { $host } 已添加。

## Editing how a machine is connected to

setup-edit = 编辑连接信息
setup-edit-user = 用户名
setup-edit-address = 机器地址
setup-edit-port = 端口
setup-edit-rejoins = 保存后，将使用新的信息重新连接。
setup-edit-required = 请输入用户名和机器地址。
setup-edit-listed = { $host } 已在列表中。

## Connecting to a machine

setup-connect-title = 连接到机器
setup-ssh-going = 正在通过 SSH 连接…
setup-trust = 这是首次连接此机器。请核对指纹。要继续连接吗？
setup-trust-yes = 是
setup-trust-no = 否
setup-checking = 正在检查
setup-print-write = 输入指纹
setup-print-label = 在机器上查到的指纹
setup-print-match = 核对并连接
setup-print-required = 请输入指纹。
setup-print-differs = 指纹不一致。
setup-password = 密码
setup-connect = 连接
setup-password-required = 请输入密码。
setup-password-wrong = 密码错误。请重新输入。
setup-refused = 无法使用 SSH 密钥连接，并且该机器不允许密码认证。
setup-refused-mac = 请先将这台 Mac 的公钥添加到该机器，然后重新连接。
setup-refused-pc = 请先将这台 PC 的公钥添加到该机器，然后重新连接。

## What is to be installed, before it is

setup-confirm-title = 确认安装
setup-confirm-daemon = 要安装 Daemon 的机器
setup-confirm-daemon-note = Daemon 是常驻后台的应用，供 Gasho 控制智能体。
setup-confirm-windows = 无法通过 SSH 在 Windows 机器上安装 Daemon。
setup-relay = 中继服务器
setup-relay-note = Gasho 需要一台中继服务器来连接各个 Daemon。
setup-relay-windows = 在 Windows 机器上，需要自行安装中继服务器。请在所选机器上打开此文件。要让其他机器连接，请在该机器的 Windows 防火墙中允许 TCP 端口 7742。
setup-relay-windows-off = { $machine } 上的中继服务器没有运行。请在该机器上打开下载的文件，然后重试。
setup-relay-best = 推荐
setup-relay-find = 搜索机器
setup-relay-none = 找不到机器。
setup-install = 安装
setup-terminal-run = 请在 { $machine } 的终端中运行以下命令。

## The agents, Git and the GitHub CLI

setup-software-title = 安装配套软件
setup-software-none = Claude Code、Codex、Antigravity、Qwen Code 中至少需要安装一个。
setup-install-all = 安装到所有机器
setup-login = 登录
setup-git-set = 设置
setup-choose-machine = 选择 { $product } 的机器
setup-do-install = 安装到 { $machine }
setup-do-login = 在 { $machine } 上登录
setup-do-git = 在 { $machine } 上设置
setup-waiting = 等待中
setup-installing = 正在安装
setup-failed = 失败
setup-logged-in = 已登录
setup-git-done = 已设置
setup-optional = 可选
setup-left = 还剩 { $count } 台
setup-installing-on = 正在安装到 { $machines }
setup-core-installing = 正在安装中继服务器和 Daemon
setup-not-installed = 无法在 { $machine } 上安装：{ $product }
setup-relay-unreachable = 无法连接到 { $host }。请检查地址，以及中继服务器是否正在运行。
setup-relay-shut-out = { $host } 上的中继服务器不接受来自 Tailscale 的连接。请在该机器的 ~/.config/gasho/hub.env 中写入 GASHO_ALLOW_NETS=lan,tailscale，然后重新启动 gasho-hub。
setup-relay-another = { $server } 不是所选的中继服务器。请检查地址。
setup-daemon-left = 无法取消 { $machine } 上 Daemon 的注册。请在该机器的终端中停止 Daemon。
setup-open = 打开 Gasho
setup-quick-title-mac = 这台 Mac 上的 Gasho
setup-quick-title-pc = 这台 PC 上的 Gasho
setup-quick-installing-mac = 正在这台 Mac 上安装
setup-quick-installing-pc = 正在这台 PC 上安装
setup-quick-agent = 安装智能体
setup-quick-failed = { $count } 项安装失败

## The terms agreed to before a product is installed

setup-terms-title = 安装 { $product }
setup-terms-note = 安装即表示同意以下条款。
setup-terms-on = 安装到：{ $machines }
setup-terms-use = 使用条款
setup-terms-commercial = 商业条款
setup-terms-consumer = 消费者条款
setup-terms-open = 打开 { $maker } 的{ $terms }
setup-agree = 同意并安装

## Logging in, and Git

setup-login-title = 在 { $machine } 上登录 { $product }
setup-quick-login = 登录 { $product }
setup-login-next = 接下来将在 { $machines } 上登录。
setup-git-title = 设置 Git
setup-git-note = 此名称和邮箱地址会记录在提交中。
setup-git-on = 机器：{ $machines }
setup-git-name = 名称
setup-git-email = 邮箱地址
setup-git-required = 请输入名称和邮箱地址。
setup-git-email-invalid = 请检查邮箱地址的格式。

## The server the person has already

setup-hub-title = 连接到中继服务器
setup-hub-address = 中继服务器地址
setup-hub-required = 请输入中继服务器地址。
setup-hub-invalid = 请检查地址的格式。
