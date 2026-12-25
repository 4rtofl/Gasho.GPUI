# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Đoạn chat mới
chat-today = Hôm nay
chat-yesterday = Hôm qua
chat-earlier = Trước đó
chat-none = Chưa có đoạn chat nào.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Màn hình tích hợp của Just Chat không khả dụng.
chat-connecting = Đang chờ kết nối với máy chủ Gasho…
chat-missing = Không tìm thấy đoạn chat này. Đoạn chat đã bị xóa, hoặc máy chủ làm việc của nó đang ngoại tuyến.

## The first screen of a new chat

chat-start-with = Chat với { $agent }
chat-starting = Đang bắt đầu…
chat-runs-on = Chạy trên { $server } ·{ " " }
chat-change-server = Đổi trong “Cài đặt”

## The chat open

chat-saving-name = Đang lưu…
chat-rename-tip = Đổi tên
chat-delete-ends = Phiên cũng sẽ kết thúc.
chat-offline = { $server } đang ngoại tuyến. Bạn có thể trò chuyện tiếp khi máy chủ kết nối lại.
chat-not-started = Phiên của đoạn chat này chưa bắt đầu.
chat-start = Bắt đầu
chat-not-reopened = Không thể mở lại cuộc trò chuyện của đoạn chat này.
chat-open-again = Thử lại
chat-start-another = Bắt đầu đoạn chat mới
chat-waiting-session = Đang chờ phiên…
chat-reopening = Đang mở lại cuộc trò chuyện…
chat-keep-session = Lưu phiên vào danh sách

## Why no chat can be started

chat-server-outdated = gasho-daemon trên { $server } không thể bắt đầu đoạn chat. Hãy cập nhật gasho-daemon.
chat-server-part-stopped = Just Chat không chạy trên { $server }.
chat-open-plugins = Mở “Plugin”
chat-server-cannot = Không thể bắt đầu đoạn chat trên máy chủ làm việc này.
chat-no-server = Không có máy chủ làm việc nào có thể bắt đầu đoạn chat. Hãy cập nhật lên gasho-daemon có hỗ trợ đoạn chat.
chat-daemon-cannot = gasho-daemon này không thể bắt đầu đoạn chat.
chat-part-stopped = Phần daemon của Just Chat không chạy.
chat-agent-outdated = gasho-daemon trên máy chủ làm việc này không thể khởi chạy agent này.
chat-agent-not-installed = Chưa được cài trên máy chủ làm việc này.
chat-agent-logged-out = Bạn cần đăng nhập.
chat-agent-cannot = Không thể khởi chạy trên máy chủ làm việc này.
chat-agent-no-chats = gasho-daemon trên máy chủ làm việc này không hỗ trợ đoạn chat với agent này.

## What went wrong

chat-unknown-reason = Không rõ lý do.
chat-no-session-id = Không nhận được ID phiên.
chat-session-missing = Không tìm thấy phiên đã tiếp tục.
chat-session-ended = Phiên của đoạn chat đã kết thúc.
chat-session-not-ended = Không thể kết thúc phiên: { $error }
chat-session-not-kept = Không thể lưu phiên vào danh sách đoạn chat: { $error }
chat-launched-not-kept = Phiên đã bắt đầu nhưng không thể lưu vào danh sách đoạn chat: { $error }
chat-resumed-not-kept = Cuộc trò chuyện đã được tiếp tục nhưng không thể lưu vào danh sách đoạn chat: { $error }
chat-setting-not-kept = Không thể lưu: { $why }
chat-value-not-saved = Không thể lưu giá trị.
chat-answer-unread = Không thể đọc phản hồi của Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Tạo đoạn chat
chat-log-attach = Lưu phiên của đoạn chat
chat-log-rename = Đổi tên đoạn chat
chat-log-delete = Xóa đoạn chat

## Just Chat's settings

chat-settings-server = Máy chủ làm việc
chat-settings-server-note = Đoạn chat mới sẽ bắt đầu trên máy chủ làm việc này. Các đoạn chat hiện có tiếp tục chạy trên máy chủ làm việc nơi chúng được tạo.
chat-settings-offline = { $server } (ngoại tuyến)
