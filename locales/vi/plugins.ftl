# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugin
plugins-search = Tìm theo tên hoặc tính năng
plugins-tab-installed = Đã cài
plugins-tab-find = Khám phá
plugins-tab-updates = Bản cập nhật
plugins-none-match = Không có plugin nào khớp.
plugins-none-to-update = Không có plugin nào cần cập nhật.
plugins-none-installed = Chưa cài plugin nào.
plugins-no-catalog = Không có danh mục GashoPlugins.
plugins-catalog-loading = Đang tải danh mục…
plugins-catalog-empty = GashoPlugins không có plugin nào.
plugins-catalog-not-loaded = Danh mục chưa được tải.
plugins-on-server = Các plugin đã cài trên máy chủ Gasho.
plugins-catalog-failed = Không thể tải danh mục: { $why }

## Updating them all

plugins-update-all = Cập nhật tất cả ({ $count })
plugins-updating-all = Đang cập nhật ({ $index }/{ $total }): { $name }
plugins-update-all-ask = Cập nhật { $count } plugin?
plugins-update-all-how = Lần lượt từng plugin một, phiên bản mới được tải từ GashoPlugins và thay cho phiên bản cũ. Phiên bản mới chạy ngay trên các màn hình đang mở và trong gasho-daemon.
plugins-update-all-failed-one = Plugin nào không cập nhật được sẽ được giữ nguyên và các plugin còn lại vẫn tiếp tục.
plugins-update-all-leaving = Nếu bạn rời màn hình này, plugin đang cập nhật sẽ hoàn tất, nhưng các plugin sau đó sẽ không được cập nhật.
plugins-confirm-update = Cập nhật

## A card and its button

plugins-actions = { $count } thao tác
plugins-asks = Các thao tác plugin nhờ Gasho thực hiện
plugins-runs = Các lệnh plugin chạy
plugins-install = Cài
plugins-installing = Đang cài…
plugins-installed = Đã cài
plugins-is-installed = Đã cài
plugins-update = Cập nhật
plugins-updating = Đang cập nhật…
plugins-updated = Đã cập nhật

## What a plugin may do, one to a line

plugins-may-input = Gửi tin nhắn đến phiên
plugins-may-launch = Bắt đầu phiên
plugins-may-remove-session = Xóa phiên
plugins-may-remove-worktree = Xóa worktree
plugins-may-notification = Nhận thông báo của phiên
plugins-may-terminal = Mở terminal
plugins-may-process = Chạy lệnh
plugins-may-github-read = Đọc dữ liệu từ GitHub
plugins-may-github-write = Ghi dữ liệu lên GitHub
plugins-may-files-read = Đọc tệp trong kho lưu trữ
plugins-may-session-read = Đọc cuộc trò chuyện của phiên
plugins-may-session-ask = Đặt câu hỏi trong bản sao của phiên
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Quyền: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Không chạy trên máy chủ làm việc.
plugins-old-daemon = Có máy chủ làm việc dùng gasho-daemon cũ.
plugins-old-daemons = gasho-daemon trên { $servers } quá cũ nên phiên bản này sẽ không chạy ở đó. Hãy cập nhật gasho-daemon trước.
plugins-old-daemons-of-all = gasho-daemon trên { $servers } quá cũ nên phiên bản mới của các plugin sau sẽ không chạy ở đó: { $plugins }. Hãy cập nhật gasho-daemon trước.
plugins-not-in-catalog = Không có trong danh mục GashoPlugins.
plugins-absorbed = Nay đã là một phần của Gasho. Hãy gỡ plugin.
plugins-two-themes = Có từ hai chủ đề trở lên đang bật và { $theme } là chủ đề đang được dùng. Hãy tắt những chủ đề bạn không dùng.
plugins-version-needs-api = { $version } cần API { $api }.
plugins-needs-api = Gasho này không dùng được (cần API plugin { $api }).
plugins-disabled = Đang tắt.
plugins-in-development = Đang phát triển (liên kết từ thư mục)
plugins-web-part = Phần thêm vào màn hình không chạy trong ứng dụng máy tính (hãy dùng Gasho trên trình duyệt).
plugins-component-views = Phần thêm vào màn hình không chạy trong bản Gasho này (dùng được trong Gasho Canary).

