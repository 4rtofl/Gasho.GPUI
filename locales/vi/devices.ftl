# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Thiết bị
devices-machines = Máy chủ làm việc
devices-browsers = Trình duyệt
devices-add-machine = Đăng ký máy chủ làm việc
devices-add-browser = Đăng ký trình duyệt
devices-shown-once-connected = Sẽ hiển thị khi đã kết nối với máy chủ Gasho.
devices-no-machines = Chưa có máy chủ làm việc nào
devices-no-senju = Chưa có Senju nào

## The sentence at the top, and what it offers

devices-see-changes = Xem thay đổi
devices-update-all = Cập nhật tất cả ({ $count })
devices-updating-all = Đang cập nhật ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Đang cập nhật lên { $version }
devices-lost-machine = Không thể kết nối với { $name }
devices-lost-machine-latin = Không thể kết nối với { $name }
devices-lost-machine-since = Đã khởi động lại hơn 2 phút trước
devices-lost-hub = Không thể kết nối với máy chủ Gasho
devices-lost-hub-since = Đã khởi động lại hơn 2 phút trước
devices-offline = Chưa kết nối với máy chủ Gasho
devices-offline-note = Trạng thái hiện tại sẽ hiển thị khi kết nối lại
devices-some-not-updated = Có mục không cập nhật được
devices-some-not-updated-to = Có mục không cập nhật được lên { $version }
devices-still-previous = { $count } mục vẫn ở phiên bản trước
devices-not-logged-in = Chưa đăng nhập vào { $agent }
devices-not-logged-in-note = Không thể dùng { $agent } trên { $machine }
devices-db-failing = Máy chủ Gasho không thể ghi vào cơ sở dữ liệu
devices-db-failing-note = Trong thời gian này, sự kiện, thông báo và thao tác không được ghi lại
devices-checking = Đang kiểm tra phiên bản mới nhất
devices-update-out = Đã có { $version }
devices-can-update = Có thể cập nhật: { $names }
devices-update-by-command = Cập nhật bằng lệnh trên chính máy đó: { $names }
devices-machine-count = { $count } máy chủ làm việc
devices-updated-to = Đã cập nhật lên { $version }
devices-does-not-check = Máy chủ Gasho này không kiểm tra phiên bản mới nhất
devices-check-failed = Không thể kiểm tra phiên bản mới nhất
devices-latest-unknown = Chưa biết phiên bản mới nhất
devices-all-latest = Tất cả đều là phiên bản mới nhất
devices-checked = Kiểm tra gần nhất: { $ago }
devices-check-now = Kiểm tra ngay

## The steps of an update

devices-step-install = Đang cài phiên bản mới
devices-step-check = Đang kiểm tra khả năng khởi động
devices-step-wait = Đang chờ gửi hết các prompt trong hàng đợi
devices-step-restart = Đang chuyển phiên bản và khởi động lại
devices-step-trial = Đang chạy thử phiên bản mới
devices-step-unknown = Đang xử lý
devices-hub-step-check = Đang kiểm tra khả năng khởi động và mở cơ sở dữ liệu
devices-hub-step-drain = Đang chờ các lệnh đang xử lý hoàn tất
devices-hub-step-restart = Đang chuyển phiên bản và khởi động lại
devices-hub-step-trial = Đang chạy thử phiên bản mới (khoảng 1 phút; nếu không khởi động được, phiên bản trước sẽ tự động được khôi phục)
devices-trial = Đang chạy thử phiên bản mới (nếu không khởi động được, phiên bản trước sẽ tự động được khôi phục)
devices-trial-for = Đang chạy thử phiên bản mới (khoảng { $length }; nếu không khởi động được, phiên bản trước sẽ tự động được khôi phục)
devices-minutes = { $count } phút
devices-seconds = { $count } giây

## The cards

devices-hub-version-unknown = gasho-hub · không rõ phiên bản
devices-version-unknown = không rõ phiên bản
devices-not-connected-yet = Chưa kết nối
devices-this-device = Thiết bị này
devices-last-seen = Lần kết nối gần nhất
devices-queued = Đang chờ

