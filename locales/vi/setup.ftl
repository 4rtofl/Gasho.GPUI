# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Bắt đầu
setup-method = Cách thiết lập
setup-method-note = Bạn có thể thiết lập máy chủ bất cứ lúc nào.
setup-quick = Thiết lập nhanh
setup-quick-note-mac = Thiết lập Gasho trên máy Mac này.
setup-quick-note-pc = Thiết lập Gasho trên máy PC này.
setup-servers = Thiết lập máy chủ
setup-servers-note = Kết nối với máy chủ qua SSH và thiết lập Gasho trên đó.
setup-have-server = Đã có máy chủ Gasho?
setup-daemon-stopped = Daemon không chạy
setup-daemon-not-ready = Không thể chuẩn bị Daemon.
setup-back = Quay lại thiết lập

## The machines

setup-step-machines = Máy
setup-step-software = Phần mềm hỗ trợ
setup-machines-title = Máy để chạy agent
setup-machines-note = Thêm các máy làm không gian làm việc cho agent qua SSH.
setup-machines-none = Không tìm thấy máy nào từng kết nối.
setup-machine-add = Thêm máy
setup-os-unknown = Không rõ hệ điều hành
setup-connecting = Đang kết nối
setup-ssh-unreachable = Không thể kết nối với { $host }. Hãy kiểm tra địa chỉ và xem máy chủ SSH có đang chạy không.
setup-next = Tiếp theo

## Adding a machine

setup-add-title = Thêm máy
setup-add-name = Tên hiển thị
setup-add-host = Tên host
setup-add-more = Cài đặt nâng cao
setup-add-port = Cổng (tùy chọn)
setup-add = Thêm
setup-add-required = Hãy nhập tên hiển thị và tên host.
setup-port-invalid = Hãy nhập số cổng từ 1 đến 65535.
setup-add-already = { $host } đã được thêm.

## Editing how a machine is connected to

setup-edit = Sửa thông tin kết nối
setup-edit-user = Tên người dùng
setup-edit-address = Địa chỉ máy
setup-edit-port = Cổng
setup-edit-rejoins = Sau khi lưu, kết nối sẽ được tạo lại với thông tin mới.
setup-edit-required = Hãy nhập tên người dùng và địa chỉ máy.
setup-edit-listed = { $host } đã có trong danh sách.

## Connecting to a machine

setup-connect-title = Kết nối với máy
setup-ssh-going = Đang kết nối qua SSH…
setup-trust = Đây là lần đầu kết nối với máy này. Hãy kiểm tra fingerprint. Tiếp tục kết nối?
setup-trust-yes = Có
setup-trust-no = Không
setup-checking = Đang kiểm tra
setup-print-write = Nhập fingerprint
setup-print-label = Fingerprint xem được trên máy
setup-print-match = Đối chiếu và kết nối
setup-print-required = Hãy nhập fingerprint.
setup-print-differs = Fingerprint không khớp.
setup-password = Mật khẩu
setup-connect = Kết nối
setup-password-required = Hãy nhập mật khẩu.
setup-password-wrong = Mật khẩu không đúng. Hãy nhập lại.
setup-refused = Không thể kết nối bằng khóa SSH, và máy không cho phép xác thực bằng mật khẩu.
setup-refused-mac = Hãy đăng ký khóa công khai của máy Mac này trên máy đó rồi kết nối lại.
setup-refused-pc = Hãy đăng ký khóa công khai của PC này trên máy đó rồi kết nối lại.

## What is to be installed, before it is

