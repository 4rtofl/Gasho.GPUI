# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = 账号
accounts-note = 每台工作服务器上的 Claude Code、Codex、Antigravity 和 API 连接账号。
accounts-note-two-agents = 每台工作服务器上的 Claude Code 和 Codex 账号。
accounts-no-machines = 还没有工作服务器。
accounts-awaiting-machines = 正在等待工作服务器列表…
accounts-no-agents = 未找到 Claude Code 或 Codex。
accounts-agents-untold = 此 gasho-daemon 不会报告智能体的状态。
accounts-daemon-too-old = 此 gasho-daemon 不支持在此页面登录和切换账号。更新后即可使用。
accounts-log-in-by-command = 要登录，请在工作服务器上运行此命令。
accounts-none = 没有账号。
accounts-none-add = 没有账号。点击 + 添加。

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API 连接
accounts-how-claude = 在浏览器中登录，然后粘贴授权码
accounts-how-codex = 在浏览器中输入设备代码
accounts-how-antigravity = 使用 Google 登录，然后粘贴授权码
accounts-how-api = 填写 URL、模型和 API 密钥

## An account

accounts-home = 此机器上已有的账号
accounts-no-address = 地址未知的账号
accounts-this-one = 此账号
accounts-state-ready = 可用
accounts-state-logged-out = 未登录
accounts-state-unchecked = 无法检查状态
accounts-state-unknown = 状态未知
accounts-no-limits = 不是 Claude.ai 套餐，因此没有用量限额
accounts-reading-usage = 正在读取用量…

## The buttons of the list

accounts-add = 添加账号
accounts-log-in = 登录
accounts-log-out = 退出登录
accounts-make-default = 设为默认

## What is asked before it is done

accounts-ask-switch = 当前有 { $count } 个 Codex 轮次正在运行。切换会重启 Codex，这些轮次将会停止。仍要切换吗？
accounts-ask-log-out = 要退出登录 { $name } 吗？
accounts-ask-log-out-default = 要退出登录 { $name } 吗？这是默认账号，退出后默认账号将恢复为此机器上已有的账号。
accounts-ask-log-out-of = 要退出登录 { $name }（{ $provider }）吗？
accounts-ask-log-out-in-use = 以下会话正在使用 { $name }。退出登录后，这些会话将无法继续使用此账号。仍要退出登录吗？
accounts-ask-remove-api = 要移除 API 连接“{ $name }”吗？其密钥也会从此机器上删除。
accounts-ask-remove-api-in-use = 以下会话正在使用 API 连接“{ $name }”。移除后，这些会话将无法继续使用此连接。仍要移除吗？
accounts-switch-now = 停止并切换
accounts-log-out-now = 退出登录
accounts-remove-now = 移除

## What was done, under the accounts

accounts-logged-in = 已登录。
accounts-logged-out = 已退出登录 { $name }。
accounts-removed = 已移除 { $name }。
accounts-added = 已添加 { $name }。
accounts-cvp-on = 已为 { $name } 启用 CVP。此账号的 Opus、Sonnet、Mythos 会话会在模型名称旁显示“CVP”。
accounts-cvp-off = 已为 { $name } 禁用 CVP。
accounts-switched = 已切换到 { $name }。新会话将使用此账号。
accounts-switched-stopped = 已切换到 { $name }。{ $count } 个 Codex 轮次已停止。
accounts-default-set = { $name } 已设为 { $provider } 的默认账号。新会话将使用此账号。
accounts-default-set-stopped = { $name } 已设为 { $provider } 的默认账号。{ $count } 个 Codex 轮次已停止。
accounts-failed = 操作失败。

## A login under way

accounts-open-login-page = 打开登录页面
accounts-copy-url = 复制 URL
accounts-login-page = 1. 打开登录页面并登录。
accounts-login-enter-code = 2. 在页面上输入此设备代码。
accounts-login-paste-code = 2. 粘贴登录后页面上显示的授权码。
accounts-code = 授权码
accounts-send-code = 发送
accounts-login-waiting = 正在等待登录完成…
accounts-cancel-login = 取消

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = 添加 { $provider } 账号
accounts-add-api-title = 注册 API 连接
accounts-add-saved-on = 将保存在 { $machine } 上
accounts-add-done = 已添加 { $detail }
accounts-step-page = 打开登录页面并登录
accounts-step-google = 使用 Google 账号登录
accounts-step-enter-code = 在页面上输入此设备代码
accounts-step-paste-code = 粘贴登录后页面上显示的授权码
accounts-step-paste-code-google = 粘贴页面上显示的授权码
accounts-step-wait = 等待登录完成
accounts-login-starting = 正在开始登录…
accounts-login-again = 重新开始
accounts-login-not-started = 无法开始登录。
accounts-code-refused = 授权码无效。

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = Anthropic 兼容 API 的 URL
accounts-api-model = 模型名称
accounts-api-context = 上下文（可选）
accounts-api-key = API 密钥
accounts-api-key-note = 仅保存在此工作服务器上。Gasho 服务器不会保留。
accounts-api-key-show = 显示密钥
accounts-api-key-hide = 隐藏密钥
accounts-api-name-wrong = 名称必须为 1–{ $max } 个字符，且不能包含控制字符。
accounts-api-model-wrong = 模型名称必须为 1–{ $max } 个字符，且不能包含控制字符。
accounts-api-context-wrong = 上下文必须为 1–{ $max } 个 token。
accounts-api-key-wrong = API 密钥必须为一行，长度为 1–{ $max } 字节，且不能包含空格或控制字符。
accounts-api-url-wrong = URL 无效。
accounts-api-url-scheme = URL 必须以 https:// 或 http:// 开头。
accounts-api-url-login = URL 不能包含用户名或密码。
accounts-api-url-far = http URL 仅可用于本机、私有地址或 Tailscale 地址。其他情况请使用 https。

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = 切换账号
accounts-switch-about = 暂停此会话，并使用所选账号恢复同一对话。由于提示词缓存会失效，下一条回复耗时更长，用量也会更多。
accounts-switch-about-paused = 此会话已暂停。下次恢复时，将使用你选择的账号。
accounts-switch-current = 当前账号：{ $name }
accounts-switch-run = 切换
accounts-switch-running = 正在切换…
accounts-switch-failed = 无法切换账号。
accounts-switch-not-claude = 只有 Claude Code 会话可以切换账号。
accounts-switch-api-stays = 使用 API 连接的对话无法切换到其他账号（以免将对话内容发送到其他服务）。
accounts-switch-in-turn = 轮次进行期间无法切换账号。请等会话进入等待输入状态后再切换。
accounts-switch-input-waits = 还有提示词在排队等待发送。请等发送完毕、会话进入等待输入状态后再切换。
accounts-switch-background = 后台任务正在运行。请等任务完成或将其停止后再切换。
accounts-switch-no-target = 没有可切换的账号。请在“账号”页面登录。
