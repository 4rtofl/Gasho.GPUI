# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Mở IntegratedBrowser
browser-close = Đóng IntegratedBrowser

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

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Xóa cookie và dữ liệu đã lưu?
browser-data-note = Bạn sẽ bị đăng xuất khỏi các trang web đã mở trong trình duyệt của phiên “{ $session }”.
browser-data-clear-now = Xóa
browser-data-clearing = Đang xóa…
browser-data-not-open = Trình duyệt chưa mở.
