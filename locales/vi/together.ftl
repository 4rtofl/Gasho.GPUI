# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Máy chủ Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count } máy chủ làm việc
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = Đã có { $version }
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Có thể cập nhật: { $names }
# …or does not.
together-summary-can-close = Có thể cập nhật: { $names }

## The dialog that asks before the updates start

together-ask-all-to = Cập nhật { $count } mục lên { $version }?
# Where they do not all go to one version.
together-ask-all = Cập nhật { $count } mục?
together-ask-together = Các mục được cập nhật cùng lúc. Bạn không thể dùng Gasho cho đến khi xong (1–2 phút). Các phiên vẫn tiếp tục chạy.
together-ask-back = Mục nào không khởi động được sẽ tự động được khôi phục về phiên bản trước.
# Only when this app is one of them.
together-ask-app-last = Cuối cùng, ứng dụng này sẽ mở lại. Nếu có nội dung chưa gửi, bạn sẽ được hỏi trước.
# The last line of the dialog of one card's update.
together-ask-lock = Bạn không thể dùng Gasho cho đến khi xong.
together-ask-senju = Cập nhật gasho-senju trên “{ $name }” lên { $version }?
together-ask-senju-does = Cài { $version }, chuyển sang phiên bản đó và khởi động lại gasho-senju. Nếu không thành công, sẽ không có gì thay đổi.
together-ask-senju-meanwhile = Trong khi khởi động lại (vài giây), các phiên không thể điều khiển Senju này.
# Under a working server in the list, where something waits on it.
together-ask-inputs = Có { $count } prompt đang chờ gửi. Việc chuyển sẽ diễn ra sau khi gửi hết. Nếu sau 5 phút vẫn còn, việc cập nhật máy chủ làm việc này sẽ bị hủy.
together-ask-requests = Có { $count } yêu cầu cấp quyền đang chờ. Sau khi khởi động lại, bạn không thể trả lời từ Gasho, nên hãy trả lời trong terminal hoặc ứng dụng chính thức.
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Xem các thay đổi trên GitHub
together-ask-run = Cập nhật

## The panel over the whole window while the updates run

together-lock-title = Đang cập nhật { $count } mục
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Đang cập nhật { $name }
# …or does not.
together-lock-title-one-close = Đang cập nhật { $name }
together-lock-sub = Bạn không thể dùng Gasho cho đến khi xong. Các phiên vẫn tiếp tục chạy.
together-lock-leaving = Đang mở lại với { $version }…
together-lock-failed = Có mục không cập nhật được lên { $version }
together-lock-failed-sub = { $count } mục vẫn ở phiên bản trước
together-lock-ready = { $version } đã sẵn sàng
together-lock-ready-sub = Nếu bạn mở lại ứng dụng, nội dung chưa gửi sẽ bị mất.
together-lock-ready-sub-files = Nếu bạn mở lại ứng dụng, nội dung chưa gửi và các thay đổi chưa lưu trong tệp sẽ bị mất.
together-lock-done = Đã cập nhật lên { $version }
together-lock-later = Để sau
together-lock-reopen = Mở lại
together-lock-close = Đóng

## A line of the panel: the step one update is at

together-step-starting = Đang bắt đầu cập nhật
together-step-install = Đang cài phiên bản mới
together-step-check = Đang kiểm tra khả năng khởi động
together-step-check-hub = Đang kiểm tra khả năng khởi động và mở cơ sở dữ liệu
together-step-wait = Đang chờ gửi hết các prompt trong hàng đợi
together-step-drain = Đang chờ các lệnh đang xử lý hoàn tất
together-step-restart = Đang chuyển phiên bản và khởi động lại
together-step-restart-hub = Đang chuyển phiên bản và khởi động lại
together-step-trial = Đang chạy thử phiên bản mới
# A step this version of the app does not know.
together-step-other = Đang xử lý
together-step-download = Đang tải xuống { $version } ({ $percent }%)
together-step-checking = Đang kiểm tra { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Đang chờ các bản cập nhật khác hoàn tất
together-step-ready = { $version } đã sẵn sàng
together-step-leaving = Đang mở lại với { $version }…
together-step-done = Đã cập nhật

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Không thể cập nhật lên { $version } ({ $error }). Không có gì thay đổi.
together-failed-plain = Không thể cập nhật lên { $version }. Không có gì thay đổi.
together-rolled-back = { $from } không khởi động được nên { $to } đã tự động được khôi phục.
together-timed-out = Sau 10 phút việc cập nhật lên { $version } vẫn chưa xong, nên đã ngừng chờ.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Không thể bắt đầu cập nhật lên { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Đã có { $version }. Hãy cập nhật lại.
together-not-answered = Không có phản hồi.
together-gone = Không thể cập nhật vì đăng ký đã bị hủy.

## A Senju's card

# In its 「…」.
together-senju-update = Cập nhật lên { $version }
together-senju-cannot = Không thể cập nhật từ Gasho.