## What a card says when something is to be done about it

devices-lost-machine-note = Đã khởi động lại hơn 2 phút trước mà vẫn không kết nối được. Hãy kiểm tra nhật ký của máy chủ làm việc.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Đã khởi động lại hơn 2 phút trước mà vẫn không kết nối được. Hãy kiểm tra nhật ký trên máy của máy chủ Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Không thể cập nhật phiên bản này từ Gasho. Hãy cập nhật một lần bằng lệnh này, từ đó về sau có thể cập nhật từ Gasho.
devices-machine-install-to = Không thể cập nhật phiên bản này lên { $version } từ Gasho. Hãy cập nhật một lần bằng lệnh này, từ đó về sau có thể cập nhật từ Gasho.
devices-hub-install = Không thể cập nhật phiên bản này từ Gasho. Hãy chạy lệnh này một lần, từ đó về sau có thể cập nhật từ Gasho.
devices-cannot-update = Không thể cập nhật từ Gasho.
devices-update-failed = Không thể cập nhật lên { $version } ({ $ago }). Không có gì thay đổi.
devices-rolled-back = { $from } không khởi động được nên { $to } đã tự động được khôi phục ({ $ago }).
devices-db-failed = Đã { $elapsed } không thể ghi vào cơ sở dữ liệu (hub.db) (lần lỗi gần nhất: { $ago }). Màn hình vẫn cập nhật và bạn vẫn làm việc được, nhưng sự kiện, thông báo và thao tác trong thời gian này không được ghi lại. Trên máy của máy chủ Gasho, hãy kiểm tra dung lượng đĩa trống và xem có ghi được vào hub.db không.
devices-codex-old = Cũ hơn { $version }, phiên bản đã được thử với Gasho
devices-agy-missing = Không tìm thấy agy (hãy đặt agy vào PATH hoặc trỏ GASHO_AGY_BIN đến đó)
devices-agy-needs-hub = Cập nhật máy chủ Gasho lên { $version } trở lên để dùng

## The menu of a card

devices-menu-update = Cập nhật lên { $version }
devices-menu-revert = Hoàn nguyên về { $version }
devices-unregister = Hủy đăng ký

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Cập nhật gasho-daemon trên “{ $name }” lên { $version }?
devices-revert-machine-title = Hoàn nguyên gasho-daemon trên “{ $name }” về { $version }?
devices-update-hub-title = Cập nhật máy chủ Gasho lên { $version }?
devices-revert-hub-title = Hoàn nguyên máy chủ Gasho về { $version }?
devices-update-all-title = Cập nhật { $count } mục?
devices-update-all-title-to = Cập nhật { $count } mục lên { $version }?
devices-update-run = Cập nhật
devices-revert-run = Hoàn nguyên
devices-update-starting = Đang bắt đầu…
devices-changes-since = Xem những thay đổi kể từ { $version } trên GitHub
devices-changes-tip = Xem các thay đổi trên GitHub
devices-machine-switches = Chuyển sang { $version } đã được cài sẵn và khởi động lại gasho-daemon.
devices-machine-installs = Cài { $version }, kiểm tra khả năng khởi động, rồi chuyển sang phiên bản đó và khởi động lại gasho-daemon. Nếu không thành công, sẽ không có gì thay đổi.
devices-machine-restart = Các phiên vẫn tiếp tục chạy. Trong khi khởi động lại (khoảng 10 giây), Gasho không nhận được gì từ máy chủ làm việc này.
devices-machine-goes-back = Nếu phiên bản mới không khởi động đúng cách (dừng trong vòng { $length }), phiên bản trước sẽ tự động được khôi phục.
devices-inputs-wait = Có { $count } prompt đang chờ gửi. Việc chuyển sẽ diễn ra sau khi gửi hết. Nếu sau 5 phút vẫn còn, việc cập nhật sẽ bị hủy.
devices-inputs-wait-one = Có { $count } prompt đang chờ gửi. Việc chuyển sẽ diễn ra sau khi gửi hết. Nếu sau 5 phút vẫn còn, việc cập nhật máy chủ làm việc này sẽ bị hủy.
devices-requests-wait = Có { $count } yêu cầu cấp quyền đang chờ. Sau khi khởi động lại, bạn không thể trả lời từ Gasho, nên hãy trả lời trong terminal hoặc ứng dụng chính thức.
devices-hub-switches = Chuyển sang { $version } đã được cài sẵn và khởi động lại máy chủ Gasho.
devices-hub-installs = Cài { $version }, kiểm tra khả năng khởi động và mở cơ sở dữ liệu (bằng một bản sao), rồi chuyển sang phiên bản đó và khởi động lại máy chủ Gasho. Nếu không thành công, sẽ không có gì thay đổi.
devices-hub-drains = Trước khi khởi động lại, máy chủ chờ các lệnh đang xử lý hoàn tất (gửi đến phiên, bắt đầu phiên, thêm plugin, v.v.). Trong lúc đó, máy chủ không nhận lệnh mới, và sẽ hủy cập nhật nếu sau 2 phút các lệnh vẫn chưa xong.
devices-hub-restart = Trong khi khởi động lại (vài giây), bạn không thể kết nối với Gasho. Các phiên vẫn tiếp tục chạy trên các máy chủ làm việc.
devices-hub-goes-back = Nếu phiên bản mới không khởi động đúng cách (dừng trong vòng 1 phút), phiên bản trước sẽ tự động được khôi phục.
devices-hub-reloads = Các trang đang mở sẽ tải lại màn hình mới khi kết nối lại. Trang nào có nội dung chưa gửi trong ô nhập sẽ hỏi trước khi tải lại.
devices-update-all-note = Các mục được cập nhật từ trên xuống dưới. Các phiên không bị dừng. Nếu bạn rời màn hình này, các mục còn lại sẽ không được cập nhật.

