# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } lần gọi công cụ
conversation-tool-input = Đầu vào
conversation-tool-result = Kết quả ({ $count } ký tự)
conversation-tool-error = Lỗi ({ $count } ký tự)
conversation-tool-result-label = Kết quả
conversation-tool-no-result = (Chưa có)
conversation-tool-no-output = (Không có đầu ra)
conversation-tool-failed = Lỗi
conversation-tools-failed = { $count } lỗi
conversation-subagent = Subagent
conversation-copy = Sao chép
conversation-copied = Đã sao chép

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Máy chủ làm việc “{ $server }” đang ngoại tuyến. Phần còn lại sẽ được tải khi máy chủ kết nối lại.
conversation-not-loaded = Không thể tải cuộc trò chuyện: { $error }
conversation-empty = Chưa có tin nhắn nào
conversation-loading-older = Đang tải các tin nhắn trước đó…

## Lines of the conversation

conversation-unreadable = Không thể hiển thị dòng này
conversation-interrupted = Đã ngắt
conversation-summarized = Đã tóm tắt cuộc trò chuyện
conversation-link-disabled = Liên kết đã bị tắt để đảm bảo an toàn

## What the person sent

conversation-sent = Tin nhắn bạn đã gửi
conversation-image = Hình ảnh
conversation-pending-command = Đang chờ chạy (khi xong việc)
conversation-pending-running = Đang chạy…
conversation-pending-message = Đang chờ gửi (khi xong việc)
conversation-pending-step = Đang chờ gửi (sau bước hiện tại)

## Files and images

conversation-press-to-show = { $name } (nhấp để xem)
conversation-press-to-save = { $name } (nhấp để lưu)
conversation-press-to-enlarge = { $name } (nhấp để phóng to)
conversation-files-offline = Máy chủ làm việc đang ngoại tuyến nên không thể lưu tệp.
conversation-media-offline = Máy chủ làm việc đang ngoại tuyến nên không thể hiển thị hình ảnh và video.
conversation-media-files-offline = Máy chủ làm việc đang ngoại tuyến nên không thể hiển thị hình ảnh và video hay lưu tệp.
conversation-files-not-sent = Không thể gửi: { $error }
conversation-no-reason = (không có lý do nào được ghi lại)
conversation-image-named = Hình ảnh: { $name }
conversation-image-unsupported = { $name }: Không thể hiển thị định dạng này ({ $type })
conversation-image-missing = { $name }: Không thể hiển thị (tệp có thể đã bị xóa hoặc di chuyển)
conversation-type-unknown = không rõ loại

## An image over the whole window

conversation-viewer-previous = Trước (←)
conversation-viewer-next = Tiếp theo (→)
conversation-viewer-unsupported = Không thể hiển thị định dạng này ({ $type })
conversation-viewer-missing = Không thể hiển thị (tệp có thể đã bị xóa hoặc di chuyển)
conversation-viewer-unreadable = Không thể đọc hình ảnh. Tệp có thể không còn, hoặc máy chủ làm việc có thể chưa kết nối.
conversation-viewer-scale = Thu phóng
conversation-viewer-fit = Vừa khung
conversation-viewer-fit-tip = Thu phóng để thấy toàn bộ hình ảnh
conversation-subtasks = Công việc được giao
conversation-subtask-open = Mở
conversation-subtask-stop = Dừng
conversation-subtask-stopping = Đang dừng…
conversation-subtask-stop-tip = Dừng công việc này giữa chừng. Cuộc trò chuyện vẫn còn và có thể mở lại sau
conversation-subtask-not-stopped = Không thể dừng
conversation-subtask-full = Mở toàn màn hình
conversation-subtasks-given = Việc đã giao: { $count }
conversation-subtask-working = Đang làm việc
conversation-subtask-done = Xong
conversation-subtask-stopped = Đã dừng
conversation-subtask-unfinished = Chưa hoàn thành
conversation-subtask-not-started = Không thể bắt đầu: { $error }
conversation-subtasks-used = Agent được giao việc
conversation-subtasks-more = Thêm { $count } agent
