# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Bắt đầu phiên mới
clone-launch-note = Bắt đầu một phiên trên máy chủ làm việc. Bạn có thể nhập prompt từ Gasho.
clone-launch-note-claude = Khởi chạy { $command } trên máy chủ làm việc. Bạn có thể nhập prompt từ Gasho và cũng có thể dùng từ ứng dụng chính thức.
clone-launch-no-server = Không có máy chủ làm việc nào có thể bắt đầu phiên. Cần có một máy chủ làm việc đã kết nối và mở được terminal cho phiên (xem dòng về terminal trong gasho-daemon doctor).
clone-launch-server = Máy chủ làm việc
clone-launch-name = Tên (tùy chọn)
clone-launch-name-claude = Tên (tùy chọn, hiện ở ứng dụng chính thức)
clone-launch-name-by-codex = Để trống thì Codex tự đặt tên
clone-launch-name-by-message = Để trống thì lấy tin nhắn đầu tiên
clone-launch-name-example = Ví dụ: Nghiên cứu Bobert
clone-launch-agent = Agent
clone-launch-account-default = { $name } (mặc định)
clone-launch-other-folder = Nhập thư mục khác…
clone-launch-folder-example = /home/rg/repos/… (đường dẫn tuyệt đối)
clone-launch-folders-note = Danh sách gồm các thư mục Claude Code tin cậy và thư mục cha của chúng. Nếu Claude Code chưa tin cậy một thư mục, bạn sẽ được hỏi có tin cậy không trước khi bắt đầu phiên ở đó.
clone-launch-folders-note-old = Danh sách gồm các thư mục Claude Code đã tin cậy. Để dùng thư mục khác, hãy chạy claude ở đó một lần trong terminal và chọn tin cậy.
clone-launch-start = Bắt đầu
clone-launch-starting = Đang bắt đầu… (tối đa 30 giây)
clone-launch-started = Phiên đã bắt đầu.
clone-launch-open = Mở phiên

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Cập nhật gasho-daemon trên { $server } lên 0.10.0 trở lên để tạo thư mục và clone kho lưu trữ.
clone-launch-new-folder = Thư mục mới
clone-launch-from-github = Clone từ GitHub
clone-launch-new-folder-name = Tên thư mục sẽ tạo trong thư mục đã chọn
clone-launch-make = Tạo
clone-launch-making = Đang tạo…
clone-launch-made = Đã tạo và chọn thư mục
clone-launch-not-made = Không thể tạo thư mục.
clone-launch-repo = Kho lưu trữ (owner/name hoặc URL GitHub)
clone-launch-repo-example = Ví dụ: owner/repo
clone-launch-clone-name = Tên thư mục (tùy chọn; để trống sẽ dùng tên kho lưu trữ)
clone-launch-clone-name-empty = Hãy nhập tên thư mục để clone vào.
clone-launch-clone-note = Chạy { $command } bằng GitHub CLI trên { $server }. gh phải đang đăng nhập. Kho lưu trữ lớn sẽ mất vài phút.
clone-launch-clone = Clone
clone-launch-cloning = Đang clone…
clone-launch-cloned = Đã clone { $repo }
clone-launch-pick-made = Dùng thư mục này

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code chưa tin cậy thư mục này
clone-trust-note = Nếu bạn tin cậy thư mục này, Claude Code có thể đọc và ghi các tệp trong đó và chạy lệnh. Các cài đặt trong thư mục cũng được áp dụng (như quyền và hook trong .claude/settings.json). Chỉ tin cậy những gì do bạn tạo và những kho lưu trữ bạn biết rõ. Claude Code sẽ ghi nhớ lựa chọn và không hỏi lại.
clone-trust-warnings = Cảnh báo từ Claude Code
clone-trust-mcp = Nếu .mcp.json của thư mục có máy chủ MCP, Gasho sẽ không bật chúng (phiên bắt đầu với các máy chủ đó ở trạng thái tắt).
clone-trust-start = Tin cậy và bắt đầu

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Hãy nhập tên thư mục.
clone-folder-name-spaces = Tên thư mục không được bắt đầu hay kết thúc bằng dấu cách.
clone-folder-name-reserved = Không thể dùng tên này.
clone-folder-name-slash = Không thể dùng / trong tên thư mục.
clone-folder-name-control = Không thể dùng ký tự xuống dòng hay ký tự điều khiển trong tên thư mục.
clone-folder-name-dash = Tên không được bắt đầu bằng “-”.
clone-folder-name-long = Tên thư mục quá dài.
clone-repo-empty = Hãy nhập kho lưu trữ cần clone.
clone-repo-long = Tên hoặc URL của kho lưu trữ quá dài.
clone-repo-form = Hãy nhập kho lưu trữ theo dạng “owner/name” hoặc URL GitHub của kho lưu trữ.
clone-parent-empty = Hãy nhập thư mục để clone vào.
clone-parent-not-absolute = Hãy nhập đường dẫn tuyệt đối của thư mục để clone vào.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Kho lưu trữ cần clone (owner/name hoặc URL)
clone-search-place = Tìm thư mục hoặc nhập đường dẫn từ /
clone-search-name = Tên thư mục
clone-step-repo = Kho lưu trữ
clone-step-place = Vị trí
clone-step-name = Tên
clone-step-clone = Clone
clone-status-cloning = Đang clone
clone-status-registering = Đang thêm vào thanh bên
clone-status-done = Xong
clone-status-not-registered = Không thể thêm