setup-confirm-title = Xác nhận cài
setup-confirm-daemon = Máy sẽ cài Daemon
setup-confirm-daemon-note = Daemon là ứng dụng chạy thường trực để Gasho điều khiển agent.
setup-confirm-windows = Không thể cài Daemon trên máy Windows qua SSH.
setup-relay = Máy chủ chuyển tiếp
setup-relay-note = Gasho cần một máy chủ chuyển tiếp để kết nối các Daemon với nhau.
setup-relay-windows = Trên máy Windows, bạn tự cài máy chủ chuyển tiếp. Hãy mở tệp này trên máy đã chọn. Để các máy khác kết nối được, hãy cho phép cổng TCP 7742 trong Tường lửa Windows của máy đó.
setup-relay-windows-off = Máy chủ chuyển tiếp không chạy trên { $machine }. Hãy mở tệp đã tải xuống trên máy đó rồi thử lại.
setup-relay-best = Đề xuất
setup-relay-find = Tìm máy
setup-relay-none = Không tìm thấy máy nào.
setup-install = Cài
setup-terminal-run = Hãy chạy lệnh sau trong terminal trên { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Cài phần mềm hỗ trợ
setup-software-none = Cần ít nhất một trong các công cụ Claude Code, Codex, Antigravity và Qwen Code.
setup-install-all = Cài trên tất cả
setup-login = Đăng nhập
setup-git-set = Thiết lập
setup-choose-machine = Chọn máy cho { $product }
setup-do-install = Cài trên { $machine }
setup-do-login = Đăng nhập trên { $machine }
setup-do-git = Thiết lập trên { $machine }
setup-waiting = Đang chờ
setup-installing = Đang cài
setup-failed = Thất bại
setup-logged-in = Đã đăng nhập
setup-git-done = Đã thiết lập
setup-optional = Tùy chọn
setup-left = Còn { $count } máy
setup-installing-on = Đang cài trên { $machines }
setup-core-installing = Đang cài máy chủ chuyển tiếp và Daemon
setup-not-installed = Không thể cài trên { $machine }: { $product }
setup-relay-unreachable = Không thể kết nối với { $host }. Hãy kiểm tra địa chỉ và xem máy chủ chuyển tiếp có đang chạy không.
setup-relay-shut-out = Máy chủ chuyển tiếp tại { $host } không nhận kết nối từ Tailscale. Hãy thêm GASHO_ALLOW_NETS=lan,tailscale vào ~/.config/gasho/hub.env trên máy đó, rồi khởi động lại gasho-hub.
setup-relay-another = { $server } không phải máy chủ chuyển tiếp đã chọn. Hãy kiểm tra địa chỉ.
setup-daemon-left = Không thể hủy đăng ký Daemon trên { $machine }. Hãy dừng Daemon trong terminal trên máy đó.
setup-open = Mở Gasho
setup-quick-title-mac = Gasho trên máy Mac này
setup-quick-title-pc = Gasho trên máy PC này
setup-quick-installing-mac = Đang cài trên máy Mac này
setup-quick-installing-pc = Đang cài trên máy PC này
setup-quick-agent = Cài agent
setup-quick-failed = Không thể cài { $count } mục

## The terms agreed to before a product is installed

setup-terms-title = Cài { $product }
setup-terms-note = Khi cài, bạn đồng ý với các điều khoản sau.
setup-terms-on = Cài trên: { $machines }
setup-terms-use = Điều khoản sử dụng
setup-terms-commercial = Điều khoản thương mại
setup-terms-consumer = Điều khoản cho người tiêu dùng
setup-terms-open = Mở { $terms } ({ $maker })
setup-agree = Đồng ý và cài

## Logging in, and Git

setup-login-title = Đăng nhập vào { $product } trên { $machine }
setup-quick-login = Đăng nhập vào { $product }
setup-login-next = Tiếp theo, đăng nhập trên { $machines }.
setup-git-title = Thiết lập Git
setup-git-note = Tên và địa chỉ email này được ghi lại trong các commit.
setup-git-on = Máy: { $machines }
setup-git-name = Tên
setup-git-email = Địa chỉ email
setup-git-required = Hãy nhập tên và địa chỉ email.
setup-git-email-invalid = Hãy kiểm tra định dạng địa chỉ email.

## The server the person has already

setup-hub-title = Kết nối với máy chủ chuyển tiếp
setup-hub-address = Địa chỉ máy chủ chuyển tiếp
setup-hub-required = Hãy nhập địa chỉ máy chủ chuyển tiếp.
setup-hub-invalid = Hãy kiểm tra định dạng địa chỉ.
