# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } đã xong
app-notification-error = { $session } đã dừng vì lỗi
app-notification-question = { $session } có câu hỏi cho bạn
app-notification-plan = { $session } đang chờ bạn phê duyệt kế hoạch
app-notification-permission = { $session } đang chờ bạn cấp quyền
app-notification-idle = { $session } đã sẵn sàng nhận prompt
app-notice-done = Đã phản hồi xong
app-notice-permission = Đang chờ bạn
app-notice-idle = Sẵn sàng nhận prompt
app-notice-error = Đã dừng vì lỗi
app-notification-open = Mở

## Before the connection (src/ui/auth.rs)

app-connecting = Đang kết nối với máy chủ Gasho…
app-connect-failed = Không thể kết nối với máy chủ Gasho
app-connect-failed-note = Đang tự động thử lại. Nếu bạn đã đổi URL, hãy nhấn “Kết nối lại”.
app-server-url = URL máy chủ
app-reconnect = Kết nối lại
app-register-again = Đăng ký lại
app-register-title = Đăng ký thiết bị này
app-register-note = Để dùng Gasho, hãy đăng ký thiết bị này bằng mã đăng ký.
app-registration-code = Mã đăng ký
app-device-name = Tên thiết bị này
app-code-how = Lấy mã đăng ký bằng một trong hai cách sau. Mỗi mã chỉ dùng được một lần, trong vòng 10 phút.
app-code-by-command = Chạy { $command } trên máy chủ Gasho
app-code-by-device = Trên một thiết bị đã đăng ký, mở màn hình “Thiết bị” của Gasho
app-connects-to = Máy chủ: { $url }
app-change-server = Đổi

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Máy chủ Gasho (gasho-hub) cũ hơn ứng dụng này nên một số chức năng sẽ không hoạt động đúng. Hãy cập nhật máy chủ Gasho trong màn hình “Thiết bị”.
app-outdated = Ứng dụng GPUI (gasho-gpui) cũ hơn máy chủ Gasho nên một số chức năng sẽ không hoạt động đúng. Hãy cập nhật ứng dụng GPUI.
app-open-devices = Mở “Thiết bị”
app-open-releases = Mở trang phát hành của ứng dụng GPUI
app-list-unread-newer = Không thể đọc danh sách mới từ máy chủ Gasho (gasho-hub). Đang hiển thị danh sách trước đó nên một số thông tin đã cũ.
app-list-unread-first = Không thể đọc danh sách từ máy chủ Gasho (gasho-hub) nên không thể hiển thị máy chủ làm việc và phiên.
app-list-unread-update = { $told } Hãy cập nhật ứng dụng GPUI và máy chủ Gasho lên phiên bản mới nhất.
app-list-unread = Không thể đọc danh sách.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = Đã có { $version }. Hãy cập nhật theo cách bạn đã dùng để cài ứng dụng.
app-update-by-package = Đã có { $version }. Hãy cập nhật ứng dụng bằng lệnh này.
app-update-move-app = Đã có { $version }. Để cập nhật từ đây, hãy chuyển { $app }.app vào thư mục “Ứng dụng” rồi mở lại.
app-update-downloading = Đang tải xuống { $version } ({ $percent }%)
app-update-checking = Đang kiểm tra { $version }…
app-update-ready = { $version } đã sẵn sàng. Nếu bạn mở lại ứng dụng, nội dung chưa gửi sẽ bị mất.
app-update-ready-unsaved = { $version } đã sẵn sàng. Nếu bạn mở lại ứng dụng, nội dung chưa gửi và các thay đổi chưa lưu trong tệp sẽ bị mất.
app-update-leave = Mở lại
app-update-leaving = Đang mở lại với { $version }…
app-update-failed = Không thể cập nhật lên { $version }. { $why }.
app-update-again = Thử lại
app-update-open-release = Mở trang phát hành
app-update-did-not-start = { $version } không khởi động được nên ứng dụng đã được hoàn nguyên về { $this }.
app-update-not-put = Không thể thay ứng dụng bằng { $version } nên ứng dụng đã mở lại với { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Trang chủ
app-worktree-not-listed = Worktree này không có trong thanh bên.
app-worktree-empty = Worktree này chưa có phiên nào. Hãy bắt đầu một phiên bằng nút + ở bên phải các tab, hoặc mở lại một cuộc trò chuyện trước đây từ lịch sử ở bên trái.
app-worktree-empty-without-tabs = Worktree này chưa có phiên nào. Hãy bắt đầu một phiên mới, hoặc mở lại một cuộc trò chuyện trước đây từ lịch sử ở bên trái của hàng phía trên.
app-worktree-of-registered = Đây là worktree của một kho lưu trữ bạn đã thêm, nên sẽ hiện trong thanh bên chừng nào Git còn liệt kê.
app-worktree-of-registered-named = Đây là worktree của một kho lưu trữ bạn đã thêm ({ $repo }), nên sẽ hiện trong thanh bên chừng nào Git còn liệt kê.
app-worktree-forget = Gỡ khỏi thanh bên
app-session-starting = Đang bắt đầu phiên. Phiên sẽ xuất hiện sau giây lát.
app-session-not-gasho = Phiên này không được hiển thị vì không được bắt đầu từ Gasho.
app-session-missing = Không tìm thấy phiên này. Phiên đã kết thúc, hoặc gasho-daemon trên máy chủ làm việc này chưa kết nối.
app-session-missing-on = Không tìm thấy phiên này. Phiên đã kết thúc, hoặc gasho-daemon trên { $server } chưa kết nối.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Tìm worktree, phiên và thao tác
app-palette-none = Không có kết quả nào khớp với “{ $query }”
app-palette-move = Di chuyển
app-palette-run = Chạy
app-palette-toggle = Mở hoặc đóng
app-palette-actions = Thao tác
app-palette-pages = Trang
app-palette-worktrees = Worktree
app-palette-sessions = Phiên
app-palette-open-sidebar = Mở thanh bên
app-palette-fold-sidebar = Thu gọn thanh bên
app-palette-next = Đến worktree tiếp theo
app-palette-no-next = Đây là worktree cuối cùng trong thanh bên.
app-palette-previous = Đến worktree trước đó
app-palette-no-previous = Đây là worktree đầu tiên trong thanh bên.
app-palette-next-session = Đến phiên tiếp theo
app-palette-no-next-session = Đây là phiên cuối cùng trong thanh bên.
app-palette-previous-session = Đến phiên trước đó
app-palette-no-previous-session = Đây là phiên đầu tiên trong thanh bên.
app-palette-delete-session = Xóa phiên đang mở…
app-palette-no-session = Dùng được khi đang mở một phiên.
app-palette-new-session = Phiên mới…
app-palette-repos = Thêm hoặc gỡ kho lưu trữ…
app-palette-clone = Clone kho lưu trữ…
app-palette-settings = Cài đặt
app-palette-accounts = Tài khoản
app-palette-branch = Nhánh { $branch }
app-palette-folder = Thư mục { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Tên đề mục mới
app-heading-name = Tên đề mục
app-filter-conversations = Lọc theo prompt hoặc dòng đầu tiên
app-search-settings = Tìm cài đặt
app-login-code = Mã
app-api-name = Ví dụ: Máy chủ suy luận của công ty
app-reaction-name = Ví dụ: epic-review
app-folder-name = Ví dụ: my-workspace
app-clone-repo = owner/name hoặc URL GitHub
app-clone-folder = Để trống sẽ dùng tên kho lưu trữ
app-other-answer = Khác (tự viết câu trả lời)
app-plan-feedback = Nêu điều cần thay đổi, Claude sẽ lập lại kế hoạch
app-screen-feedback = Cho { $agent } biết lý do hoặc việc cần làm thay thế (tùy chọn)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Để dùng, hãy đặt mô hình và khóa API trong ~/.qwen/ trên { $server }.
app-agent-needs-login = Để dùng, hãy chạy { $command } trên { $server }.
app-agent-not-checked = Không thể kiểm tra { $agent } trên { $server }.
app-launch-tip = { $action }: { $agent } (nhấp chuột phải hoặc nhấn giữ để chọn agent)
app-folder-missing = Hãy nhập thư mục.
app-launched = Đã bắt đầu
app-launched-warning = Đã bắt đầu ({ $warning })
app-not-launched = Không thể bắt đầu.
app-not-launched-in = Phiên mới trong “{ $worktree }”: { $why }
app-unknown-reason = không rõ lý do
app-register-folder-in-panel = Bạn có thể thêm thư mục này từ “Thêm kho lưu trữ” trong thanh bên.
app-register-folder-in-menu = Bạn có thể thêm thư mục này từ “Thêm hoặc gỡ kho lưu trữ…” trong menu lọc.

## The open session (src/ui/mod.rs)

app-send-failed = Không thể gửi
app-not-sent = Không thể gửi.
app-task-not-stopped = Không thể dừng.
app-not-answered = Không thể gửi câu trả lời.
app-cancel-failed = Không thể hủy.
app-background-not-kept = Không thể lưu trạng thái đóng/mở của danh sách chạy trong nền. { $error }
app-skills-outdated = gasho-daemon trên máy chủ làm việc này quá cũ để gợi ý kỹ năng. Hãy cập nhật gasho-daemon.
app-skills-failed = Không thể tải kỹ năng: { $error }
app-skills-not-loaded = không rõ lý do
app-skills-loading = Đang tải kỹ năng…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Không thể đính kèm tệp trong phiên này.
app-attach-remove = Không thể đính kèm tệp trong phiên này. Hãy gỡ các tệp đính kèm.
app-attach-pick = Chọn tệp để đính kèm
app-attach-pick-failed = Không thể mở hộp thoại chọn tệp: { $error }
app-save-where-failed = Không thể mở hộp thoại lưu: { $error }
app-file-saved = Đã lưu: { $path }
app-file-not-saved = Không thể lưu: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Không thể tải các cuộc trò chuyện trước đây.
app-history-not-reopened = Không thể mở lại cuộc trò chuyện.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Không thể đăng xuất: { $error }
app-worktree-not-moved = Không thể chuyển { $worktrees } ({ $reason }).
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
app-sidebar-not-kept = Không thể lưu trạng thái của thanh bên. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Dùng được
app-agent-logged-out = Chưa đăng nhập
app-agent-unknown = Không thể kiểm tra
app-agy-missing = Không tìm thấy agy (hãy đặt agy vào PATH hoặc trỏ GASHO_AGY_BIN đến đó)
app-agy-hub-outdated = Cập nhật máy chủ Gasho lên { $version } trở lên để dùng

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Đang mở
app-ref-draft = Bản nháp
app-ref-done = Hoàn thành
app-ref-not-planned = Không thực hiện
app-ref-merged = Đã merge
app-ref-closed = Đã đóng
app-ref-issue-opened = đã mở issue này vào { $date }
app-ref-pr-opened = đã mở PR này vào { $date }
app-ref-pr-merged = · đã đóng vào { $date }
app-ref-files = { $count } tệp
app-ref-no-changes = Không có thay đổi
app-ref-sub-issues = Sub-issue { $done }/{ $total }
app-ref-no-sub-issues = Không có sub-issue
app-ref-comments = { $count } bình luận
app-ref-closed-on = Đã đóng vào { $date }
app-ref-missing = Không tìm thấy #{ $number }
app-ref-failed = Không thể tải từ GitHub
app-ref-gh-logged-out = gh chưa đăng nhập trên máy này. Hãy chạy gh auth login trong terminal để xem.
app-ref-rate-limit = Đã đạt giới hạn của API. Hãy thử lại sau ít phút.
app-ref-gh-missing = Máy này chưa cài gh.

## Small parts

app-resize-tip = Kéo để đổi độ rộng (nhấp đúp để đặt lại)
app-undo = Hoàn tác
app-badge = { $count } phiên đang chờ bạn
app-desktop-comment = Ứng dụng gốc của { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Không xác định được vị trí của tệp cài đặt (hãy đặt { $variable })
app-config-failed = Không thể đọc hoặc ghi tệp cài đặt: { $error }
app-settings-not-kept = Không thể lưu cài đặt. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Thiết bị này chưa được đăng ký.
app-hub-shuts-out = Máy chủ Gasho không cho phép kết nối từ mạng của thiết bị này. Hãy kiểm tra cài đặt của máy chủ (GASHO_ALLOW_NETS) hoặc dùng URL https://.
app-hub-too-old = gasho-hub này quá cũ. Giao thức của gasho-hub là { $protocol }, còn ứng dụng này hỗ trợ { $from }–{ $to }.
app-hub-too-new = Ứng dụng GPUI này quá cũ. Giao thức của gasho-hub là { $protocol }, còn ứng dụng này hỗ trợ { $from }–{ $to }.
app-hub-url = URL phải bắt đầu bằng http:// hoặc https://: { $url }
app-hub-not-there = { $url } không phản hồi như một máy chủ Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, nơi { $url } trỏ đến, không phản hồi như một máy chủ Gasho ({ $why })
app-hub-unreachable = Không thể kết nối với máy chủ Gasho.
app-hub-status = { $path } trả về { $status }
app-hub-status-alone = Máy chủ Gasho trả về { $status }
app-hub-status-why = Máy chủ Gasho trả về { $status }: { $why }
app-hub-odd-answer = Phản hồi từ { $path } không đúng dạng của máy chủ Gasho
app-hub-not-ok = { $path } trả về ok: false
app-hub-not-json = Phản hồi từ { $path } không phải là JSON có { "{" }"hub"{ "}" }
app-hub-not-url = hub trong { $path } không phải là URL: { $value }
app-hub-redirect-not-followed = Ứng dụng không tự chuyển sang địa chỉ mà { $path } chuyển hướng đến. Nếu bạn đã dời máy chủ, hãy đăng ký lại bằng URL mới.
app-hub-not-followed = Ứng dụng không tự chuyển sang { $hub }, nơi { $path } trỏ đến. Nếu bạn đã dời máy chủ, hãy đăng ký lại bằng URL mới.
app-hub-no-cookie = Phản hồi của máy chủ Gasho không có cookie gasho_device
app-hub-refused-too-often = Bạn đã thử quá nhiều lần. Hãy chờ vài phút rồi nhập lại mã.
app-hub-refused-code = Mã không đúng, đã được sử dụng hoặc đã hết hạn.
app-hub-refused = Lỗi ({ $status }): { $why }
app-hub-answer-unread = Không thể đọc phản hồi: { $error }
app-hub-file-unread = Không thể đọc tệp ({ $status })
app-hub-file-unread-why = Không thể đọc tệp ({ $status }): { $why }
app-hub-file-cut = Không thể đọc toàn bộ tệp: { $error }
app-hub-file-cut-or-changed = Kết nối bị ngắt giữa chừng, hoặc tệp đã thay đổi trong lúc đọc
app-hub-file-size-unknown = Không xác định được kích thước tệp
app-hub-file-refused = Máy chủ làm việc không thể đọc tệp này (403)
app-hub-file-gone = Tệp không tồn tại (đã bị xóa hoặc di chuyển)
app-hub-file-offline = Không thể đọc tệp vì máy chủ làm việc đang ngoại tuyến (503)
app-hub-file-no-answer = Máy chủ làm việc không phản hồi (504)
app-hub-file-too-large = Tệp quá lớn (giới hạn: { $limit } MiB)
app-hub-image-failed = Không thể đọc hình ảnh: { $error }
app-hub-image-unread = Không thể đọc hình ảnh ({ $status })
app-hub-download-failed = Không thể tải tệp xuống ({ $status })
app-hub-download-failed-why = Không thể tải tệp xuống ({ $status }): { $why }
app-hub-save-cut = Không thể lưu toàn bộ tệp: { $error }
app-hub-save-not-placed = Không thể đặt tệp vào nơi cần lưu: { $error }
app-hub-no-temporary = Không thể tạo tệp tạm
app-hub-no-temporary-why = Không thể tạo tệp tạm: { $error }
app-hub-no-connection = Không thể kết nối với gasho-hub: { $error }
app-hub-component-refused = Không thể tải component xuống ({ $status })
app-hub-component-refused-why = Không thể tải component xuống ({ $status }): { $why }
app-hub-component-failed = Không thể tải component xuống: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Một bản cập nhật khác đang được thực hiện. Hãy chờ đến khi xong.
app-update-unreachable = Không thể kết nối với trang tải xuống: { $error }
app-update-status = Trang tải xuống trả về { $status }
app-update-answer-unread = Không thể đọc phản hồi từ trang tải xuống: { $error }
app-update-cut = Quá trình tải xuống bị gián đoạn: { $error }
app-update-no-folder = Không thể tạo thư mục cho bản cập nhật: { $error }
app-update-no-lock = Không thể lấy khóa (lock) để cập nhật: { $error }
app-update-not-written = Không thể lưu tệp đã tải xuống: { $error }
app-update-wrong-size = { $file } có kích thước { $came } B, nhưng trang tải xuống ghi { $told } B
app-update-wrong-sha256 = SHA-256 của { $file } không khớp với giá trị trên trang tải xuống
app-update-not-unpacked = Không thể giải nén { $file }: { $error }
app-update-bad-path = Tệp nén có liên kết hoặc đường dẫn trỏ ra ngoài: { $path }
app-update-without-app = { $file } không chứa ứng dụng này
app-update-no-program = Tệp nén không có chương trình nào chạy được
app-update-not-run = Không thể chạy phiên bản mới: { $error }
app-update-run-failed = Không thể chạy phiên bản mới ({ $status })
app-update-says-nothing = Phiên bản mới không cho biết đó là ứng dụng nào
app-update-says-unread = Không thể đọc phản hồi của phiên bản mới
app-update-other-app = Tệp nén chứa { $found }, không phải { $told }
app-update-not-started = Không thể khởi chạy tiến trình cập nhật: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Không thể kết nối với { $url }: { $error }
app-ws-cookie = Không thể đưa token đã lưu vào cookie
app-ws-no-wait = Không thể thiết lập việc chờ WebSocket: { $error }
app-ws-no-thread = Không thể khởi chạy luồng của WebSocket: { $error }
app-ws-handshake = Handshake đã quá thời gian chờ
app-ws-ping = gasho-hub không phản hồi ping
app-ws-closed = gasho-hub đã đóng kết nối
app-ws-closed-code = gasho-hub đã đóng kết nối ({ $code })
app-ws-closed-why = gasho-hub đã đóng kết nối ({ $code }: { $reason })
app-ws-cut = Đã mất kết nối với gasho-hub
app-ws-kind = Không thể chờ loại kết nối này
app-ws-address = Không tìm thấy địa chỉ của { $host }
app-ws-full = Không thể gửi vì gasho-hub không nhận tin nhắn
app-ws-too-large = Không thể gửi tin nhắn vì quá lớn

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Trang không có gashoHost
app-page-version = Phiên bản của gashoHost không khớp (trang: { $page }, ứng dụng này: { $app })
app-page-stopped = Ứng dụng đã dừng: { $error }
app-page-no-reason = Trang không cho biết lý do
app-page-no-answer = Trang không phản hồi
app-direct-registers-both = gasho-daemon trên máy này cũng được đăng ký cùng lúc; các đề mục và cài đặt được giữ nguyên.
app-direct-back = Dùng mà không đăng ký
app-direct-moved = gasho-daemon trên máy này đã được đăng ký với một máy chủ Gasho. Hãy đăng ký cả thiết bị này để tiếp tục từ chỗ đang dở.
app-direct-not-registered = Không thể đăng ký gasho-daemon trên máy này: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Ứng dụng Android không cung cấp host
