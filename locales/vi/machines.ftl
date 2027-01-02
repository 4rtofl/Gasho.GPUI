# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Có thể cập nhật Gasho App
machines-can-update-both = Có thể cập nhật Gasho App và { $count } máy
machines-can-update = Có thể cập nhật { $count } máy
machines-update-all = Cập nhật tất cả
machines-checking = Đang kiểm tra phiên bản mới nhất
machines-all-latest = Tất cả đều là phiên bản mới nhất
machines-updating = Đang cập nhật
machines-restarting = Đang khởi động lại
machines-coming = Đang cài Daemon

## The page of a machine

machines-not-reached = Nếu nguồn điện và mạng không có vấn đề, hãy khởi động lại Daemon.
machines-restart = Khởi động lại Daemon
machines-software = Phần mềm
machines-screen = Điều khiển màn hình
machines-connection = Kết nối và phiên bản
machines-edit = Sửa
machines-unregister-title = Hủy đăng ký “{ $name }”?

## The devices that are no machine

machines-devices = Thiết bị khác
machines-device-add = Thêm thiết bị
machines-devices-none = Chưa có thiết bị nào được đăng ký.
machines-device-add-title = Thêm thiết bị
machines-device-add-note = Mở Gasho trên thiết bị mới, rồi nhập địa chỉ máy chủ chuyển tiếp và mã này.
machines-device-address = Địa chỉ
machines-device-code = Mã đăng ký

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Cập nhật lên { $version }?
machines-update-one = Cập nhật { $name } lên { $version }?
machines-update-one-close = Cập nhật { $name } lên { $version }?
machines-update-lock = Bạn không thể dùng Gasho cho đến khi xong (1–2 phút).
machines-update-goes-on = Các phiên vẫn tiếp tục chạy.
machines-update-app-last = Cuối cùng, Gasho App sẽ mở lại.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = máy cập nhật Gasho App Daemon Senju tác nhân đăng nhập mã đăng ký
machines-shown-once-connected = Sẽ hiển thị khi đã kết nối với máy chủ chuyển tiếp.
machines-none = Chưa có máy nào
machines-count = { $count } máy
machines-lost-relay = Không thể kết nối với máy chủ chuyển tiếp
machines-offline = Chưa kết nối với máy chủ chuyển tiếp
machines-db-failing = Máy chủ chuyển tiếp không thể ghi vào cơ sở dữ liệu
machines-does-not-check = Máy chủ chuyển tiếp này không kiểm tra phiên bản mới nhất
machines-lost-note = Đã khởi động lại hơn 2 phút trước mà vẫn không kết nối được. Hãy kiểm tra nhật ký của máy.
machines-lost-relay-note = Đã khởi động lại hơn 2 phút trước mà vẫn không kết nối được. Hãy kiểm tra nhật ký trên máy của máy chủ chuyển tiếp.
machines-db-failed = Đã { $elapsed } không thể ghi vào cơ sở dữ liệu (hub.db) (lần lỗi gần nhất: { $ago }). Màn hình vẫn cập nhật và bạn vẫn làm việc được, nhưng sự kiện, thông báo và thao tác trong thời gian này không được ghi lại. Trên máy của máy chủ chuyển tiếp, hãy kiểm tra dung lượng đĩa trống và xem có ghi được vào hub.db không.
machines-agy-needs-relay = Cập nhật máy chủ chuyển tiếp lên { $version } trở lên để dùng
machines-update-relay-title = Cập nhật máy chủ chuyển tiếp lên { $version }?
machines-revert-relay-title = Hoàn nguyên máy chủ chuyển tiếp về { $version }?
machines-restart-note = Các phiên vẫn tiếp tục chạy. Trong khi khởi động lại (khoảng 10 giây), Gasho không nhận được gì từ máy này.

machines-gassho-on = Chế độ Gassho đang bật
machines-gassho-turn-off = Tắt
machines-gassho-switched-on = Đã bật chế độ Gassho. 🙏 là emoji duy nhất trong câu trả lời.
machines-gassho-switched-off = Đã tắt chế độ Gassho.
machines-gassho-not-saved = Không thể lưu cài đặt chế độ Gassho. { $error }
