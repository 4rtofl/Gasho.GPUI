# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Tác vụ tự động
reactions-automations-list = Tất cả tác vụ tự động
reactions-automations-none = Chưa có tác vụ tự động nào. Để tạo, hãy yêu cầu trong một phiên, chẳng hạn “Khi có PR được review, hãy chạy /auto-review-triage”.
reactions-with-chrome = Có Chrome
reactions-with-chrome-tip = Các phiên được khởi chạy sẽ có Claude in Chrome
reactions-draft = Bản nháp (chưa quyết định làm gì và khi nào)
reactions-conditions = Điều kiện: { $conditions }
reactions-folder-undecided = Chưa quyết định
reactions-prompt = Prompt
reactions-working-server = Chạy trên
reactions-last-run = Lần cuối
reactions-never-ran = Chưa có

## The list of the Reactions

reactions-new = Reaction mới
reactions-group-draft = Bản nháp
reactions-group-enabled = Đang bật
reactions-group-paused = Đã tạm dừng
reactions-enabled = Đang bật
reactions-paused = Đã tạm dừng
reactions-none-yet = Chưa có Reaction nào
reactions-none-yet-how = Chọn emoji và tên để tạo Reaction, rồi quyết định Reaction sẽ làm gì và khi nào trong cuộc trò chuyện của nó.
reactions-older-daemon = gasho-daemon trên { $names } đã cũ nên các tác vụ tự động ở đó không hiện ở đây. Hãy cập nhật để xem chúng dưới dạng Reaction.

## A Reaction and its conversation

reactions-not-found = Không tìm thấy Reaction này. Reaction đã bị xóa, hoặc máy chủ làm việc của nó đang ngoại tuyến.
reactions-chat-preparing = Đang chuẩn bị cuộc trò chuyện…
reactions-chat-failed = Không thể chuẩn bị cuộc trò chuyện.
reactions-offline = { $server } đang ngoại tuyến. Bạn có thể trò chuyện tiếp khi máy chủ kết nối lại.
reactions-intro-draft = Hãy quyết định trong cuộc trò chuyện này Reaction sẽ làm gì và khi nào. Ví dụ, hãy viết “Khi có review yêu cầu thay đổi trên một PR trong 4rtofl/Gasho.Epic, hãy chạy /auto-review-triage trong worktree của PR đó”.
reactions-intro = Trong cuộc trò chuyện này, bạn có thể đổi sự kiện, điều kiện và prompt, hoặc tạm dừng Reaction. Kết quả mỗi lần chạy sẽ được đăng ở đây.
reactions-pause = Tạm dừng
reactions-resume = Tiếp tục
reactions-resume-undecided = Bạn có thể bật khi đã quyết định Reaction làm gì và khi nào
reactions-run-now = Chạy ngay
reactions-run-undecided = Bạn có thể chạy khi đã quyết định Reaction làm gì và khi nào
reactions-run-needs-pr = Reaction này chạy trong worktree của nhánh PR, nên không thể chạy ngay khi chưa có PR
reactions-run-needs-session = Reaction này chạy trong thư mục của phiên đã dừng, nên không thể chạy ngay khi chưa có phiên nào như vậy
reactions-edit = Đổi tên và emoji
reactions-delete-note = Cuộc trò chuyện cũng sẽ bị xóa.

## Its dialog

reactions-new-note = Chọn emoji và tên hiển thị trong thanh bên và danh sách. Sau khi tạo, bạn sẽ quyết định Reaction làm gì và khi nào trong cuộc trò chuyện của nó.
reactions-edit-note = Đổi emoji và tên hiển thị trong thanh bên và danh sách.
reactions-emoji = Emoji làm biểu tượng
reactions-no-emoji = Không có emoji (chữ cái đầu của tên)
reactions-create = Tạo
reactions-creating = Đang tạo…
reactions-name-empty = Hãy nhập tên.
reactions-name-long = Tên chỉ được dài tối đa { $max } ký tự.
reactions-name-taken = Máy chủ làm việc này đã có một Reaction trùng tên.
reactions-not-created = Không thể tạo.
reactions-not-run = Không thể chạy.

## What starts it (src/automation.rs)

