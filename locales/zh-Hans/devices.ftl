# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = 设备
devices-machines = 工作服务器
devices-browsers = 浏览器
devices-add-machine = 注册工作服务器
devices-add-browser = 注册浏览器
devices-shown-once-connected = 连接到 Gasho 服务器后显示。
devices-no-machines = 还没有工作服务器
devices-no-senju = 还没有 Senju

## The sentence at the top, and what it offers

devices-see-changes = 查看更改
devices-update-all = 全部更新（{ $count }）
devices-updating-all = 正在更新（{ $index }/{ $total }）
devices-updating-step = { $name }：{ $step }
devices-updating-to = 正在更新到 { $version }
devices-lost-machine = 无法连接到 { $name }
devices-lost-machine-latin = 无法连接到 { $name }
devices-lost-machine-since = 重启后已超过 2 分钟
devices-lost-hub = 无法连接到 Gasho 服务器
devices-lost-hub-since = 重启后已超过 2 分钟
devices-offline = 未连接到 Gasho 服务器
devices-offline-note = 重新连接后将显示当前状态
devices-some-not-updated = 有一部分未能更新
devices-some-not-updated-to = 有一部分未能更新到 { $version }
devices-still-previous = { $count } 个仍为旧版本
devices-not-logged-in = 未登录 { $agent }
devices-not-logged-in-note = 无法在 { $machine } 上使用 { $agent }
devices-db-failing = Gasho 服务器无法写入数据库
devices-db-failing-note = 在此期间，事件、通知和操作不会被记录
devices-checking = 正在检查最新版本
devices-update-out = { $version } 已发布
devices-can-update = 可更新：{ $names }
devices-update-by-command = 需在对应机器上用命令更新：{ $names }
devices-machine-count = { $count } 台工作服务器
devices-updated-to = 已更新到 { $version }
devices-does-not-check = 此 Gasho 服务器不检查最新版本
devices-check-failed = 无法检查最新版本
devices-latest-unknown = 尚不清楚最新版本
devices-all-latest = 全部均为最新版本
devices-checked = 上次检查：{ $ago }
devices-check-now = 立即检查

## The steps of an update

devices-step-install = 正在安装新版本
devices-step-check = 正在检查能否启动
devices-step-wait = 正在等待排队的提示词发送完毕
devices-step-restart = 正在切换并重启
devices-step-trial = 正在试运行新版本
devices-step-unknown = 正在处理
devices-hub-step-check = 正在检查能否启动并打开数据库
devices-hub-step-drain = 正在等待处理中的命令完成
devices-hub-step-restart = 正在切换并重启
devices-hub-step-trial = 正在试运行新版本（约 1 分钟；如果无法启动，会自动恢复到之前的版本）
devices-trial = 正在试运行新版本（如果无法启动，会自动恢复到之前的版本）
devices-trial-for = 正在试运行新版本（约 { $length }；如果无法启动，会自动恢复到之前的版本）
devices-minutes = { $count } 分钟
devices-seconds = { $count } 秒

## The cards

devices-hub-version-unknown = gasho-hub · 版本未知
devices-version-unknown = 版本未知
devices-not-connected-yet = 尚未连接
devices-this-device = 此设备
devices-last-seen = 上次连接
devices-queued = 等待更新

## What a card says when something is to be done about it

devices-lost-machine-note = 重启后已超过 2 分钟，仍无法连接。请查看该工作服务器的日志。
devices-lost-machine-log = Ubuntu：journalctl --user -u gasho-daemon · Mac：~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = 重启后已超过 2 分钟，仍无法连接。请在 Gasho 服务器所在的机器上查看日志。
devices-lost-hub-log = Ubuntu：journalctl --user -u gasho-hub · Mac：~/Library/Logs/gasho-hub.log
devices-machine-install = 此版本无法从 Gasho 更新。用此命令更新一次后，以后就可以从 Gasho 更新。
devices-machine-install-to = 此版本无法从 Gasho 更新到 { $version }。用此命令更新一次后，以后就可以从 Gasho 更新。
devices-hub-install = 此版本无法从 Gasho 更新。运行一次此命令后，以后就可以从 Gasho 更新。
devices-cannot-update = 无法从 Gasho 更新。
devices-update-failed = 更新到 { $version } 失败（{ $ago }）。未作任何更改。
devices-rolled-back = { $from } 未能启动，已自动恢复到 { $to }（{ $ago }）。
devices-db-failed = 数据库（hub.db）已有 { $elapsed }无法写入（最近一次失败：{ $ago }）。界面会继续更新，操作也照常可用，但在此期间，事件、通知和操作不会被记录。请在 Gasho 服务器所在的机器上检查可用磁盘空间，以及 hub.db 是否可写入。
devices-codex-old = 低于 Gasho 已测试的版本 { $version }
devices-agy-missing = 找不到 agy（请将其加入 PATH，或用 GASHO_AGY_BIN 指定位置）
devices-agy-needs-hub = 将 Gasho 服务器更新到 { $version } 或更高版本后即可使用

