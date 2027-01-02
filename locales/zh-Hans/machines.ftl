# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = 可以更新 Gasho App
machines-can-update-both = 可以更新 Gasho App 和 { $count } 台机器
machines-can-update = 可以更新 { $count } 台机器
machines-update-all = 全部更新
machines-checking = 正在检查最新版本
machines-all-latest = 全部均为最新版本
machines-updating = 正在更新
machines-restarting = 正在重新启动
machines-coming = 正在安装 Daemon

## The page of a machine

machines-not-reached = 如果电源和网络没有问题，请重新启动 Daemon。
machines-restart = 重新启动 Daemon
machines-software = 软件
machines-screen = 屏幕操作
machines-connection = 连接和版本
machines-edit = 编辑
machines-unregister-title = 要取消注册“{ $name }”吗？

## The devices that are no machine

machines-devices = 其他设备
machines-device-add = 添加设备
machines-devices-none = 没有已注册的设备。
machines-device-add-title = 添加设备
machines-device-add-note = 在新设备上打开 Gasho，然后输入中继服务器地址和此注册码。
machines-device-address = 地址
machines-device-code = 注册码

## Updating (src/ui/trial/update_together.rs)

machines-update-to = 要更新到 { $version } 吗？
machines-update-one = 要将 { $name } 更新到 { $version } 吗？
machines-update-one-close = 要将 { $name } 更新到 { $version } 吗？
machines-update-lock = 更新完成前（1–2 分钟）无法操作 Gasho。
machines-update-goes-on = 会话会继续运行。
machines-update-app-last = 最后会重新打开 Gasho App。

## The category of the settings (src/ui/settings/nav.rs)

machines-words = 机器 更新 Gasho App Daemon Senju 智能体 登录 注册码
machines-shown-once-connected = 连接到中继服务器后显示。
machines-none = 还没有机器
machines-count = { $count } 台机器
machines-lost-relay = 无法连接到中继服务器
machines-offline = 未连接到中继服务器
machines-db-failing = 中继服务器无法写入数据库
machines-does-not-check = 此中继服务器不检查最新版本
machines-lost-note = 重启后已超过 2 分钟，仍无法连接。请查看该机器的日志。
machines-lost-relay-note = 重启后已超过 2 分钟，仍无法连接。请在中继服务器所在的机器上查看日志。
machines-db-failed = 数据库（hub.db）已有 { $elapsed }无法写入（最近一次失败：{ $ago }）。界面会继续更新，操作也照常可用，但在此期间，事件、通知和操作不会被记录。请在中继服务器所在的机器上检查可用磁盘空间，以及 hub.db 是否可写入。
machines-agy-needs-relay = 将中继服务器更新到 { $version } 或更高版本后即可使用
machines-update-relay-title = 要将中继服务器更新到 { $version } 吗？
machines-revert-relay-title = 要将中继服务器回退到 { $version } 吗？
machines-restart-note = 会话会继续运行。重启期间（约 10 秒），Gasho 收不到此机器的状态。

machines-gassho-on = 合掌模式已开启
machines-gassho-turn-off = 关闭
machines-gassho-switched-on = 已开启合掌模式。回复中的表情符号只会有 🙏。
machines-gassho-switched-off = 已关闭合掌模式。
machines-gassho-not-saved = 无法保存合掌模式的设置。{ $error }
