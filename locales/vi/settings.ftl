# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Cài đặt
settings-none-found = Không có cài đặt nào khớp.
settings-agents-heading = Mặc định cho phiên mới
settings-agents = Agent

## 一般

settings-general = Chung
settings-general-value-on = Gửi bằng Ctrl+Enter: Bật
settings-general-value-off = Gửi bằng Ctrl+Enter: Tắt
settings-general-words = gửi bằng Ctrl+Enter xuống dòng dòng mới Return

settings-ctrl-enter-send = Gửi bằng Ctrl+Enter
settings-ctrl-enter-send-description = Khi bật, Enter xuống dòng trong ô nhập, còn Ctrl+Enter (⌘+Enter trên macOS) sẽ gửi. Khi tắt, Enter sẽ gửi, còn Shift+Enter xuống dòng. Chỉ áp dụng trên thiết bị này.
settings-ctrl-enter-send-not-saved = Không thể lưu cách gửi tin nhắn. { $error }

## 表示

settings-display = Hiển thị
settings-display-value = Chữ trò chuyện { $size }px
settings-display-words = cỡ chữ cuộc trò chuyện phông chữ mẫu đặt lại về mặc định

settings-theme = Chủ đề
settings-theme-description = Màu sắc của toàn bộ màn hình. Khi bạn chưa chọn chủ đề, màu sắc sẽ theo plugin chủ đề đang bật. Chỉ áp dụng trên thiết bị này.
settings-theme-gasho = Gasho (mặc định)
settings-theme-light = Sáng
settings-theme-not-saved = Không thể lưu chủ đề. { $error }
settings-theme-plugin-note = Bạn có thể chọn chủ đề trong “Cài đặt”, ở mục “Hiển thị”.
settings-theme-words = chủ đề bảng màu phối màu màu sắc

settings-island-header = Hiển thị đầu trang dưới dạng Dynamic Island
settings-island-header-description = Đầu trang trong màn hình của phiên nổi phía trên cuộc trò chuyện dưới dạng Dynamic Island. Bình thường đầu trang được thu gọn và mở ra khi bạn đưa con trỏ vào. Chỉ áp dụng trên thiết bị này.
settings-island-header-not-saved = Không thể lưu cài đặt đầu trang. { $error }

settings-text-size = Cỡ chữ cuộc trò chuyện
settings-text-size-description = Chữ của cuộc trò chuyện trên màn hình phiên. Chữ trong ô nhập không thay đổi. Chỉ áp dụng trên thiết bị này.
settings-text-size-description-plugins = Chữ của cuộc trò chuyện trên màn hình phiên và chữ bạn đọc trên màn hình plugin. Chữ trong ô nhập và nút không thay đổi. Chỉ áp dụng trên thiết bị này.
settings-text-size-standard = { " " }(mặc định)
settings-text-size-reset = Đặt lại về mặc định
settings-text-size-smaller = Nhỏ hơn
settings-text-size-larger = Lớn hơn
settings-text-size-sample = Mẫu
settings-text-size-not-saved = Không thể lưu cỡ chữ. { $error }