## The menu of a card

devices-menu-update = 更新到 { $version }
devices-menu-revert = 回退到 { $version }
devices-unregister = 取消注册

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = 要将“{ $name }”上的 gasho-daemon 更新到 { $version } 吗？
devices-revert-machine-title = 要将“{ $name }”上的 gasho-daemon 回退到 { $version } 吗？
devices-update-hub-title = 要将 Gasho 服务器更新到 { $version } 吗？
devices-revert-hub-title = 要将 Gasho 服务器回退到 { $version } 吗？
devices-update-all-title = 要更新 { $count } 项吗？
devices-update-all-title-to = 要将 { $count } 项更新到 { $version } 吗？
devices-update-run = 更新
devices-revert-run = 回退
devices-update-starting = 正在开始…
devices-changes-since = 在 GitHub 上查看自 { $version } 以来的更改
devices-changes-tip = 在 GitHub 上查看更改
devices-machine-switches = 切换到已安装的 { $version }，并重启 gasho-daemon。
devices-machine-installs = 安装 { $version }，确认可以启动后切换到该版本，并重启 gasho-daemon。如果不成功，不会作任何更改。
devices-machine-restart = 会话会继续运行。重启期间（约 10 秒），Gasho 收不到此工作服务器的状态。
devices-machine-goes-back = 如果新版本未能正常启动（在 { $length }内停止），会自动恢复到之前的版本。
devices-inputs-wait = 有 { $count } 条提示词等待发送。发送完毕后再切换。如果 5 分钟后仍未发送完，将取消更新。
devices-inputs-wait-one = 有 { $count } 条提示词等待发送。发送完毕后再切换。如果 5 分钟后仍未发送完，将取消此工作服务器的更新。
devices-requests-wait = 有 { $count } 个权限请求等待答复。重启后无法再从 Gasho 答复，请在终端或官方应用中答复。
devices-hub-switches = 切换到已安装的 { $version }，并重启 Gasho 服务器。
devices-hub-installs = 安装 { $version }，确认可以启动并打开数据库（使用副本）后切换到该版本，并重启 Gasho 服务器。如果不成功，不会作任何更改。
devices-hub-drains = 重启前，会等待处理中的命令完成（向会话发送、启动会话、添加插件等）。在此期间不接受新命令；如果 2 分钟后仍未完成，将取消更新。
devices-hub-restart = 重启期间（几秒钟）无法连接到 Gasho。会话会在工作服务器上继续运行。
devices-hub-goes-back = 如果新版本未能正常启动（在 1 分钟内停止），会自动恢复到之前的版本。
devices-hub-reloads = 已打开的页面重新连接后，会重新加载为新界面。如果输入框中有未发送的草稿，会先询问是否重新加载。
devices-update-all-note = 从上到下依次更新。会话会继续运行。离开此页面后，剩余的不再更新。

## Why an update did not go

devices-already-starting = 已在开始更新
devices-start-unconfirmed = 无法确认更新是否已开始。
devices-start-failed = 无法开始更新。
devices-start-failed-why = 无法开始更新
devices-not-started = 无法开始更新到 { $version }。{ $why }
devices-gave-up = 更新到 { $version } 超过 10 分钟仍未完成，因此不再等待，继续更新了其余项目。

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = 更改设备列表和侧边栏中显示的名称。所有设备上都显示相同的名称。
devices-rename-note = 更改设备列表中显示的名称。所有设备上都显示相同的名称。
devices-unregistering = 正在取消注册…
devices-unregister-this-title = 要取消注册此设备吗？
devices-unregister-this-note = 这是你正在使用的设备（“{ $name }”）。取消注册后会返回注册页面，重新注册之前无法在此使用 Gasho。
devices-unregister-title = 要取消注册{ $device }吗？
devices-unregister-note = 取消注册后，重新注册之前无法使用。
devices-named = { $kind }“{ $name }”
devices-kind-machine = 工作服务器
devices-kind-browser = 浏览器

## Registering a device (src/ui/devices/register.rs)

devices-register-title = 注册设备
devices-tab-browser = 浏览器
devices-tab-machine = 工作服务器
devices-code-new = 获取注册码
devices-code-issuing = 正在获取注册码…
devices-code-failed = 无法获取注册码。
devices-code-left = 剩余 { $time }
devices-code-expired = 已过期
devices-code-again = 获取新的注册码
devices-register-browser = 在新设备上打开 Gasho，然后输入此注册码。
devices-register-machine = 在要注册的机器上运行此命令。
devices-register-copy = 复制注册码

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = 已结束 { $count } 个对话中的 Claude Code。你可以通过标签页左侧的历史对话，在 Gasho 中重新打开。
