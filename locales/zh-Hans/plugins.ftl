# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = 插件
plugins-search = 按名称或功能搜索
plugins-tab-installed = 已安装
plugins-tab-find = 浏览
plugins-tab-updates = 更新
plugins-none-match = 没有匹配的插件。
plugins-none-to-update = 没有可更新的插件。
plugins-none-installed = 尚未安装插件。
plugins-no-catalog = 没有 GashoPlugins 的插件列表。
plugins-catalog-loading = 正在加载插件列表…
plugins-catalog-empty = GashoPlugins 中没有插件。
plugins-catalog-not-loaded = 尚未加载插件列表。
plugins-on-server = Gasho 服务器上已安装的插件。
plugins-catalog-failed = 无法加载插件列表：{ $why }

## Updating them all

plugins-update-all = 全部更新（{ $count }）
plugins-updating-all = 正在更新（{ $index }/{ $total }）：{ $name }
plugins-update-all-ask = 要更新 { $count } 个插件吗？
plugins-update-all-how = 逐个从 GashoPlugins 下载新版本并替换。替换后，已打开的界面和 gasho-daemon 会立即运行新版本。
plugins-update-all-failed-one = 无法更新的插件保持不变，其余的继续更新。
plugins-update-all-leaving = 如果离开此页面，正在更新的插件会完成更新，但其后的插件不再更新。
plugins-confirm-update = 更新

## A card and its button

plugins-actions = { $count } 种操作
plugins-asks = 它会请求 Gasho 执行的操作
plugins-runs = 它会运行的命令
plugins-install = 安装
plugins-installing = 正在安装…
plugins-installed = 已安装
plugins-is-installed = 已安装
plugins-update = 更新
plugins-updating = 正在更新…
plugins-updated = 已更新

## What a plugin may do, one to a line

