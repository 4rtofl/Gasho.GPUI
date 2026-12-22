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
app-notification-open = Mở

## Before the connection (src/ui/auth.rs)

app-connecting = Đang kết nối với gasho-hub…
app-connect-failed = Không thể kết nối với gasho-hub
app-connect-failed-note = Hãy kiểm tra URL của máy chủ rồi kết nối lại.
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

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Trang chủ
app-worktree-not-listed = Worktree này không có trong thanh bên.
app-worktree-empty = Worktree này chưa có phiên nào. Hãy bắt đầu một phiên bằng nút + ở bên phải các tab, hoặc mở lại một cuộc trò chuyện trước đây từ lịch sử ở bên trái.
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

app-new-name = Tên mới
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
app-no-server-launches = Không có máy chủ làm việc nào có thể bắt đầu phiên.
app-folder-missing = Hãy nhập thư mục.
app-launched = Đã bắt đầu
app-launched-warning = Đã bắt đầu ({ $warning })
app-launch-failed = Không thể bắt đầu
app-launch-failed-why = Không thể bắt đầu: { $error }
app-not-launched = Không thể bắt đầu.
app-not-launched-in = Phiên mới trong “{ $worktree }”: { $why }
app-unknown-reason = không rõ lý do
app-register-folder-in-panel = Bạn có thể thêm thư mục này từ “Thêm kho lưu trữ” trong thanh bên.
app-register-folder-in-menu = Bạn có thể thêm thư mục này từ “Thêm hoặc gỡ kho lưu trữ…” trong menu lọc.

## The open session (src/ui/mod.rs)

app-result-lost = Mất kết nối trước khi nhận được kết quả. Nếu chưa gửi được, hãy gửi lại.
app-refused = gasho-hub không chấp nhận: { $error }
app-send-failed = Không thể gửi
app-send-failed-why = Không thể gửi: { $error }
app-not-sent = Không thể gửi.
app-sent-unknown = Đã mất kết nối với máy chủ Gasho nên có thể prompt của bạn chưa được gửi. Prompt đến khi Claude đang làm việc sẽ xuất hiện trong cuộc trò chuyện sau khi xong việc. Nếu không thấy, hãy đưa prompt lại vào ô nhập và gửi lại.
app-sent-unknown-unread = Đã mất kết nối với máy chủ Gasho nên có thể prompt của bạn chưa được gửi. Prompt đến khi Claude đang làm việc sẽ xuất hiện trong cuộc trò chuyện sau khi xong việc. Hãy cuộn lên để tải phần trò chuyện diễn ra trong lúc mất kết nối. Nếu ở đó cũng không thấy, hãy đưa prompt lại vào ô nhập và gửi lại.
app-hub-connection-lost = Đã mất kết nối với gasho-hub.
app-resume-unknown = Đã mất kết nối nên có thể phiên chưa được tiếp tục.
app-stopped = Đã ngắt
app-stop-failed = Không thể ngắt
app-task-not-stopped = Không thể dừng.
app-task-stop-failed = Không thể dừng
app-not-answered = Không thể gửi câu trả lời.
app-cancel-failed = Không thể hủy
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
app-history-read-failed = Không thể tải lịch sử. { $error }
app-history-resume-failed = Không thể tiếp tục. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Không thể đăng xuất: { $error }
app-not-marked-read = Không thể đánh dấu là đã đọc: { $error }
app-worktree-not-moved = Không thể chuyển “{ $worktree }” ({ $reason }).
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

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Đăng ký của thiết bị này không còn hiệu lực. Hãy đăng ký lại.
app-hub-too-old = gasho-hub này quá cũ. Giao thức của gasho-hub là { $protocol }, còn ứng dụng này hỗ trợ { $from }–{ $to }.
app-hub-too-new = Ứng dụng GPUI này quá cũ. Giao thức của gasho-hub là { $protocol }, còn ứng dụng này hỗ trợ { $from }–{ $to }.
app-hub-url = URL phải bắt đầu bằng http:// hoặc https://: { $url }
app-hub-not-there = { $url } không phản hồi như một gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, nơi { $url } trỏ đến, không phản hồi như một gasho-hub ({ $why })
app-hub-no-answer = Không thể kết nối: { $error }
app-hub-unreachable = Không thể kết nối với gasho-hub: { $error }
app-hub-status = { $what } trả về { $status }
app-hub-status-why = gasho-hub trả về { $status }: { $why }
app-hub-odd-answer = Phản hồi từ { $path } không đúng dạng của gasho-hub
app-hub-not-ok = { $path } trả về ok: false
app-hub-path-unread = Không thể đọc { $path }: { $error }
app-hub-not-json = Phản hồi từ { $path } không phải là JSON có { "{" }"hub"{ "}" }
app-hub-not-url = hub trong { $path } không phải là URL: { $value }
app-hub-no-cookie = Phản hồi của gasho-hub không có cookie gasho_device
app-hub-answer-unread = Không thể đọc phản hồi: { $error }
app-hub-file-unread = Không thể đọc tệp ({ $status })
app-hub-file-unread-why = Không thể đọc tệp ({ $status }): { $why }
app-hub-file-cut = Không thể đọc toàn bộ tệp: { $error }
app-hub-file-too-large = Tệp quá lớn (giới hạn: { $limit } MiB)
app-hub-image-failed = Không thể đọc hình ảnh: { $error }
app-hub-image-unread = Không thể đọc hình ảnh ({ $status })
app-hub-download-failed = Không thể tải tệp xuống ({ $status })
app-hub-download-failed-why = Không thể tải tệp xuống ({ $status }): { $why }
app-hub-save-cut = Không thể lưu toàn bộ tệp: { $error }
app-hub-save-not-placed = Không thể đặt tệp vào nơi cần lưu: { $error }
app-hub-no-temporary = Không thể tạo tệp tạm
app-hub-no-temporary-why = Không thể tạo tệp tạm: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Không thể kết nối với { $url }: { $error }
app-ws-cookie = Không thể đưa token đã lưu vào cookie
app-ws-no-wait = Không thể thiết lập việc chờ WebSocket: { $error }
app-ws-no-thread = Không thể khởi chạy luồng của WebSocket: { $error }
app-ws-over = Kết nối với gasho-hub đã đóng
app-ws-handshake = Handshake đã quá thời gian chờ
app-ws-ping = gasho-hub không phản hồi ping
app-ws-closed = gasho-hub đã đóng kết nối
app-ws-closed-code = gasho-hub đã đóng kết nối ({ $code })
app-ws-closed-why = gasho-hub đã đóng kết nối ({ $code }: { $reason })
app-ws-kind = Không thể chờ loại kết nối này
app-ws-address = Không tìm thấy địa chỉ của { $host }