## Why an update did not go

devices-already-starting = Việc cập nhật đang được bắt đầu
devices-start-unconfirmed = Không thể xác nhận việc cập nhật đã bắt đầu.
devices-start-failed = Không thể bắt đầu cập nhật.
devices-start-failed-why = Không thể bắt đầu cập nhật
devices-not-started = Không thể bắt đầu cập nhật lên { $version }. { $why }
devices-gave-up = Sau 10 phút việc cập nhật lên { $version } vẫn chưa xong, nên các mục còn lại đã tiếp tục mà không chờ.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Đổi tên hiển thị trong danh sách thiết bị và thanh bên. Mọi thiết bị đều hiển thị cùng một tên.
devices-rename-note = Đổi tên hiển thị trong danh sách thiết bị. Mọi thiết bị đều hiển thị cùng một tên.
devices-unregistering = Đang hủy đăng ký…
devices-unregister-this-title = Hủy đăng ký thiết bị này?
devices-unregister-this-note = Đây là thiết bị bạn đang dùng (“{ $name }”). Khi hủy đăng ký, bạn sẽ trở về màn hình đăng ký và không thể dùng Gasho ở đây cho đến khi đăng ký lại.
devices-unregister-title = Hủy đăng ký { $device }?
devices-unregister-note = Sẽ không thể dùng lại cho đến khi đăng ký lại.
devices-named = { $kind } “{ $name }”
devices-kind-machine = máy chủ làm việc
devices-kind-browser = trình duyệt

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Đăng ký thiết bị
devices-tab-browser = Trình duyệt
devices-tab-machine = Máy chủ làm việc
devices-code-new = Lấy mã
devices-code-issuing = Đang lấy mã…
devices-code-failed = Không thể lấy mã.
devices-code-left = Còn { $time }
devices-code-expired = Đã hết hạn
devices-code-again = Lấy mã mới
devices-register-browser = Mở Gasho trên thiết bị mới và nhập mã này.
devices-register-machine = Chạy lệnh này trên máy bạn muốn đăng ký.
devices-register-copy = Sao chép mã đăng ký

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = Đã thoát Claude Code trong { $count } cuộc trò chuyện. Bạn có thể mở lại trong Gasho từ các cuộc trò chuyện trước đây, ở bên trái các tab.
