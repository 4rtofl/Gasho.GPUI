# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Cập nhật gasho-daemon trên { $name } lên 0.9.0 trở lên để dùng.
dialogs-working-server = Máy chủ làm việc
dialogs-sessions = { $count } phiên
dialogs-rename-run = Đổi tên
dialogs-renaming = Đang đổi tên…
dialogs-not-renamed = Không thể đổi tên
dialogs-not-deleted = Không thể xóa
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = Không tìm thấy phiên

## Registering repositories

dialogs-repos-title = Thêm hoặc gỡ kho lưu trữ
dialogs-repos-note = Worktree của kho lưu trữ bạn thêm sẽ hiện trong thanh bên ngay cả khi không có cuộc trò chuyện nào trong Gasho. Mỗi máy chủ làm việc có các kho lưu trữ riêng.
dialogs-repos-no-server = Không có máy chủ làm việc nào.
dialogs-repos-old = gasho-daemon trên máy chủ làm việc này quá cũ để thêm kho lưu trữ. Hãy cập nhật gasho-daemon.
dialogs-repos-offline = Các kho lưu trữ bạn đã thêm sẽ hiện ở đây khi máy chủ làm việc kết nối lại.
dialogs-repos-none = Chưa có kho lưu trữ nào được thêm.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Gỡ
dialogs-repos-unregistering = Đang gỡ…
dialogs-repos-not-unregistered = Không thể gỡ.
dialogs-repos-offered = Kho lưu trữ có thể thêm
dialogs-repos-search = Lọc theo tên hoặc đường dẫn kho lưu trữ
dialogs-repos-no-match = Không có kho lưu trữ nào khớp.
dialogs-repos-offers-old = gasho-daemon trên máy chủ làm việc này quá cũ để gợi ý kho lưu trữ. Hãy cập nhật gasho-daemon để xem gợi ý.
dialogs-repos-none-trusted = Không có kho lưu trữ Git nào trong các thư mục Claude Code tin cậy.
dialogs-repos-all-registered = Tất cả kho lưu trữ trong các thư mục Claude Code tin cậy đều đã được thêm.
dialogs-repos-other-folder = Thêm thư mục không có trong danh sách (với worktree hoặc thư mục chứa các worktree, kho lưu trữ của chúng sẽ được thêm)
dialogs-repos-register = Thêm
dialogs-repos-not-absolute = Hãy nhập đường dẫn tuyệt đối của thư mục.
dialogs-repos-registered = Đã thêm { $path }
dialogs-repos-not-registered = Không thể thêm.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Gỡ kho lưu trữ này?
dialogs-repo-unregister-does = Gỡ { $name } khỏi các kho lưu trữ đã thêm trên { $server }. Thư mục và tệp không bị xóa.
dialogs-repo-unregister-staying = { $count } worktree có phiên ({ $sessions }) vẫn ở lại trong danh sách sau khi gỡ.
dialogs-repo-unregister-leaving = { $count } worktree không có phiên sẽ biến mất khỏi danh sách.
dialogs-repo-unregister-run = Gỡ
dialogs-repo-unregister-running = Đang gỡ…
dialogs-repo-unregister-failed = Không thể gỡ kho lưu trữ.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Thanh bên hiển thị tên này thay cho tên nhánh, trên mọi thiết bị. Xóa tên để trở về tên nhánh.
dialogs-worktree-name-clear = Xóa tên
dialogs-worktree-names-title = Đổi tên { $count } worktree
dialogs-worktree-names-note = Thay thế mọi chỗ có văn bản cần tìm trong các tên hiện tại (hoặc tên nhánh nếu chưa đặt tên).
dialogs-worktree-names-search = Tìm
dialogs-worktree-names-replace = Thay bằng
dialogs-worktree-names-cleared = { $branch } (đã xóa tên)
dialogs-worktree-names-unchanged = Không thay đổi
dialogs-worktree-names-run = Đổi tên { $count } mục

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Xóa worktree này?
dialogs-worktree-remove-does = Xóa thư mục của worktree trên ổ đĩa (git worktree remove).
dialogs-worktree-remove-ends = Kết thúc { $count } phiên bên trong và xóa thư mục của worktree trên ổ đĩa (git worktree remove).
dialogs-worktree-remove-ends-claude = Thoát Claude Code trong { $count } phiên bên trong và xóa thư mục của worktree trên ổ đĩa (git worktree remove).
dialogs-worktree-remove-stops = { " " }Các phiên đang làm việc sẽ dừng giữa chừng.
dialogs-worktree-remove-kept = Các cuộc trò chuyện vẫn được giữ trên { $server }.
dialogs-worktree-remove-branch = Xóa cả nhánh cục bộ { $branch }
dialogs-worktree-remove-forced = Bỏ các thay đổi và xóa
dialogs-worktree-no-branch = (không có)
dialogs-changes-uncommitted = { $count } thay đổi chưa commit
dialogs-changes-unpushed = { $count } commit chưa push
dialogs-worktree-kept = Worktree chưa bị xóa vì còn { $changes }. Nếu xóa, những thay đổi này sẽ mất.
dialogs-worktree-removing = Đang được xóa.
dialogs-worktree-server-gone = Máy chủ làm việc của worktree này không còn trong danh sách.
dialogs-bulk-remove-title = Xóa { $count } worktree?
dialogs-bulk-remove-kept = Các cuộc trò chuyện vẫn được giữ trên máy chủ làm việc của chúng.
dialogs-bulk-remove-left-out = Các worktree sẽ không bị xóa
dialogs-bulk-remove-branches = Xóa cả các nhánh cục bộ của chúng
dialogs-bulk-remove-has = Còn { $changes }
dialogs-bulk-remove-with-changes = { $count } worktree chưa bị xóa vì còn thay đổi chưa commit hoặc commit chưa push. Nếu xóa, những thay đổi này sẽ mất.
dialogs-bulk-remove-done = Đã xóa
dialogs-bulk-remove-run = Xóa { $count } worktree
dialogs-bulk-remove-running = Đang xóa… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Chuyển các cuộc trò chuyện của worktree này sang Gasho?
dialogs-end-outside-note = Thoát Claude Code trong các cuộc trò chuyện sau, đang mở bên ngoài Gasho (trong Orca hoặc terminal).
dialogs-end-outside-working = Thoát Claude Code trong các cuộc trò chuyện sau, đang mở bên ngoài Gasho (trong Orca hoặc terminal). Các cuộc trò chuyện đang làm việc sẽ dừng giữa chừng.
dialogs-end-outside-kept = Các cuộc trò chuyện vẫn được giữ trên { $server }. Bạn có thể mở lại những cuộc muốn tiếp tục trong Gasho, từ các cuộc trò chuyện trước đây ở bên trái các tab.
dialogs-end-outside-run = Thoát Claude Code
dialogs-end-outside-running = Đang thoát…
dialogs-end-outside-failed = Không thể thoát Claude Code
dialogs-end-outside-changed = Các cuộc trò chuyện hoặc trạng thái làm việc của chúng đã thay đổi. Hãy kiểm tra danh sách rồi nhấn lại “Thoát Claude Code”.
dialogs-end-outside-none-left = Không còn phiên nào bên ngoài Gasho để kết thúc.
dialogs-end-outside-no-server = Không tìm thấy máy chủ làm việc.
dialogs-end-outside-offline = Máy chủ làm việc đang ngoại tuyến.
dialogs-end-outside-old = Máy chủ làm việc này không thể kết thúc các phiên bên ngoài Gasho.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Bắt đầu một phiên mới trong cùng thư mục với cuộc trò chuyện tính đến hiện tại. Bạn vẫn có thể tiếp tục dùng phiên gốc.
dialogs-fork-name = Tên của phiên mới (cũng hiện trong ứng dụng chính thức)
dialogs-fork-name-codex = Tên của phiên mới (cũng hiện trong Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Hãy nhập tên.
dialogs-fork-name-long = Tên chỉ được dài tối đa 60 ký tự.
dialogs-fork-name-control = Không thể dùng ký tự xuống dòng hay ký tự điều khiển trong tên.
dialogs-fork-account-own = { $name } (giống phiên gốc)
dialogs-fork-run = Fork
dialogs-fork-running = Đang bắt đầu…
dialogs-fork-failed = Không thể fork phiên.
dialogs-fork-opened = Đã mở phiên fork.

## Renaming a session

dialogs-session-rename-claude = Đổi tên trong Gasho và ứng dụng chính thức. Claude Code được báo bằng /rename (nếu đang làm việc thì sau khi xong việc).
dialogs-session-rename-codex = Đổi tên trong Gasho và Codex.
dialogs-session-rename-antigravity = Đổi tên trong Gasho. Tiêu đề cuộc trò chuyện trong Antigravity vẫn giữ nguyên.
dialogs-session-rename-qwen = Đổi tên trong Gasho. Tiêu đề cuộc trò chuyện trong Qwen Code vẫn giữ nguyên.
dialogs-session-renamed = Đã đổi tên.
dialogs-session-not-renamed = Không thể đổi tên.

## Deleting a session

dialogs-session-remove-title = Xóa phiên này?
dialogs-session-remove-does = Gỡ “{ $name }” khỏi danh sách của Gasho.
dialogs-session-remove-does-claude = Thoát Claude Code trong “{ $name }” và gỡ phiên khỏi danh sách của Gasho.
dialogs-session-remove-stops = { " " }Công việc sẽ dừng giữa chừng.
dialogs-session-remove-unsent = { " " }{ $count } tin nhắn đang chờ sẽ không được gửi.
dialogs-session-remove-kept = Cuộc trò chuyện vẫn được giữ trên { $server }. Bạn có thể mở lại từ các cuộc trò chuyện trước đây ở bên trái các tab.
dialogs-session-remove-kept-terminal = Cuộc trò chuyện vẫn được giữ trên { $server }. Bạn có thể mở lại bằng { $command } trong terminal.
dialogs-session-remove-kept-codex = Cuộc trò chuyện vẫn được giữ trong Codex. Bạn có thể mở bằng codex resume trên { $server }.
dialogs-session-remove-kept-agent = Cuộc trò chuyện vẫn được giữ trong { $agent } trên { $server }. Bạn có thể mở lại từ các cuộc trò chuyện trước đây ở bên trái các tab (không gồm hình ảnh bạn đã gửi).

## The menus a right click opens

dialogs-menu-rename = Đổi tên…
dialogs-menu-delete = Xóa…
dialogs-menu-unregister = Gỡ…
dialogs-menu-unregister-named = Gỡ { $name }…
dialogs-menu-worktrees = Đã chọn { $count } worktree
dialogs-menu-worktrees-kept = Không thể xóa worktree nào trong số đã chọn.
dialogs-menu-fork = Fork…
dialogs-menu-pin = Ghim tab
dialogs-menu-unpin = Bỏ ghim tab
dialogs-menu-account-add = Thêm vào { $server }
dialogs-menu-account-add-old = Cập nhật gasho-daemon để dùng
dialogs-menu-account-default = Đặt mặc định cho { $provider }
dialogs-menu-account-cvp = Đã bật CVP
dialogs-menu-account-cvp-note = Hiện “CVP” bên cạnh tên mô hình trong các phiên Opus, Sonnet và Mythos
dialogs-menu-account-remove = Gỡ…
dialogs-menu-account-logout = Đăng xuất…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Xác nhận
dialogs-plugin-button-yes = Tiếp tục
