# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Trang chủ
home-server-count = { $count } máy chủ làm việc
home-session-count = { $count } phiên
home-new-session = Phiên mới
home-reset-order = Đặt lại bố cục
home-reset-order-tip = Đưa các ô về thứ tự ban đầu
home-order-not-saved = Không thể lưu thứ tự các ô. { $error }
home-tile-move = Kéo để di chuyển (cũng có thể dùng phím mũi tên)

## The numbers at the top

home-busy = Đang làm việc
home-waiting = Chờ bạn
home-idle = Đang rảnh
home-sent = Prompt đã gửi
home-tokens = Token
home-names-more = { $names } và { $count } nữa
home-names-none = Không có
home-last-day = 24 giờ qua
home-last-day-both = 24 giờ qua (Claude Code và Codex)
home-last-day-subagents = 24 giờ qua (gồm cả subagent)
home-day-before = So với 24 giờ trước đó
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Phiên
home-sessions-none = Chưa có phiên nào được bắt đầu từ Gasho.
home-sessions-loading = Đang chờ danh sách…
home-start-session = Bắt đầu phiên
home-show-less = Thu gọn
home-show-all = Hiện tất cả ({ $count })
home-queued = { $count } đang chờ gửi
home-session-tokens = { $total } token
home-session-tokens-with = Số token phiên này đã dùng đến nay (gồm cả subagent)
home-session-tokens-without = Số token phiên này đã dùng đến nay (không gồm subagent)
home-cost = ${ $cost }
home-needs-permission = Yêu cầu cấp quyền
home-needs-answer = Chờ câu trả lời
home-waits-for-answer = Đang chờ bạn trả lời câu hỏi
home-waits-for-plan = Đang chờ bạn phê duyệt kế hoạch
home-waits = Đang chờ bạn

## The notifications

home-notifications = Thông báo
home-notifications-count = { " " }({ $count })
home-notifications-spread = Hiện tất cả
home-notifications-stack = Xếp chồng
home-notifications-read = Đã đọc tất cả
home-notifications-none = Không có thông báo mới

## The tokens

home-breakdown = Chi tiết token (24 giờ qua)
home-breakdown-none = Không dùng token nào trong 24 giờ qua.
home-tokens-input = Đầu vào
home-tokens-output = Đầu ra
home-tokens-cache-write = Ghi bộ nhớ đệm
home-tokens-cache-read = Đọc bộ nhớ đệm
home-tokens-cache-read-note = Đọc bộ nhớ đệm là phần cuộc trò chuyện tính đến lúc đó, được đọc lại mỗi lần.
home-heatmap = Bản đồ nhiệt token
home-heatmap-loading = Đang tải…
home-heatmap-none = Chưa dùng token nào. Khi một phiên được bắt đầu từ Gasho dùng token, số lượng mỗi ngày sẽ hiện ở đây.
home-heatmap-outdated = Không có gasho-daemon nào gửi số token theo ngày. Hãy cập nhật gasho-daemon để xem ở đây.
home-heatmap-note = Ngày tính theo giờ Nhật Bản. Gồm cả subagent.
home-heatmap-note-both = Ngày tính theo giờ Nhật Bản. Claude Code gồm cả subagent, còn Codex thì không.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = token
home-heatmap-less = Ít
home-heatmap-more = Nhiều
home-heatmap-best = Cao nhất: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } trong năm qua
home-heatmap-months = { $total } { $unit } trong { $count } tháng qua
home-heatmap-weeks = { $total } { $unit } trong { $count } tuần qua

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = Đã gửi { $count } tệp
home-did-send-prompt = Đã gửi prompt
home-did-what = { $did }: { $what }
home-did-allow = Đã cho phép
home-did-allow-always = Đã cho phép từ nay về sau
home-did-deny = Đã từ chối
home-did-answer = Đã trả lời câu hỏi
home-did-approve = Đã phê duyệt kế hoạch
home-did-revise = Đã yêu cầu sửa kế hoạch
home-did-answer-permission = Đã trả lời yêu cầu cấp quyền
home-did-stop-at-question = Đã dừng mà không trả lời câu hỏi
home-did-stop-at-plan = Đã dừng mà không phê duyệt kế hoạch
home-did-screen = Thao tác màn hình
home-did-screen-times = { $count } thao tác màn hình
home-did-screen-times-on = { $count } thao tác màn hình · { $device }
home-did-screen-times-on-others = { $count } thao tác màn hình · { $device } và thiết bị khác
home-did-enable-plugin = Đã bật plugin
home-did-disable-plugin = Đã tắt plugin
home-did-move-plugin = Đã đổi máy chủ làm việc chạy plugin
home-did-set-plugin = Đã thay đổi cài đặt plugin
home-did-add-plugin = Đã thêm plugin
home-did-update-plugin = Đã cập nhật plugin
home-did-remove-plugin = Đã gỡ plugin
home-did-update-daemon = Đã cập nhật gasho-daemon
home-did-open-terminal = Đã mở terminal
home-did-close-terminal = Đã đóng terminal
home-did-end-terminal = Đã kết thúc terminal
home-did-create-folder = Đã tạo thư mục
home-did-start = Đã bắt đầu
home-did-trust-and-start = Đã tin cậy và bắt đầu
home-did-clone = Đã clone
home-did-add-repo = Đã thêm kho lưu trữ
home-did-remove-repo = Đã gỡ kho lưu trữ
home-did-create-file = Đã tạo tệp
home-did-save-file = Đã lưu tệp
home-did-interrupt = Đã dừng công việc
home-did-stop-task = Đã dừng một tác vụ trong nền
home-did-stop-tasks = Đã dừng tất cả tác vụ trong nền
home-did-rename = Đã đổi tên
home-did-rename-unnamed = Đã đổi tên một phiên
home-did-fork = Đã fork
home-did-fork-unnamed = Đã fork một phiên
home-did-delete = Đã xóa
home-did-delete-unnamed = Đã xóa một phiên
home-did-pin = Đã ghim tab
home-did-unpin = Đã bỏ ghim tab
home-did-end-outside = Đã kết thúc cuộc trò chuyện ngoài Gasho
home-did-delete-worktree = Đã xóa worktree
home-did-delete-worktree-force = Đã xóa worktree (bỏ các thay đổi)
home-operations = Thao tác gần đây
home-operations-none = Chưa có thao tác nào.
home-operation-of-plugin = Plugin
home-operation-of-ended = Phiên đã kết thúc

## The working servers

home-machines = Máy chủ làm việc
home-machines-none = Chưa đăng ký máy chủ làm việc nào.
home-machine-sessions = { $count } phiên
home-machine-can-update = { $facts } (có bản cập nhật)
home-machine-offline = Ngoại tuyến · Kết nối gần nhất: { $when }

## The memory

home-memory = Bộ nhớ
home-memory-caution = Chú ý
home-memory-warning = Cảnh báo
home-memory-unsupported = Không hỗ trợ