## Its detail

plugins-asks-nothing = Không thao tác với phiên hay worktree
plugins-where = Nơi chạy
plugins-where-everywhere = Trong ứng dụng và trên mọi máy chủ làm việc
plugins-where-app = Chỉ trong ứng dụng
plugins-where-hub = Trong ứng dụng và trên máy chủ Gasho
plugins-where-hub-and-everywhere = Trong ứng dụng, trên máy chủ Gasho và trên mọi máy chủ làm việc
plugins-where-unknown = Có thể chạy cả bên ngoài ứng dụng
plugins-open-settings = Mở cài đặt của plugin này
plugins-enabled-at-once = Plugin được bật ngay sau khi cài.
plugins-detail-installing = Đang cài…
plugins-detail-updating = Đang cập nhật…
plugins-detail-changing = Đang thay đổi…
plugins-update-to = Cập nhật lên v{ $version }
plugins-enable = Bật
plugins-disable = Tắt
plugins-remove = Gỡ
plugins-remove-link = Gỡ (xóa liên kết)
plugins-disabled-everywhere = Plugin đang tắt nên không chạy trên máy chủ làm việc nào.
plugins-no-working-servers = Chưa đăng ký máy chủ làm việc nào.

## How its part on a working server stands

plugins-state-running = Đang chạy
plugins-state-stopped = Đang khởi động
plugins-state-off = Tắt
plugins-state-old = gasho-daemon đã cũ
plugins-state-failed = Thất bại

## Before it is installed