reactions-when-review = Khi một PR trong { $repo } được review
reactions-when-checks = Khi CI kết thúc trên một PR trong { $repo }
reactions-when-comment-issue = Khi một issue trong { $repo } có bình luận
reactions-when-comment-pr = Khi một PR trong { $repo } có bình luận
reactions-when-comment = Khi một issue hoặc PR trong { $repo } có bình luận
reactions-when-review-request = Khi có yêu cầu review trên một PR trong { $repo }
reactions-when-days = { $days } hằng tuần lúc { $time }
reactions-when-every-day = Hằng ngày lúc { $time }
reactions-when-stopped-question = Khi một phiên dừng vì có câu hỏi
reactions-when-stopped-ended = Khi một phiên kết thúc lượt
reactions-when-stopped-either = Khi một phiên dừng vì có câu hỏi hoặc kết thúc lượt
reactions-when-stopped = Khi một phiên dừng
reactions-when-unknown = Điều kiện kích hoạt mà phiên bản Gasho này không đọc được
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Worktree của nhánh PR
reactions-folder-of-stopped = Thư mục của phiên đã dừng

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = review của { $author }
reactions-if-approved = đã phê duyệt
reactions-if-changes-requested = yêu cầu thay đổi
reactions-if-commented = đã bình luận
reactions-if-verdict = kết luận là { $state }
reactions-if-body = nội dung có “{ $body }”
reactions-if-success = CI thành công
reactions-if-failure = CI thất bại
reactions-if-result = kết quả là { $state }
reactions-if-comment-by = bình luận của { $author }
reactions-requested-of = yêu cầu { $reviewer } review
reactions-requested-of-me = yêu cầu bạn review
reactions-pr-of = PR của { $author }
reactions-if-session-in = phiên trong { $folder }
reactions-if-question = câu hỏi có “{ $body }”
reactions-if-last-reply = phản hồi cuối cùng có “{ $body }”
reactions-if-question-or-reply = câu hỏi hoặc phản hồi cuối cùng có “{ $body }”

## The event that ran it

reactions-event-review = Review
reactions-event-checks = CI kết thúc
reactions-event-comment = Bình luận
reactions-event-review-request = Yêu cầu review
reactions-event-question = Câu hỏi của phiên
reactions-event-turn-ended = Lượt kết thúc
reactions-event-stopped = Phiên đã dừng
reactions-event-schedule = Theo lịch: { $time }
reactions-event-manual = Chạy thủ công
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = đã phê duyệt
reactions-verdict-changes-requested = yêu cầu thay đổi
reactions-verdict-commented = đã bình luận
reactions-result-success = thành công
reactions-result-failure = thất bại

## What came of a run

reactions-skipped-no-worktree = Đã bỏ qua vì không có worktree
reactions-skipped-daily-limit = Đã bỏ qua vì đạt giới hạn trong ngày
reactions-not-started = Không thể bắt đầu
reactions-running = Đang chạy
reactions-no-reply = Không có nội dung phản hồi
reactions-open-session = Mở phiên
reactions-session-ended = Phiên đã kết thúc

## The records of the runs

reactions-history = Lịch sử
reactions-history-note = Những gì Reactions đã làm trong mỗi lần chạy
reactions-filter-automations = Lọc theo tên hoặc sự kiện
reactions-filter = Lọc Reactions theo tên hoặc sự kiện
reactions-runs = { $count } lần chạy
reactions-no-runs = Chưa có lần chạy nào.
reactions-runs-shown = Đang hiển thị { $shown } trong số { $total }
reactions-runs-more = Hiện thêm { $count }
reactions-column-time = Thời gian
reactions-column-automation = Tác vụ tự động
reactions-column-event = Sự kiện
reactions-column-result = Kết quả
reactions-sort-none = Sắp xếp: Thứ tự mặc định
reactions-sort-time = Sắp xếp: Thời gian
reactions-sort-automation = Sắp xếp: Tác vụ tự động
reactions-sort-reaction = Sắp xếp: Reaction
reactions-name-deleted = { $name } (đã xóa)
reactions-history-not-loaded = Không thể tải lịch sử.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Sự kiện:{ " " }
reactions-post-skipped = Đã bỏ qua
reactions-post-done = Xong
reactions-post-working = Đang làm việc…
reactions-post-no-reply = Không có nội dung phản hồi.