plugins-may-input = 向会话发送消息
plugins-may-launch = 启动会话
plugins-may-remove-session = 删除会话
plugins-may-remove-worktree = 删除 worktree
plugins-may-notification = 接收会话通知
plugins-may-terminal = 打开终端
plugins-may-process = 运行命令
plugins-may-github-read = 读取 GitHub
plugins-may-github-write = 写入 GitHub
plugins-may-files-read = 读取仓库中的文件
plugins-may-session-read = 读取会话中的对话
plugins-may-session-ask = 向会话的副本提问
plugins-may-process-only = { $name }（{ $commands }）
plugins-permissions = 权限：{ $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = 未在工作服务器上运行。
plugins-old-daemon = 有工作服务器的 gasho-daemon 版本过旧。
plugins-old-daemons = { $servers } 上的 gasho-daemon 版本过旧，因此无法在那里运行此版本。请先更新 gasho-daemon。
plugins-old-daemons-of-all = { $servers } 上的 gasho-daemon 版本过旧，因此无法在那里运行以下插件的新版本：{ $plugins }。请先更新 gasho-daemon。
plugins-not-in-catalog = 不在 GashoPlugins 的插件列表中。
plugins-absorbed = 此功能已并入 Gasho。请卸载该插件。
plugins-two-themes = 启用了两个或更多主题，当前使用的是 { $theme }。请禁用不使用的主题。
plugins-version-needs-api = { $version } 需要 API { $api }。
plugins-needs-api = 此版本的 Gasho 无法使用该插件（需要插件 API { $api }）。
plugins-disabled = 已禁用。
plugins-in-development = 开发中（从文件夹链接）
plugins-web-part = 它为界面添加的部分无法在 Gasho 桌面应用中运行（请在浏览器中使用 Gasho）。
plugins-component-views = 它为界面添加的部分无法在此 Gasho 中运行（可在 Gasho Canary 中使用）。

## Its detail

plugins-asks-nothing = 不会操作会话或 worktree
plugins-where = 运行位置
plugins-where-everywhere = 应用内和所有工作服务器
plugins-where-app = 仅在应用内
plugins-where-hub = 应用内和 Gasho 服务器
plugins-where-hub-and-everywhere = 应用内、Gasho 服务器和所有工作服务器
plugins-where-unknown = 也可能在应用之外运行
plugins-open-settings = 打开此插件的设置
plugins-enabled-at-once = 安装后立即启用。
plugins-detail-installing = 正在安装…
plugins-detail-updating = 正在更新…
plugins-detail-changing = 正在更改…
plugins-update-to = 更新到 v{ $version }
plugins-enable = 启用
plugins-disable = 禁用
plugins-remove = 卸载
plugins-remove-link = 卸载（删除链接）
plugins-disabled-everywhere = 已禁用，因此未在任何工作服务器上运行。
plugins-no-working-servers = 还没有注册工作服务器。

## How its part on a working server stands

plugins-state-running = 正在运行
plugins-state-stopped = 正在启动
plugins-state-off = 不运行
plugins-state-old = gasho-daemon 版本过旧
plugins-state-failed = 失败

## Before it is installed

plugins-install-ask = 要安装 { $name } 吗？
plugins-version-description = { $version } · { $description }
plugins-install-note = 安装后立即启用。插件以与 Gasho 自身界面相同的权限运行。
plugins-install-servers = 在工作服务器上运行的部分，会在所有工作服务器上运行（包括以后注册的）。

## Removing it, with 元に戻す

plugins-removed = 已卸载 { $name }
plugins-restored = 已恢复 { $name }

## Its settings

plugins-setting-shared = 所有设备共用
plugins-not-a-number = 请输入数字。

## Errors

plugins-not-installed-now = 安装失败。
plugins-not-updated = 更新失败。
plugins-not-updated-to = 无法更新到 { $version }。
plugins-not-removed = 卸载失败。
plugins-failed-why = { $failed }{ $why }
plugins-is-missing = 未安装该插件。
plugins-is-disabled = 该插件已禁用。
plugins-api-unsupported = 不支持此版本的插件 API。

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = 此插件没有在应用中运行的组件（app）。
plugins-part-newer-api = 此版本的 Gasho 只能运行插件 API { $api } 及更早版本的 app 部分（此插件使用 { $wanted }）。
plugins-part-disabled = { $name } 已禁用。
plugins-part-unavailable = 此电脑无法运行 app 部分。
plugins-part-not-here = 无法在此页面运行插件的 app 部分。
plugins-part-no-wasmtime = 无法准备 wasmtime：{ $error }
plugins-part-no-thread = 无法创建插件的线程：{ $error }
plugins-part-no-runtime = 无法创建插件的运行环境：{ $error }
plugins-part-stopped = 插件已停止。
plugins-part-panicked = Gasho 运行该插件时出现问题，因此已将其停止。
plugins-part-failed = 处理失败。详情请查看 Gasho 的日志。
plugins-component-wrong-shape = 组件的格式不正确：{ $error }
plugins-component-too-large = 组件过大（{ $size } 字节）。
plugins-component-unread = 无法读取组件：{ $error }
plugins-call-no-answer = Gasho 服务器没有响应。
plugins-call-not-sent = 无法发送到 Gasho 服务器。
plugins-call-bad-json = 该值不是 JSON。
plugins-log-call = { $name }：{ $method }
plugins-view-missing = 此视图已不存在。请重新打开。
plugins-view-unknown-part = 此版本的 Gasho 无法显示此部件
plugins-view-bad-tree = 视图树的格式不正确。
plugins-view-no-part = 插件中负责显示此视图的部分当前没有运行。
plugins-view-starting = 正在启动…
plugins-view-old-daemon = 此工作服务器上的 gasho-daemon 版本过旧，无法运行此插件。请更新 gasho-daemon。
plugins-view-part-failed = 无法运行插件。
plugins-view-server-missing = 找不到此视图对应的工作服务器。
plugins-view-server-offline = 未连接到 { $server }，因此无法显示此视图。
plugins-view-unusable = 无法在 { $server } 上使用 { $plugin }，因此无法显示此视图（{ $why }）。
plugins-view-why-old = 正在运行的版本无法显示此视图
plugins-view-why-not-there = 未安装
plugins-view-too-many = 打开的插件视图过多。请关闭其他视图。
plugins-view-timed-out = 耗时过长，已停止。
plugins-view-offline = 工作服务器已离线。恢复连接后，你可以接着使用。
plugins-view-still-loading = 正在加载视图。请稍等片刻，然后重试。
plugins-view-not-sent-why = 发送失败。{ $why }
plugins-view-hub-lost-unsent = 与 Gasho 服务器的连接已断开，发送失败。
plugins-view-server-lost = 与工作服务器的连接已断开，结果未知。
plugins-view-server-lost-unsent = 与工作服务器的连接已断开，发送失败。
plugins-view-part-lost = 插件已停止，结果未知。
plugins-view-part-lost-unsent = 插件已停止，发送失败。
plugins-view-no-terminal = 此会话的终端未打开。
plugins-number-between = 请输入 { $min } 到 { $max } 之间的数字。
plugins-number-at-least = 请输入大于或等于 { $min } 的数字。
plugins-number-at-most = 请输入小于或等于 { $max } 的数字。
plugins-view-board-keys = 用方向键移动，按 Enter 放下。按 Esc 放回原处。
plugins-view-menu = 菜单
plugins-view-details = 详情
plugins-view-pick = 选择
plugins-view-choose = 请选择
plugins-view-option = { $option }（{ $hint }）
plugins-view-remove = 移除 { $name }
plugins-view-lines-before = 显示前面的 { $count } 行
plugins-view-lines-after = 显示剩余的 { $count } 行
plugins-view-bad-image = 无法读取此格式
plugins-view-filter = 筛选
plugins-view-create = 创建“{ $name }”
plugins-view-picker-loading = 正在加载…
plugins-view-picker-none = 没有匹配项。
plugins-view-picker-more = 还有更多结果。请继续输入名称。
plugins-view-picker-apply = 应用
plugins-view-unknown-server = 未知的工作服务器：{ $server }。
plugins-view-no-session = 找不到此会话（{ $id }）。会话已结束，或其工作服务器上的 gasho-daemon 未连接。
plugins-view-no-worktree = 找不到此 worktree（{ $path }）。
plugins-view-one-talk = 一个视图中只能显示一个对话。
plugins-view-not-managed = 此会话不是从 Gasho 启动的，因此不显示。
plugins-view-may-not-send = { $plugin } 没有向会话发送消息的权限（gasho-plugin.json 中的 permissions）。
plugins-view-talk-unread = 无法读取对话：{ $why }
plugins-view-talk-waits = 正在等你确认。请在会话页面中答复。
plugins-view-talk-works = 正在工作…
plugins-no-page = 此页面不存在。
plugins-no-panel = 此面板不存在。
plugins-no-settings = 没有设置页面。
plugins-no-tile = 此卡片不存在。
plugins-no-view = 此视图不存在。
plugins-not-on-server = Gasho 服务器上未安装此插件。
plugins-says = { $plugin }：{ $why }
plugins-list-not-moved = 无法移动“{ $session }”（{ $why }）。
