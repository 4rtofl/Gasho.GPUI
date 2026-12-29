# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Tệp
files-new = Tệp mới
files-new-tip = Tạo tệp mới trong thư mục này
files-edit = Chỉnh sửa
files-edit-tip = Chỉnh sửa tệp này
files-edit-read-only = Không thể ghi vào tệp này (chỉ đọc)
files-stop-editing = Hủy
files-save-tip = Lưu (Ctrl+S, ⌘S)

## A new file

files-new-name = Tên của tệp mới (được tạo trong thư mục này)
files-create = Tạo
files-creating = Đang tạo…
files-not-created = Không thể tạo tệp.
files-name-missing = Hãy nhập tên cho tệp.
files-name-spaces = Tên tệp không được bắt đầu hay kết thúc bằng dấu cách.
files-name-not-allowed = Không thể dùng tên này.
files-name-slash = Tên không được chứa /. Để tạo tệp trong thư mục khác, hãy mở thư mục đó trước.
files-name-control = Tên tệp không được chứa ký tự xuống dòng hay ký tự điều khiển.
files-name-long = Tên tệp quá dài.

## The files of a folder

files-empty-folder = Thư mục này trống.
files-truncated = Đang hiển thị { $count } mục đầu tiên theo tên.
files-read-at = Đã tải lúc { $time }
files-outside = Ngoài thư mục
files-outside-tip = Không thể mở liên kết trỏ ra ngoài thư mục của phiên.
files-broken-link = Liên kết hỏng
files-cannot-open = Không thể mở
files-unsaved = Chưa lưu

## A file

files-changed = Cập nhật: { $time }
files-lines = { $count } dòng
files-crlf = Tệp này dùng ký tự xuống dòng CRLF và vẫn giữ CRLF khi lưu.
files-read-only = Chỉ đọc
files-unsaved-changes = Có thay đổi chưa lưu
files-saved = Đã lưu ({ $time })
files-view = Xem trước
files-source = Văn bản
files-wrap = Ngắt dòng
files-wrap-tip = Tự động ngắt các dòng dài
files-too-large = Tệp này quá lớn để hiển thị ({ $size }). Văn bản tối đa 1 MB và hình ảnh tối đa 5 MB.
files-not-text = Đây không phải là tệp văn bản (tệp nhị phân hoặc có bảng mã khác UTF-8) nên không được hiển thị.
files-empty-file = Tệp này trống.
files-encoding-auto = Tự động
files-view-only = Chỉ xem
files-view-only-tip = Chỉ có thể sửa và lưu những tệp đọc được đúng dưới dạng UTF-8
files-crlf-view-only = Tệp này dùng ký tự xuống dòng CRLF.
files-loading = Đang tải…
files-line-too-long = Có một dòng quá dài nên văn bản không được hiển thị. Nếu bảng mã không đúng, hãy chọn bảng mã khác ở ô phía trên.
files-not-text-in-encoding = Không đọc được tệp dưới dạng văn bản nên không hiển thị. Hãy thử chọn bảng mã khác ở ô phía trên.

## Saving a file

files-not-saved = Không thể lưu tệp.
files-conflict = Tệp này đã thay đổi kể từ khi bạn bắt đầu chỉnh sửa (có thể Claude đã sửa). Nếu bạn ghi đè, những thay đổi đó sẽ mất.
files-conflict-refused = Tệp chưa được lưu. Tệp đã thay đổi kể từ khi bạn bắt đầu chỉnh sửa (có thể Claude đã sửa). Nếu bạn ghi đè, những thay đổi đó sẽ mất.
files-overwrite = Ghi đè
files-discard-and-reload = Bỏ chỉnh sửa và tải lại
files-discard-and-reload-question = Bỏ các chỉnh sửa của bạn và tải tệp ở trạng thái hiện tại?
files-discard-question = Bỏ các thay đổi chưa lưu và ngừng chỉnh sửa?
files-leave-title = Rời khỏi trang web?
files-leave-detail = Các thay đổi bạn đã thực hiện có thể không được lưu.
files-leave = Rời khỏi
files-view-not-kept = Không thể lưu cách hiển thị tệp. { $error }

## A picture

files-image-loading = Đang tải hình ảnh…
files-image-format = Không thể hiển thị hình ảnh có định dạng này ({ $type }).
files-image-unreadable = Không thể đọc dữ liệu của hình ảnh.
files-image-not-decoded = Không thể giải mã hình ảnh. { $error }
files-image-not-read = Không thể đọc tệp này dưới dạng hình ảnh nên không hiển thị.
files-image-too-large = Hình ảnh này quá lớn để hiển thị ({ $size }). Hình ảnh tối đa 5 MB.
files-image-previous = Hình ảnh trước (←)
files-image-next = Hình ảnh tiếp theo (→)
files-image-scale = Thu phóng
files-image-fit = Vừa khung
files-image-fit-tip = Trở về kích thước thấy được toàn bộ hình ảnh

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Quay lại phiên
files-panel-width-not-kept = Không thể lưu độ rộng của bảng. { $error }
files-session-not-found = Không tìm thấy phiên này. Phiên đã kết thúc, hoặc gasho-daemon trên { $name } chưa kết nối.
files-session-not-found-unnamed = Không tìm thấy phiên này. Phiên đã kết thúc, hoặc gasho-daemon trên máy chủ làm việc này chưa kết nối.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Kết thúc shell
files-terminal-opening = Đang mở…
files-terminal-reopen = Mở lại
files-terminal-reconnecting = Đang kết nối lại với máy chủ Gasho…
files-terminal-exited = Shell đã kết thúc.
files-terminal-exited-code = Shell đã kết thúc (mã thoát { $code }).
files-terminal-exited-error = Terminal đã kết thúc: { $error }
files-terminal-not-opened = Không thể mở terminal.
files-terminal-hub-old = gasho-hub này không hỗ trợ terminal. Hãy cập nhật gasho-hub.
files-terminal-not-permitted = { $plugin } không có quyền mở terminal (permissions trong gasho-plugin.json).
files-terminal-server-unknown = Không nhận ra máy chủ làm việc này.
files-terminal-daemon-old = gasho-daemon trên máy chủ làm việc này quá cũ để mở terminal. Hãy cập nhật gasho-daemon.
files-terminal-no-session = Phiên này không có trên máy chủ làm việc.
