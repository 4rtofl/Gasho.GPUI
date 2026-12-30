# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Mở IntegratedBrowser
browser-close = Đóng IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Mở IntegratedBrowser ({ $agent } đang điều khiển)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Tab mới
browser-close-tab = Đóng tab
browser-widen = Mở rộng lên cuộc trò chuyện
browser-put-beside = Đưa về bên cạnh cuộc trò chuyện
browser-go-forward = Tiến
browser-stop-loading = Dừng
browser-more-actions = Thêm
browser-address-hint = URL hoặc số cổng

## The menu

browser-page-width = Chiều rộng trang
browser-width-of-panel = Chiều rộng bảng
browser-width-of-tablet = Máy tính bảng
browser-width-of-phone = Điện thoại
browser-open-in-default = Mở bằng trình duyệt mặc định
browser-clear-site-data = Xóa cookie và dữ liệu đã lưu

## The pages offered

browser-ports = Cổng đang dùng
browser-ports-of = Cổng đang dùng trên { $server }
browser-recent-pages = Trang gần đây

## Why there is no page

browser-starting = Đang mở trình duyệt…
browser-not-opened = Không thể mở trình duyệt
browser-no-chromium = Chưa cài đặt Chromium
browser-needs-chromium = Để dùng trình duyệt, cần tải Chromium xuống { $server }.
browser-fetch-chromium = Tải xuống Chromium
browser-fetching-chromium = Đang tải xuống Chromium
browser-unreachable = Không thể kết nối với { $place }
browser-port-unused = Không có chương trình nào trên { $server } đang lắng nghe cổng này.
browser-open-place = Mở { $place }
browser-reconnecting = Đang kết nối lại với máy chủ Gasho…
browser-server-unknown = Không có thông tin về máy chủ làm việc này.
browser-old-daemon = gasho-daemon trên máy chủ làm việc này quá cũ nên không thể mở trình duyệt. Hãy cập nhật gasho-daemon.
browser-session-gone = Phiên này không có trên máy chủ làm việc.

## Errors

browser-only-web = Chỉ có thể mở địa chỉ http và https.
browser-address-unreadable = Không thể đọc địa chỉ này.
browser-address-too-long = Địa chỉ này quá dài.
browser-not-copied = Không thể sao chép. { $error }
browser-copied-in-part = Văn bản đã chọn dài nên chỉ 100.000 ký tự đầu tiên được sao chép.
browser-paste-too-long = Văn bản cần dán quá dài (tối đa 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = Chỉ hiển thị { $count } lựa chọn đầu tiên

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Thêm bình luận
browser-comment-end = Kết thúc (Esc)
browser-comment-hint = Viết bình luận
browser-comment-post-now = Đăng ngay
browser-comment-post = Đăng
browser-comment-put = Thêm
browser-comment-delete = Xóa
browser-comment-maybe-sent = Có thể chưa gửi được
browser-comments-show = Hiện danh sách bình luận
browser-comments-hide = Đóng danh sách bình luận
browser-comments-post-all = Đăng tất cả bình luận
browser-comments-post-all-now = Đăng tất cả
browser-comments-count = { $count } bình luận
browser-comments-none = Không có bình luận nào.
browser-comments-not-sent = Không thể gửi bình luận
browser-comments-not-sent-why = Không thể gửi bình luận. { $why }
browser-session-takes-none = Hiện không thể gửi đến phiên này.
browser-comments-answer-first = Hãy trả lời câu hỏi hoặc yêu cầu cấp quyền trước, rồi đăng.
browser-comments-too-long = Mỗi lần gửi được tối đa { $max } ký tự. Hãy bớt bình luận hoặc viết ngắn lại.
browser-comment-post-now-not-kept = Không thể lưu cài đặt “Đăng ngay”. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Đính kèm ảnh chụp màn hình vào cuộc trò chuyện
browser-console-attach = Đính kèm vào cuộc trò chuyện
browser-console-errors = Console ({ $count } lỗi)
browser-console-empty = Chưa có gì.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } đang điều khiển
browser-agent-held = Bạn đang điều khiển. { $agent } đang chờ
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Giành quyền điều khiển
# The button beside browser-agent-held.
browser-agent-give = Trả lại cho { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Trỏ vào “{ $name }”
browser-cursor-click-of = Nhấp vào “{ $name }”
browser-cursor-click = Nhấp
browser-cursor-type-of = Gõ vào “{ $name }”
browser-cursor-type = Gõ
browser-cursor-key-of = Nhấn phím trong “{ $name }”
browser-cursor-key = Nhấn phím
browser-cursor-scroll-of = Cuộn “{ $name }”
browser-cursor-scroll = Cuộn
browser-cursor-navigate-of = Mở “{ $name }”
browser-cursor-navigate = Mở trang
browser-cursor-read-of = Đọc “{ $name }”
browser-cursor-read = Đọc trang
browser-cursor-console-of = Đọc console của “{ $name }”
browser-cursor-console = Đọc console
browser-cursor-screenshot-of = Chụp “{ $name }”
browser-cursor-screenshot = Chụp màn hình

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Quyền dùng trình duyệt
browser-ask = Điều khiển { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Mở và điều khiển { $site } trong trình duyệt cho đến khi phiên này kết thúc

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Xóa cookie và dữ liệu đã lưu?
browser-data-note = Bạn sẽ bị đăng xuất khỏi các trang web đã mở trong trình duyệt của phiên “{ $session }”.
browser-data-clear-now = Xóa
browser-data-clearing = Đang xóa…
browser-data-not-open = Trình duyệt chưa mở.