settings-sample-request = Nút đăng nhập đôi khi không bấm được. Hãy tìm nguyên nhân và sửa giúp tôi
settings-sample-cause = Nguyên nhân là điều kiện vô hiệu hóa nút. Địa chỉ email có **dấu cách** ở đầu hoặc cuối bị coi là không hợp lệ.
settings-sample-trimmed = Dấu cách ở đầu và cuối địa chỉ nay được loại bỏ trước khi kiểm tra
settings-sample-tested = Đã thêm một bài kiểm thử cho `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Thông tin về “{ $title }”

## 通知

settings-notifications = Thông báo
settings-notifications-on = Bật · { $count } loại
settings-notifications-off = Tắt
settings-notifications-words = chuông thông báo trên máy tính thông báo trên thiết bị này thông báo trên trang chủ xong chờ bạn sẵn sàng nhận prompt lỗi

settings-notify = Thông báo trên thiết bị này
settings-notify-description = Khi Gasho đang chạy, thông báo của hệ thống chỉ hiển thị tên phiên và loại thông báo, không hiển thị nội dung cuộc trò chuyện. Thiết bị này không nhận thông báo khi Gasho đang ở phía trước. Chỉ áp dụng trên thiết bị này.
settings-notify-choose = Bật để chọn những loại bạn muốn được thông báo.
settings-notify-not-saved = Không thể lưu cài đặt thông báo. { $error }
settings-notify-not-shown = Không thể hiện thông báo trên thiết bị này: { $why }

settings-home-notify = Thông báo trên Trang chủ
settings-home-notify-description = Các loại hiển thị trong danh sách trên Trang chủ, trong con số bên cạnh “Trang chủ” và trên biểu tượng chuông trong thanh bên và các tab. Thông báo thuộc loại bạn tắt vẫn được giữ lại. “Thông báo trên thiết bị này” quyết định loại nào được gửi đến thiết bị này. Giống nhau trên mọi thiết bị.

settings-notify-done = Xong
settings-notify-done-note = Khi agent phản hồi xong
settings-notify-permission = Chờ bạn
settings-notify-permission-note = Khi một yêu cầu cấp quyền, câu hỏi hoặc kế hoạch cần bạn trả lời
settings-notify-idle = Sẵn sàng nhận prompt
settings-notify-idle-note = Khi không có prompt mới trong một lúc sau phản hồi
settings-notify-error = Lỗi
settings-notify-error-note = Khi một phiên dừng vì lỗi

## The agents' defaults

settings-agent-default = Mặc định của { $agent }
settings-no-effort = Không có Effort
settings-claude-words = agent mặc định mô hình mặc định Effort mặc định Opus Fable Sonnet Haiku
settings-agent-words = agent mặc định mô hình Effort
settings-qwen-words = agent mặc định mô hình Effort không suy nghĩ
settings-defaults-words = agent mặc định mô hình Effort giá

settings-default-agent = Đặt làm agent mặc định
settings-default-agent-claude = “+” sẽ khởi chạy Claude Code. Mục này tự tắt khi bạn đặt agent khác làm mặc định. Giống nhau trên mọi thiết bị.
settings-default-agent-other = “+” sẽ khởi chạy { $agent }, hoặc Claude Code trên máy chủ làm việc không dùng được { $agent }. Tắt mục này để trở lại Claude Code. Giống nhau trên mọi thiết bị.
settings-defaults-agent = Agent mặc định
settings-defaults-agent-description = Agent mà “+” sẽ khởi chạy. Trên máy chủ làm việc không dùng được agent bạn chọn, Claude Code sẽ được khởi chạy. Giống nhau trên mọi thiết bị.
settings-defaults-claude-description = Mô hình và Effort cho các phiên Claude Code mới, dù bắt đầu từ màn hình, từ plugin hay bằng gasho-daemon session launch. Nếu mô hình không có mức Effort này, phiên sẽ bắt đầu với mức gần nhất mà mô hình có. Sau khi phiên bắt đầu, bạn có thể chuyển mô hình và Effort của phiên đó ở ô nhập. Không áp dụng khi mở lại hoặc fork phiên. Giống nhau trên mọi thiết bị.
settings-defaults-pick-model = Chọn mô hình
settings-defaults-models = Mô hình của { $agent }
settings-defaults-price = Đầu vào ${ $input } · Đầu ra ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Mô hình cho các phiên Claude Code mới, dù bắt đầu từ màn hình, từ plugin hay bằng gasho-daemon session launch. Sau khi phiên bắt đầu, bạn có thể chuyển mô hình của phiên đó ở ô nhập. Không áp dụng khi mở lại hoặc fork phiên. Giống nhau trên mọi thiết bị.
settings-claude-effort-description = Effort cho các phiên Claude Code mới. Nếu mô hình không có mức này, phiên sẽ bắt đầu với mức gần nhất mà mô hình có. Không áp dụng khi mở lại hoặc fork phiên. Giống nhau trên mọi thiết bị.
settings-agent-model-description = Mô hình và Effort cho các phiên { $agent } mới, dù bắt đầu từ màn hình, từ plugin hay bằng gasho-daemon session launch. Nếu { $agent } trên máy chủ làm việc không có mô hình hoặc Effort đó, phiên sẽ bắt đầu mà không dùng mục đó và cho biết điều này trên màn hình. Không áp dụng khi mở lại hoặc fork phiên. Giống nhau trên mọi thiết bị.
settings-agent-model-description-near = Mô hình và Effort cho các phiên { $agent } mới, dù bắt đầu từ màn hình, từ plugin hay bằng gasho-daemon session launch. Nếu { $agent } trên máy chủ làm việc không có mô hình đó, phiên sẽ bắt đầu mà không dùng mô hình đó. Nếu mô hình không có Effort đó, mức gần nhất sẽ được dùng. Cả hai trường hợp đều được cho biết trên màn hình. Không áp dụng khi mở lại hoặc fork phiên. Giống nhau trên mọi thiết bị.

settings-model-own = Theo cài đặt trong { $agent } trên máy chủ làm việc
settings-model-not-listed = Không có trong danh sách
settings-model-not-anywhere = Không có trong danh sách của máy chủ làm việc nào
settings-model-not-on-pro = Không dùng được với gói Pro
settings-more-models = Mô hình khác
settings-no-fable-on-pro = Không thể dùng Fable trên máy chủ làm việc thuộc gói Pro. Dù mô hình mặc định là Fable, các phiên ở đó vẫn bắt đầu với mô hình mặc định của Claude Code.
settings-no-models-yet = Hãy mở một phiên { $agent } để chọn từ danh sách mô hình của { $agent } tại đây.

settings-claude-effort-own = Bắt đầu theo cài đặt của Claude Code trên máy chủ làm việc (effortLevel).
settings-agent-effort-own = Bắt đầu theo cài đặt của { $agent }.
settings-model-without-effort = { $model } không có các mức Effort.
settings-effort-none = Không suy nghĩ
settings-effort-none-note = Trả lời mà không suy nghĩ
settings-effort-minimal-note = Trả lời gần như không suy nghĩ
settings-effort-ultra-note = Suy nghĩ lâu nhất và tự chia nhỏ công việc

settings-default-model-gone = Mô hình mặc định “{ $model }” không có trong danh sách của { $agent } trên máy chủ làm việc nào. Thay vào đó, các phiên sẽ bắt đầu với mô hình mặc định của { $agent }.
settings-default-effort-without = { $model } không có các mức Effort. Các phiên sẽ bắt đầu mà không dùng Effort mặc định “{ $effort }”.
settings-default-effort-near = { $model } không có Effort mặc định “{ $effort }”. Các phiên sẽ bắt đầu với mức gần nhất mà mô hình có.
settings-default-effort-not-on-model = Không thể dùng Effort mặc định “{ $effort }” với { $model }. Thay vào đó, các phiên sẽ bắt đầu với Effort mặc định của { $agent }.
settings-default-effort-not-on-any = Không thể dùng Effort mặc định “{ $effort }” với bất kỳ mô hình nào của { $agent }. Thay vào đó, các phiên sẽ bắt đầu với Effort mặc định của { $agent }.

## サイドバー

settings-sidebar = Thanh bên
settings-sidebar-value-no-headings = Không có đề mục worktree
settings-sidebar-value-headings = { $count } đề mục worktree
settings-sidebar-value-items = { $count } mục · { $hidden } mục ẩn
settings-sidebar-words = đề mục worktree trạng thái tự đặt mục trong thanh bên đổi thứ tự công cụ khác khôi phục thứ tự ban đầu

settings-item-look = Cách hiển thị các mục trong thanh bên
settings-item-look-description = Cách hiển thị các mục ở phần trên của thanh bên, từ “Trang chủ” đến “Cài đặt”. Chỉ áp dụng trên thiết bị này.
settings-item-look-names = Kèm tên
settings-item-look-standard = (mặc định)
settings-item-look-tiles = Chỉ biểu tượng
settings-item-look-not-saved = Không thể lưu cách hiển thị các mục trong thanh bên. { $error }
settings-item-look-words = cách hiển thị các mục trong thanh bên kèm tên chỉ biểu tượng ô

settings-items = Các mục trong thanh bên
settings-items-description = Kéo hoặc dùng ↑↓ để đổi thứ tự. Tắt một mục do plugin thêm để ẩn mục đó khỏi thanh bên; bạn vẫn có thể mở từ “Công cụ khác” phía trên “Cài đặt”. Giống nhau trên mọi thiết bị.
settings-items-reset = Khôi phục thứ tự ban đầu
settings-items-drag = Kéo để đổi thứ tự
settings-items-show = Hiện { $item } trong thanh bên
settings-items-of-gasho = Thuộc Gasho
settings-items-of-plugin = Plugin { $plugin }
settings-items-of-plugin-hidden = Plugin { $plugin } · Trong “Công cụ khác”
settings-items-more = Công cụ khác
settings-items-more-holds = Chứa { $count } mục ẩn. Luôn ở phía trên “Cài đặt”
settings-items-more-empty = Chỉ xuất hiện khi có mục ẩn
settings-items-last = Luôn ở cuối

settings-headings = Đề mục worktree
settings-headings-description = Các đề mục dùng khi thanh bên nhóm worktree theo “Trạng thái tự đặt”. Để xem các đề mục theo thứ tự này, hãy mở menu ▤ của danh sách worktree trong thanh bên và nhóm theo “Trạng thái tự đặt”. Kéo worktree vào một đề mục để đặt vào đó. Các worktree chưa thuộc đề mục nào và các worktree có đề mục đã bị xóa nằm trong “Khác” ở cuối. Các đề mục và worktree trong đó giống nhau trên mọi thiết bị.
settings-headings-count = { $count } đề mục
settings-headings-none = Chưa có đề mục nào. Mọi worktree đều nằm trong “Khác”.
settings-headings-add = Thêm đề mục
settings-headings-delete = Xóa
settings-headings-too-long = Tên đề mục chỉ được dài tối đa { $max } ký tự.
settings-move-up = Di chuyển lên
settings-move-down = Di chuyển xuống

## プラグイン

settings-plugins = Plugin
settings-plugins-words = cài đặt plugin
settings-orchestration-words = agent điều phối mô hình cho từng vai trò ứng viên Effort thêm vai trò khi sắp hết mức sử dụng giới hạn đặc điểm của các mô hình đặt lại về mặc định

## バージョン

settings-versions = Phiên bản
settings-versions-words = phiên bản gasho-hub gasho-daemon gasho-gpui API plugin sao chép cập nhật
settings-versions-hub = Máy chủ Gasho (gasho-hub)
settings-versions-build = Bản dựng ứng dụng
settings-versions-plugin-api = API plugin
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API plugin { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Sao chép phiên bản
settings-versions-copied = Đã sao chép
settings-versions-update = Cập nhật lên { $version }
settings-versions-newer = Đã có { $version }
settings-versions-open-updates = Mở phần cập nhật trong màn hình “Thiết bị”

## ログ

settings-logs = Nhật ký
settings-logs-words = log nhật ký chạy lỗi cảnh báo xuất
settings-logs-source = Nhật ký cần đọc
settings-logs-level = Mức
settings-logs-level-all = Tất cả các mức
settings-logs-level-info = Thông tin trở lên
settings-logs-level-warn = Cảnh báo trở lên
settings-logs-level-error = Chỉ lỗi
settings-logs-since = Ngày đầu
settings-logs-since-all = Từ đầu
settings-logs-since-day = Từ: { $day }
settings-logs-until = Ngày cuối
settings-logs-until-all = Đến mới nhất
settings-logs-until-day = Đến: { $day }
settings-logs-search = Lọc theo từ
settings-logs-refresh = Tải lại
settings-logs-export = Xuất
settings-logs-offline = Không thể đọc nhật ký vì chưa kết nối.
settings-logs-outdated = Để đọc nhật ký, hãy cập nhật: { $programs }
settings-logs-off = Cài đặt hiện không lưu nhật ký.
settings-logs-unreadable = Không thể đọc nhật ký.
settings-logs-no-answer = Không có phản hồi.
settings-logs-none = Không có dòng nào khớp.
settings-logs-empty = Chưa có nhật ký.
settings-logs-end = Không có nhật ký cũ hơn.
settings-logs-searched = Đến đây chưa có dòng nào khớp.
settings-logs-search-on = Tìm tiếp
settings-logs-skipped = Số dòng không đọc được: { $count }
settings-logs-saved = Đã lưu: { $file }
settings-logs-not-saved = Không thể lưu: { $error }

## モニタ

settings-monitor = Giám sát
settings-monitor-words = phần cứng giám sát CPU GPU bộ nhớ ổ đĩa mạng tải mức sử dụng
settings-monitor-every = Cập nhật mỗi 2 giây
settings-monitor-outdated = Hãy cập nhật gasho-daemon và máy chủ Gasho để xem.
settings-monitor-outdated-direct = Hãy cập nhật gasho-daemon để xem.
settings-monitor-behind = Tạm dừng cập nhật khi cửa sổ nằm sau cửa sổ khác.
settings-monitor-stopped = Đã ngừng cập nhật.
settings-monitor-cores = { $count } nhân
settings-monitor-load = Tải { $load }
settings-monitor-disk = Ổ đĩa
settings-monitor-network = Mạng
settings-monitor-read = Đọc { $speed }
settings-monitor-written = Ghi { $speed }
settings-monitor-received = Nhận { $speed }
settings-monitor-sent = Gửi { $speed }
settings-monitor-speed = { $amount }/giây
settings-monitor-highest = Cao nhất { $speed }
settings-monitor-graph = 5 phút qua: { $values }
settings-monitor-range = { $low } đến { $high }
settings-monitor-gpus-unreadable = Không đọc được giá trị của GPU
settings-monitor-no-gpu = Không có GPU
settings-monitor-gpu-driver = Không đọc được mức sử dụng vì không dùng được nvidia-smi
settings-monitor-gpu-permission = Không đọc được mức sử dụng vì không có quyền
settings-monitor-gpu-unsupported = Không đọc được mức sử dụng của GPU này
settings-monitor-unreadable = Không đọc được
settings-monitor-disk-space-unreadable = Không đọc được dung lượng đã dùng
settings-monitor-disk-speed-unreadable = Không đọc được tốc độ đọc và ghi

## Errors

settings-file-missing = Không tìm thấy tệp cài đặt.
settings-not-saved = Không thể lưu: { $error }
settings-refused = Máy chủ Gasho đã từ chối.
settings-no-answer = Không nhận được phản hồi.