plugins-install-ask = Cài { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Plugin được bật ngay sau khi cài. Plugin chạy với cùng các quyền như màn hình của chính Gasho.
plugins-install-servers = Phần chạy trên máy chủ làm việc sẽ chạy trên tất cả các máy chủ làm việc, kể cả những máy bạn đăng ký sau này.

## Removing it, with 元に戻す

plugins-removed = Đã gỡ { $name }
plugins-restored = Đã khôi phục { $name }

## Its settings

plugins-setting-shared = Dùng chung cho mọi thiết bị
plugins-not-a-number = Hãy nhập một số.

## Errors

plugins-not-installed-now = Không thể cài.
plugins-not-updated = Không thể cập nhật.
plugins-not-updated-to = Không thể cập nhật lên { $version }.
plugins-not-removed = Không thể gỡ.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Plugin chưa được cài.
plugins-is-disabled = Plugin đang tắt.
plugins-api-unsupported = Phiên bản API plugin này không được hỗ trợ.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Plugin này không có component chạy trong ứng dụng (app).
plugins-part-newer-api = Gasho này chạy được phần app dùng API plugin { $api } trở xuống (plugin này cần { $wanted }).
plugins-part-disabled = { $name } đang tắt.
plugins-part-unavailable = Không thể chạy phần app trên máy tính này.
plugins-part-not-here = Không thể chạy phần app của plugin trên màn hình này.
plugins-part-no-wasmtime = Không thể chuẩn bị wasmtime: { $error }
plugins-part-no-thread = Không thể khởi chạy luồng của plugin: { $error }
plugins-part-no-runtime = Không thể thiết lập môi trường chạy plugin: { $error }
plugins-part-stopped = Plugin đã dừng.
plugins-part-panicked = Plugin đã bị dừng vì Gasho gặp sự cố khi chạy plugin này.
plugins-part-failed = Đã xảy ra lỗi. Hãy xem nhật ký của Gasho để biết chi tiết.
plugins-component-wrong-shape = Component không đúng dạng: { $error }
plugins-component-too-large = Component quá lớn ({ $size } B).
plugins-component-unread = Không thể đọc component: { $error }
plugins-call-no-answer = Máy chủ Gasho không phản hồi.
plugins-call-not-sent = Không thể gửi đến máy chủ Gasho.
plugins-call-bad-json = Giá trị không phải là JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Màn hình này không còn nữa. Hãy mở lại.
plugins-view-unknown-part = Phiên bản Gasho này không thể hiển thị thành phần này
plugins-view-bad-tree = Cây thành phần của màn hình không đúng dạng.
plugins-view-no-part = Phần plugin hiển thị màn hình này hiện không chạy.
plugins-view-starting = Đang khởi động…
plugins-view-old-daemon = gasho-daemon trên máy chủ làm việc này quá cũ để chạy plugin này. Hãy cập nhật gasho-daemon.
plugins-view-part-failed = Không thể chạy plugin.
plugins-view-server-missing = Không tìm thấy máy chủ làm việc của màn hình này.
plugins-view-server-offline = Chưa kết nối với { $server } nên không thể hiển thị màn hình này.
plugins-view-unusable = Không thể hiển thị màn hình này vì không dùng được { $plugin } trên { $server } ({ $why }).
plugins-view-why-old = phiên bản đang chạy ở đó không hiển thị được màn hình này
plugins-view-why-not-there = chưa được cài ở đó
plugins-view-too-many = Đang mở quá nhiều màn hình plugin. Hãy đóng bớt các màn hình khác.
plugins-view-timed-out = Đã dừng vì mất quá nhiều thời gian.
plugins-view-offline = Máy chủ làm việc đang ngoại tuyến. Bạn có thể tiếp tục từ chỗ đang dở khi máy chủ kết nối lại.
plugins-view-still-loading = Màn hình đang tải. Hãy chờ một chút rồi thử lại.
plugins-view-not-sent-why = Không thể gửi. { $why }
plugins-view-hub-lost-unsent = Không thể gửi vì đã mất kết nối với máy chủ Gasho.
plugins-view-server-lost = Đã mất kết nối với máy chủ làm việc nên không rõ kết quả.
plugins-view-server-lost-unsent = Không thể gửi vì đã mất kết nối với máy chủ làm việc.
plugins-view-part-lost = Plugin đã dừng nên không rõ kết quả.
plugins-view-part-lost-unsent = Không thể gửi vì plugin đã dừng.
plugins-view-no-terminal = Terminal của phiên này hiện không mở.
plugins-number-between = Hãy nhập một số từ { $min } đến { $max }.
plugins-number-at-least = Hãy nhập một số từ { $min } trở lên.
plugins-number-at-most = Hãy nhập một số từ { $max } trở xuống.
plugins-view-board-keys = Dùng các phím mũi tên để di chuyển và nhấn Enter để thả. Nhấn Esc để đưa về chỗ cũ.
plugins-view-menu = Menu
plugins-view-details = Chi tiết
plugins-view-pick = Chọn
plugins-view-choose = Hãy chọn một mục
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Gỡ { $name }
plugins-view-lines-before = Hiển thị { $count } dòng trước đó
plugins-view-lines-after = Hiển thị { $count } dòng còn lại
plugins-view-bad-image = Không thể đọc định dạng này
plugins-view-filter = Lọc
plugins-view-create = Tạo “{ $name }”
plugins-view-picker-loading = Đang tải…
plugins-view-picker-none = Không có mục nào khớp.
plugins-view-picker-more = Vẫn còn mục khác. Hãy nhập tiếp tên.
plugins-view-picker-apply = Áp dụng
plugins-view-unknown-server = Không rõ máy chủ làm việc: { $server }.
plugins-view-no-session = Không tìm thấy phiên này ({ $id }). Phiên đã kết thúc, hoặc gasho-daemon trên máy chủ làm việc của phiên chưa kết nối.
plugins-view-no-worktree = Không tìm thấy worktree này ({ $path }).
plugins-view-one-talk = Mỗi màn hình chỉ hiển thị được một cuộc trò chuyện.
plugins-view-not-managed = Phiên này không được hiển thị vì không được bắt đầu từ Gasho.
plugins-view-may-not-send = { $plugin } không có quyền gửi tin nhắn đến phiên (permissions trong gasho-plugin.json).
plugins-view-talk-unread = Không thể đọc cuộc trò chuyện: { $why }
plugins-view-talk-waits = Đang chờ bạn. Hãy trả lời trong màn hình của phiên.
plugins-view-talk-works = Đang làm việc…
plugins-no-page = Trang này không tồn tại.
plugins-no-panel = Bảng này không tồn tại.
plugins-no-settings = Không có màn hình cài đặt.
plugins-no-tile = Ô này không tồn tại.
plugins-no-view = Màn hình này không tồn tại.
plugins-not-on-server = Plugin này chưa được cài trên máy chủ Gasho.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Không thể di chuyển “{ $session }” ({ $why }).
