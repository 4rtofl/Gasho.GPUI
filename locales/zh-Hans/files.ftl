# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = 文件
files-new = 新建文件
files-new-tip = 在此文件夹中新建文件
files-edit = 编辑
files-edit-tip = 编辑此文件
files-edit-read-only = 无法写入此文件（只读）
files-stop-editing = 取消
files-save-tip = 保存（Ctrl+S、⌘S）

## A new file

files-new-name = 新文件的名称（将创建在此文件夹中）
files-create = 创建
files-creating = 正在创建…
files-not-created = 无法创建文件。
files-name-missing = 请输入文件名。
files-name-spaces = 文件名的开头和结尾不能有空格。
files-name-not-allowed = 不能使用此名称。
files-name-slash = 名称不能包含 /。要在其他文件夹中创建文件，请先打开该文件夹。
files-name-control = 文件名不能包含换行符或控制字符。
files-name-long = 文件名过长。

## The files of a folder

files-empty-folder = 此文件夹为空。
files-truncated = 仅按名称顺序显示前 { $count } 项。
files-read-at = 加载于 { $time }
files-outside = 文件夹之外
files-outside-tip = 无法打开指向会话文件夹之外的链接。
files-broken-link = 链接失效
files-cannot-open = 无法打开
files-unsaved = 未保存

## A file

files-changed = 更新：{ $time }
files-lines = { $count } 行
files-crlf = 此文件的换行符为 CRLF。保存时也会保持 CRLF。
files-read-only = 只读
files-unsaved-changes = 有未保存的更改
files-saved = 已保存（{ $time }）
files-view = 预览
files-source = 文本
files-wrap = 自动换行
files-wrap-tip = 长行自动换行
files-too-large = 此文件过大，无法显示（{ $size }）。文本最大 1 MB，图片最大 5 MB。
files-not-text = 这不是文本文件（可能是二进制文件，或编码不是 UTF-8），因此不显示。
files-empty-file = 此文件为空。
files-encoding-auto = 自动
files-view-only = 仅查看
files-view-only-tip = 只有能以 UTF-8 正确读取的文件才能编辑和保存
files-crlf-view-only = 此文件的换行符为 CRLF。
files-loading = 正在加载…
files-line-too-long = 有一行太长，因此不显示。如果编码不正确，可在上方的栏中重新选择。
files-not-text-in-encoding = 无法作为文本读取，因此不显示。在上方的栏中选择其他编码，也许就能读取。

## Saving a file

files-not-saved = 无法保存文件。
files-conflict = 开始编辑后，此文件已被更改（可能是 Claude 更改的）。如果覆盖保存，这些更改将会丢失。
files-conflict-refused = 文件未保存。开始编辑后，此文件已被更改（可能是 Claude 更改的）。如果覆盖保存，这些更改将会丢失。
files-overwrite = 覆盖保存
files-discard-and-reload = 放弃编辑并重新加载
files-discard-and-reload-question = 要放弃你的编辑，并重新加载当前文件吗？
files-discard-question = 要放弃未保存的更改，并停止编辑吗？
files-leave-title = 要离开此网站吗？
files-leave-detail = 你所做的更改可能不会保存。
files-leave = 离开
files-view-not-kept = 无法保存文件的显示方式。{ $error }

## A picture

files-image-loading = 正在加载图片…
files-image-format = 无法显示此格式的图片（{ $type }）。
files-image-unreadable = 无法读取图片数据。
files-image-not-decoded = 无法解码图片。{ $error }
files-image-not-read = 无法将其作为图片读取，因此不显示。
files-image-too-large = 此图片过大，无法显示（{ $size }）。图片最大 5 MB。
files-image-previous = 上一张图片（←）
files-image-next = 下一张图片（→）
files-image-scale = 缩放比例
files-image-fit = 适合窗口
files-image-fit-tip = 恢复到可显示整张图片的大小

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = 返回会话
files-panel-width-not-kept = 无法保存面板的宽度。{ $error }
files-session-not-found = 找不到此会话。会话已结束，或 { $name } 上的 gasho-daemon 未连接。
files-session-not-found-unnamed = 找不到此会话。会话已结束，或此工作服务器上的 gasho-daemon 未连接。

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = 终端
files-terminal-end = 结束 Shell
files-terminal-opening = 正在打开…
files-terminal-reopen = 重新打开
files-terminal-reconnecting = 正在重新连接到 Gasho 服务器…
files-terminal-exited = Shell 已结束。
files-terminal-exited-code = Shell 已结束（退出代码 { $code }）。
files-terminal-exited-error = 终端已结束：{ $error }
files-terminal-not-opened = 无法打开终端。
files-terminal-hub-old = 此 gasho-hub 不支持终端。请更新 gasho-hub。
files-terminal-not-permitted = { $plugin } 没有打开终端的权限（gasho-plugin.json 中的 permissions）。
files-terminal-server-unknown = 未知的工作服务器。
files-terminal-daemon-old = 此工作服务器上的 gasho-daemon 版本过旧，无法打开终端。请更新 gasho-daemon。
files-terminal-no-session = 此会话不在该工作服务器上。
