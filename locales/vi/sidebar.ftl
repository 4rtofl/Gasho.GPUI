# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Trang chủ
sidebar-devices = Thiết bị
sidebar-devices-update = Cập nhật
sidebar-plugins = Plugin
sidebar-automations = Tác vụ tự động
sidebar-more = Công cụ khác
sidebar-more-plugin = Plugin { $name }
sidebar-more-settings = Tùy chỉnh thanh bên
sidebar-settings = Cài đặt
sidebar-accounts = Tài khoản
sidebar-accounts-login = Đăng nhập
sidebar-mark-updates = Có { $count } bản cập nhật
sidebar-mark-notices = Có { $count } thông báo
sidebar-mark-update = Có bản cập nhật
sidebar-reconnecting = Đang kết nối lại…

## The Reactions

sidebar-reactions-none = Chưa có Reaction nào
sidebar-reactions-unfold = Mở rộng
sidebar-reactions-fold = Thu gọn
sidebar-reactions-by-run = Chạy gần đây nhất trước
sidebar-reactions-not-run = Chưa chạy lần nào

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Clone kho lưu trữ
sidebar-order-reset = Khôi phục thứ tự theo lần dùng gần nhất
sidebar-list-not-started = Chưa khởi động
sidebar-list-not-shown = Đang hiển thị các worktree vì không thể hiển thị danh sách của { $plugin } (xem lý do trong màn hình của plugin).
sidebar-list-trouble = Danh sách phiên trong thanh bên: { $why }
sidebar-worktree-deleting = Đang xóa
sidebar-worktree-waiting = Chờ bạn
sidebar-worktree-unfold = Mở rộng
sidebar-worktree-fold = Thu gọn
sidebar-worktree-branch = Nhánh { $branch }
sidebar-worktree-folder = Thư mục { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Lọc theo kho lưu trữ
sidebar-filter-grouping = Nhóm theo
sidebar-filter-flat = Không nhóm
sidebar-filter-by-repo = Kho lưu trữ
sidebar-filter-by-status = Đang làm việc hoặc rảnh
sidebar-filter-by-hand = Trạng thái tự đặt
sidebar-filter-view = Hiển thị
sidebar-filter-nest = Lồng các worktree
sidebar-filter-manage = Thêm hoặc gỡ kho lưu trữ…
sidebar-filter-button = Lọc và nhóm
sidebar-filter-button-on = Lọc và nhóm ({ $states })
sidebar-filter-on-repos = lọc: { $repos }
sidebar-filter-on-grouping = nhóm theo: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Chờ bạn
sidebar-group-waiting-tip = Các worktree có phiên đang chờ bạn trả lời yêu cầu cấp quyền hoặc câu hỏi, hoặc phê duyệt kế hoạch
sidebar-group-busy = Đang làm việc
sidebar-group-busy-tip = Các worktree có phiên mà Claude đang làm việc
sidebar-group-idle = Đang rảnh
sidebar-group-idle-tip = Các worktree mà Claude đã sẵn sàng nhận prompt tiếp theo
sidebar-group-offline-tip = Các worktree có phiên trên máy chủ làm việc chưa kết nối
sidebar-group-none = Không có phiên
sidebar-group-none-tip = Các worktree không có phiên (phiên đã kết thúc, hoặc thuộc kho lưu trữ đã thêm, kể cả trên máy chủ làm việc chưa kết nối)
sidebar-group-other = Khác
sidebar-group-outside = Ngoài kho lưu trữ
sidebar-group-outside-tip = { $machine } · Các thư mục ngoài kho lưu trữ
sidebar-group-folder-unknown = Không rõ thư mục
sidebar-group-waiting-count = { $count } đang chờ

## Starting a session from a heading

sidebar-launch-in = Bắt đầu phiên mới trong { $group }
sidebar-launch-with-agent = Chọn agent để bắt đầu
sidebar-launch-with-account = Chọn agent và tài khoản để bắt đầu
sidebar-launch-failed = Không thể bắt đầu phiên.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Đang tiếp tục
sidebar-state-waiting = Chờ bạn
sidebar-state-failed = Lỗi
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = Thêm { $count } phiên

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Hãy nhập tên.
sidebar-name-too-long = Tên chỉ được dài tối đa { $count } ký tự.
sidebar-name-control = Tên không được chứa ký tự xuống dòng hay ký tự điều khiển.
sidebar-delete-outside = Không thể xóa từ Gasho các thư mục nằm ngoài kho lưu trữ Git.
sidebar-delete-main = Không thể xóa worktree chính của kho lưu trữ (chính là thư mục của kho lưu trữ).
sidebar-delete-outdated = gasho-daemon trên { $machine } quá cũ để xóa worktree. Hãy cập nhật gasho-daemon.
sidebar-remove-outdated = gasho-daemon trên { $machine } quá cũ để gỡ kho lưu trữ. Hãy cập nhật gasho-daemon.
sidebar-remove-not-added = Kho lưu trữ này chưa được thêm trên { $machine }.
