# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Tài khoản
accounts-note = Các tài khoản trên từng máy chủ làm việc: Claude Code, Codex, Antigravity và kết nối API.
accounts-note-two-agents = Các tài khoản Claude Code và Codex trên từng máy chủ làm việc.
accounts-no-machines = Chưa có máy chủ làm việc nào.
accounts-awaiting-machines = Đang chờ danh sách máy chủ làm việc…
accounts-no-agents = Không tìm thấy Claude Code hay Codex.
accounts-agents-untold = gasho-daemon này không cho biết trạng thái của các agent.
accounts-daemon-too-old = gasho-daemon này không hỗ trợ đăng nhập hay chuyển tài khoản trên màn hình này. Hãy cập nhật để dùng.
accounts-log-in-by-command = Để đăng nhập, hãy chạy lệnh này trên máy chủ làm việc.
accounts-none = Không có tài khoản nào.
accounts-none-add = Không có tài khoản nào. Hãy thêm bằng nút +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Kết nối API
accounts-how-claude = Đăng nhập bằng trình duyệt rồi dán mã
accounts-how-codex = Nhập mã thiết bị trong trình duyệt
accounts-how-antigravity = Đăng nhập bằng Google rồi dán mã
accounts-how-api = Đăng ký URL, mô hình và khóa API

## An account

accounts-home = Tài khoản đăng nhập sẵn trên máy này
accounts-no-address = Tài khoản không rõ địa chỉ
accounts-this-one = tài khoản này
accounts-state-ready = Sẵn sàng sử dụng
accounts-state-logged-out = Chưa đăng nhập
accounts-state-unchecked = Không thể kiểm tra trạng thái
accounts-state-unknown = Không rõ trạng thái
accounts-no-limits = Không phải gói Claude.ai nên không có giới hạn
accounts-reading-usage = Đang tải mức sử dụng…

## The buttons of the list

accounts-add = Thêm tài khoản
accounts-log-in = Đăng nhập
accounts-log-out = Đăng xuất
accounts-make-default = Đặt mặc định

## What is asked before it is done

accounts-ask-switch = Có { $count } lượt Codex đang chạy. Khi chuyển, Codex sẽ khởi động lại và các lượt đó sẽ dừng. Vẫn chuyển?
accounts-ask-log-out = Đăng xuất khỏi { $name }?
accounts-ask-log-out-default = Đăng xuất khỏi { $name }? Đây là tài khoản mặc định, nên mặc định sẽ trở về tài khoản đăng nhập sẵn trên máy này.
accounts-ask-log-out-of = Đăng xuất khỏi { $name } ({ $provider })?
accounts-ask-log-out-in-use = Các phiên dưới đây đang dùng { $name }. Nếu bạn đăng xuất, chúng không thể tiếp tục với tài khoản này. Vẫn đăng xuất?
accounts-ask-remove-api = Gỡ kết nối API “{ $name }”? Khóa cũng sẽ bị xóa khỏi máy này.
accounts-ask-remove-api-in-use = Các phiên dưới đây đang dùng kết nối API “{ $name }”. Nếu bạn gỡ, chúng không thể tiếp tục với kết nối này. Vẫn gỡ?
accounts-switch-now = Dừng và chuyển
accounts-log-out-now = Đăng xuất
accounts-remove-now = Gỡ

## What was done, under the accounts

accounts-logged-in = Đã đăng nhập.
accounts-logged-out = Đã đăng xuất khỏi { $name }.
accounts-removed = Đã gỡ { $name }.
accounts-added = Đã thêm { $name }.
accounts-cvp-on = Đã bật CVP cho { $name }. Các phiên Opus, Sonnet và Mythos của tài khoản này sẽ hiện “CVP” bên cạnh tên mô hình.
accounts-cvp-off = Đã tắt CVP cho { $name }.
accounts-switched = Đã chuyển sang { $name }. Các phiên mới sẽ dùng tài khoản này.
accounts-switched-stopped = Đã chuyển sang { $name }. { $count } lượt Codex đã bị dừng.
accounts-default-set = { $name } hiện là mặc định của { $provider }. Các phiên mới sẽ dùng tài khoản này.
accounts-default-set-stopped = { $name } hiện là mặc định của { $provider }. { $count } lượt Codex đã bị dừng.
accounts-failed = Không thực hiện được.

## A login under way