## Its list where no working server can clone

clone-no-server = Không có máy chủ làm việc nào có thể clone
clone-no-server-note = Cần có một máy chủ làm việc đã kết nối, với gasho-daemon 0.10.0 trở lên.
clone-servers = Máy chủ làm việc
clone-server-old = gasho-daemon cũ hơn 0.10.0

## Its list of the repositories

clone-repos-mine = Kho lưu trữ GitHub của bạn
clone-repos-loading = Đang tải
clone-repos-matching = Kho lưu trữ khớp
clone-repos-no-match = Không có kho lưu trữ nào khớp. Nhập owner/name hoặc URL để clone trực tiếp.
clone-repos-failed = Không thể lấy danh sách kho lưu trữ của bạn
clone-repos-failed-hint = Nhập owner/name hoặc URL để clone trực tiếp.
clone-repo-typed = Clone đúng như bạn đã nhập

## Its list of the folders to clone into

clone-place-typed = Thư mục bạn đã nhập
clone-place-repos = Có { $count } kho lưu trữ bạn đã thêm
clone-place-holder = Có { $count } thư mục tin cậy
clone-place-trusted = Được Claude Code tin cậy
clone-place-no-match = Không có thư mục nào khớp. Nhập đường dẫn bắt đầu bằng / để clone vào thư mục đó.
clone-place-server-offline = Đang ngoại tuyến nên chưa thể clone
clone-place-server-old = Chưa thể clone: gasho-daemon cũ hơn 0.10.0

## Its folder's name

clone-name-at = Clone vào
clone-name-does = Clone { $repo } vào { $server }
clone-name-taken = Thư mục này đã tồn tại. Hãy dùng tên khác.
clone-name-server-offline = Hiện không thể clone trên { $server } vì máy chủ đang ngoại tuyến. Hãy chọn vị trí khác.
clone-name-server-old = Hiện không thể clone trên { $server } vì gasho-daemon ở đó cũ hơn 0.10.0. Hãy chọn vị trí khác.

## The clone as it goes, and how it ended