accounts-open-login-page = Mở trang đăng nhập
accounts-copy-url = Sao chép URL
accounts-login-page = 1. Mở trang đăng nhập và đăng nhập.
accounts-login-enter-code = 2. Nhập mã này trên trang đó.
accounts-login-paste-code = 2. Dán mã mà trang hiển thị sau khi bạn đăng nhập.
accounts-code = Mã
accounts-send-code = Gửi
accounts-login-waiting = Đang chờ đăng nhập hoàn tất…
accounts-cancel-login = Hủy

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Thêm tài khoản { $provider }
accounts-add-api-title = Đăng ký kết nối API
accounts-add-saved-on = Sẽ được lưu trên { $machine }
accounts-add-done = Đã thêm { $detail }
accounts-step-page = Mở trang đăng nhập và đăng nhập
accounts-step-google = Đăng nhập bằng tài khoản Google
accounts-step-enter-code = Nhập mã này trên trang đó
accounts-step-paste-code = Dán mã mà trang hiển thị sau khi bạn đăng nhập
accounts-step-paste-code-google = Dán mã ủy quyền mà trang hiển thị
accounts-step-wait = Chờ đăng nhập hoàn tất
accounts-login-starting = Đang bắt đầu đăng nhập…
accounts-login-again = Bắt đầu lại
accounts-login-not-started = Không thể bắt đầu đăng nhập.
accounts-code-refused = Mã không hợp lệ.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL của API tương thích với Anthropic
accounts-api-model = Tên mô hình
accounts-api-context = Ngữ cảnh (tùy chọn)
accounts-api-key = Khóa API
accounts-api-key-note = Chỉ lưu trên máy chủ làm việc này. Máy chủ Gasho không giữ lại khóa.
accounts-api-key-show = Hiện khóa
accounts-api-key-hide = Ẩn khóa
accounts-api-name-wrong = Tên phải có 1–{ $max } ký tự và không chứa ký tự điều khiển.
accounts-api-model-wrong = Tên mô hình phải có 1–{ $max } ký tự và không chứa ký tự điều khiển.
accounts-api-context-wrong = Ngữ cảnh phải từ 1 đến { $max } token.
accounts-api-key-wrong = Khóa API phải là một dòng dài 1–{ $max } byte, không chứa dấu cách hay ký tự điều khiển.
accounts-api-url-wrong = URL không hợp lệ.
accounts-api-url-scheme = URL phải bắt đầu bằng https:// hoặc http://.
accounts-api-url-login = URL không được chứa tên người dùng hay mật khẩu.
accounts-api-url-far = URL http chỉ dùng được cho máy này, địa chỉ riêng hoặc địa chỉ Tailscale. Với các trường hợp khác, hãy dùng https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Chuyển tài khoản
accounts-switch-about = Tạm dừng phiên này và tiếp tục chính cuộc trò chuyện đó bằng tài khoản bạn chọn. Bộ nhớ đệm prompt sẽ bị mất nên phản hồi tiếp theo sẽ lâu hơn và mức sử dụng cũng cao hơn.
accounts-switch-about-paused = Phiên này đang tạm dừng. Lần tới khi tiếp tục, phiên sẽ dùng tài khoản bạn chọn.
accounts-switch-current = Tài khoản hiện tại: { $name }
accounts-switch-run = Chuyển
accounts-switch-running = Đang chuyển…
accounts-switch-failed = Không thể chuyển tài khoản.
accounts-switch-not-claude = Chỉ phiên Claude Code mới chuyển được tài khoản.
accounts-switch-api-stays = Cuộc trò chuyện dùng kết nối API không thể chuyển sang tài khoản khác (để nội dung không bị gửi đến một dịch vụ khác).
accounts-switch-in-turn = Không thể chuyển tài khoản khi đang trong một lượt. Hãy chuyển khi phiên đã sẵn sàng nhận prompt.
accounts-switch-input-waits = Có prompt đang chờ đến lượt gửi. Hãy chuyển sau khi prompt được gửi và phiên đã sẵn sàng nhận prompt.
accounts-switch-background = Có việc đang chạy trong nền. Hãy chuyển sau khi việc đó xong hoặc bạn đã dừng nó.
accounts-switch-no-target = Không có tài khoản nào để chuyển sang. Hãy đăng nhập trong màn hình “Tài khoản”.