clone-stage-register = Thêm vào thanh bên
clone-stage-wait = Kho lưu trữ lớn có thể mất đến 10 phút. Bạn không thể đóng cửa sổ này cho đến khi xong.
clone-done-start = Bắt đầu phiên ở đây
clone-failed = Không thể clone
clone-failed-unknown = Không thể clone.
clone-failed-again = Chọn kho lưu trữ khác
clone-not-registered = Đã clone nhưng không thể thêm
clone-not-registered-unknown = Không rõ lý do.
clone-not-registered-again = Thử thêm lại

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Không rõ đã clone được hay chưa
clone-lost-cloning-hub = Đã mất kết nối với máy chủ Gasho trong khi clone. Việc clone có thể vẫn đang chạy trên máy chủ làm việc.
clone-lost-cloning-server = Máy chủ làm việc đã mất kết nối với máy chủ Gasho trong khi clone. Việc clone có thể vẫn đang chạy ở đó.
clone-lost-cloning-hint = Khi clone xong, thư mục này sẽ xuất hiện. { $register }
clone-lost-cloning-server-hint = Khi clone xong, thư mục này sẽ xuất hiện. Hãy chờ đến khi máy chủ làm việc kết nối lại. { $register }
clone-lost-registering = Đã clone nhưng không rõ đã thêm được hay chưa
clone-lost-registering-hub = Đã mất kết nối với máy chủ Gasho trong khi thêm.
clone-lost-registering-server = Máy chủ làm việc đã mất kết nối với máy chủ Gasho trong khi thêm.
clone-lost-registering-hint = Không thấy trong danh sách của thanh bên? { $register }
clone-lost-registering-server-hint = Vẫn không thấy trong danh sách của thanh bên sau khi máy chủ làm việc kết nối lại? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Đã tạo thư mục: { $path }
clone-left-folder-not-made = Không thể tạo thư mục: { $why }
clone-left-cloned = Đã clone vào { $path }
clone-left-not-cloned = Không thể clone: { $why }
clone-left-needs-trust = Claude Code đang hỏi bạn có tin cậy thư mục này không. Hãy bắt đầu lại phiên để trả lời.

## The panel that adds a repository, beside the worktrees' title

clone-add = Thêm kho lưu trữ
clone-add-search = Tìm, hoặc nhập đường dẫn bắt đầu bằng /
clone-add-from-github = Clone từ GitHub…
clone-add-offered = Kho lưu trữ có thể thêm
clone-add-typed = Thư mục bạn đã nhập
clone-add-unreadable = Kho lưu trữ không đọc được
clone-add-unregister = Gỡ
clone-add-done = Đã thêm
clone-add-start = Bắt đầu phiên
clone-add-registered = Đã thêm trước đó
clone-add-failed = Không thể thêm.
clone-add-refused = Thêm { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Không có máy chủ làm việc nào.
clone-add-none-connected = Chưa có máy chủ làm việc nào được kết nối.
clone-add-server-offline = { $server } đang ngoại tuyến. Bạn có thể thêm kho lưu trữ khi máy chủ kết nối lại.
clone-add-server-old = gasho-daemon trên { $server } quá cũ để thêm kho lưu trữ. Hãy cập nhật gasho-daemon.
clone-add-offers-old = gasho-daemon trên { $server } quá cũ để gợi ý kho lưu trữ. Hãy cập nhật gasho-daemon để xem gợi ý.
clone-add-no-match =
    Không có kho lưu trữ nào khớp.
    Nhập đường dẫn bắt đầu bằng / để thêm thư mục không có trong danh sách.
clone-add-none-trusted =
    Không có kho lưu trữ Git nào trong các thư mục Claude Code tin cậy.
    Nhập đường dẫn bắt đầu bằng / để thêm thư mục khác.
clone-add-all-registered =
    Tất cả kho lưu trữ tìm thấy đều đã được thêm.
    Nhập đường dẫn bắt đầu bằng / để thêm thư mục khác.

## The sidebar's list while it is empty

clone-add-none-yet = Chưa có kho lưu trữ nào.
clone-add-none-shown = Không có kho lưu trữ nào để hiển thị.
