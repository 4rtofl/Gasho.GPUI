# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Mặc định ({ $model })
composer-model-default-note = Mô hình mặc định (được đề xuất) của Claude Code
composer-model-opus-note = Cho cả công việc phức tạp lẫn việc hằng ngày
composer-model-fable-note = Cho những vấn đề khó nhất
composer-model-sonnet-note = Hiệu quả cho các việc đơn giản
composer-model-haiku-note = Trả lời nhanh nhất cho câu hỏi ngắn
composer-model-now = Mô hình hiện tại
composer-model-api-note = Mô hình của kết nối API (không thể chuyển)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Mô hình khác
composer-switches-on-send = Sẽ chuyển khi bạn gửi
composer-switches-on-send-simplify = Sẽ chuyển khi bạn gửi (Đơn giản hóa phản hồi: bật)
composer-switches-on-send-to = Sẽ chuyển sang { $names } khi bạn gửi
composer-effort-low = Ưu tiên tốc độ
composer-effort-medium = Tiêu chuẩn
composer-effort-high = Suy nghĩ kỹ
composer-effort-xhigh = Suy nghĩ kỹ hơn nữa
composer-effort-max = Suy nghĩ kỹ nhất có thể
composer-effort-and-ultracode = Effort và Ultracode
composer-tools-heading = Công cụ
composer-tools-both = Ultracode và Fast
composer-tools-simplify = Đơn giản hóa phản hồi
composer-tools-simplify-on = Đơn giản hóa phản hồi (bật)
composer-tools-goal = Mục tiêu
composer-tools-goal-about = Đặt tin nhắn tiếp theo làm mục tiêu

## The message box

composer-placeholder = Nhập prompt cho agent…
composer-chat-placeholder = Nhập tin nhắn…
composer-read-only = Không thể nhập vào phiên này từ Gasho
composer-shell = Shell
composer-shell-tip = Nội dung bắt đầu bằng “!” sẽ được chạy như một lệnh shell, trong chế độ shell của Claude Code
composer-send = Gửi
composer-send-run = Chạy
composer-send-schedule = Lên lịch
composer-send-stop = Dừng (Esc)
composer-session-starting = Đang chờ phiên bắt đầu…
composer-session-ended = Phiên này đã kết thúc

## The line under the message box

composer-hint-send = { $keys } để gửi
composer-hint-run = { $keys } để chạy lệnh shell
composer-hint-break = { $keys } để xuống dòng
composer-hint-not-started-here = Phiên này không được bắt đầu từ Gasho nên bạn không thể gửi vào đó
composer-too-long = Tin nhắn của bạn quá dài. Hãy rút gọn còn tối đa 20.000 ký tự.
composer-waiting-to-send = { $count } tin nhắn đang chờ. Sẽ được gửi lần lượt khi xong việc.
composer-waiting-elsewhere = Không thể trả lời yêu cầu này từ Gasho. Hãy trả lời trong terminal hoặc ứng dụng chính thức.
composer-unsent = Đã mất kết nối nên prompt gần nhất của bạn có thể chưa đến nơi.
composer-unsent-put-back = Đưa lại vào ô nhập
composer-unsent-put-back-of = Đưa lại vào ô nhập (còn { $count })
composer-session-no-model = Không thể chuyển mô hình trong phiên này.
composer-session-no-effort = Không thể đổi Effort trong phiên này.
composer-session-no-ultracode = Không thể dùng Ultracode trong phiên này.
composer-session-no-fast = Không thể dùng Fast trong phiên này.
composer-model-no-model = Mô hình hiện tại không hỗ trợ chuyển mô hình.
composer-model-no-effort = Mô hình hiện tại không hỗ trợ đổi Effort.
composer-model-no-ultracode = Mô hình hiện tại không hỗ trợ Ultracode.
composer-model-no-fast = Mô hình hiện tại không hỗ trợ Fast.

## Attachments (src/attachment.rs)

composer-attach = Đính kèm tệp
composer-plus-tip = Đính kèm tệp và nhiều thao tác khác
composer-drop = Thả để đính kèm
composer-attach-not-to-shell = Không thể đính kèm tệp vào lệnh shell
composer-attach-shell = Không thể đính kèm tệp vào lệnh shell.
composer-attach-shell-remove = Không thể đính kèm tệp vào lệnh shell. Hãy gỡ các tệp đính kèm.
composer-attach-too-many = Bạn chỉ có thể đính kèm tối đa { $count } tệp
composer-attach-too-large = { $name } vượt quá { $size } MB
composer-attach-too-large-together = Tổng dung lượng tệp đính kèm tối đa là { $size } MB
composer-attach-too-large-to-send = Tổng dung lượng tệp đính kèm tối đa là { $size } MB.
composer-attach-unreadable = Không thể đọc { $name }: { $error }
composer-attach-folder = Không thể đính kèm { $name } vì đó là thư mục
composer-attach-not-a-file = Không thể đính kèm { $name } vì đó không phải là tệp thông thường
composer-attach-problems = { $first } (và { $count } mục khác)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count } prompt đã gửi
composer-waiting-cancel = Hủy
composer-waiting-sending = Đang gửi…
composer-waiting-until-done = Sẽ được gửi khi xong việc
composer-waiting-until-done-turn = Sẽ được gửi khi xong việc · thành lượt { $turn }
composer-waiting-for-step = Sẽ đến sau bước hiện tại · không thể hủy
composer-waiting-until-step = Sẽ đến sau bước hiện tại
composer-waiting-for-answer = Sẽ đến khi bạn trả lời yêu cầu
composer-waiting-to-join = Sẽ gộp vào công việc của prompt trước đó

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Lên lịch tin nhắn
composer-schedule-at = { $date } lúc { $hour }:{ $minute }
composer-schedule-sending = Gửi vào { $time } ({ $left })
composer-schedule-soon = sắp đến giờ
composer-schedule-in-minutes = sau { $count } phút
composer-schedule-in-hours = sau { $count } giờ
composer-schedule-in-hours-minutes = sau { $hours } giờ { $minutes } phút
composer-schedule-in-days = sau { $count } ngày
composer-schedule-in-days-hours = sau { $days } ngày { $hours } giờ
composer-schedule-sends-note = { $sending }, kể cả khi màn hình này đang đóng.
composer-schedule-failed = Không thể gửi tin nhắn đã lên lịch vào { $time }
composer-schedule-change = Đổi
composer-schedule-cancel = Hủy
composer-schedule-dismiss = Xóa
composer-schedule-no-files = Không thể lên lịch tin nhắn có tệp đính kèm. Hãy gỡ các tệp đó hoặc bỏ lên lịch.
composer-schedule-no-goal = Không thể lên lịch mục tiêu. Hãy tắt “Mục tiêu” hoặc bỏ lên lịch.
composer-schedule-past = Đã qua thời điểm gửi. Hãy chọn thời điểm khác.
composer-schedule-not-kept = Không thể lên lịch.
composer-schedule-not-canceled = Không thể hủy.
composer-schedule-heading = Lên lịch tin nhắn
composer-schedule-edit-heading = Đổi thời điểm gửi
composer-schedule-time = Giờ
composer-schedule-pick-later = Không thể chọn thời điểm đã qua.
composer-schedule-confirm = Xác nhận
composer-schedule-not-changed = Không thể đổi thời điểm.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Lượt { $turn } · { $heading }
composer-next-if-stopped = Nếu bạn dừng mà không trả lời, prompt đầu tiên bạn đã gửi sẽ là prompt tiếp theo
composer-next-if-denied = Nếu bạn từ chối, prompt đầu tiên bạn đã gửi sẽ là prompt tiếp theo

## A permission request

composer-permission-heading = Yêu cầu cấp quyền
composer-permission-input = Đầu vào
composer-permission-allow = Cho phép
composer-permission-always = Luôn cho phép ({ $what })
composer-permission-always-tip = Từ nay cho phép mà không hỏi: { $what }
composer-permission-deny = Từ chối
composer-permission-deny-claude = Claude dừng làm việc và chờ prompt tiếp theo của bạn
composer-permission-deny-agent = Báo cho { $agent } biết bạn đã từ chối, và { $agent } sẽ phản hồi theo đó
composer-permission-old-daemon = Không thể trả lời từ Gasho vì gasho-daemon trên máy chủ làm việc này quá cũ. Hãy trả lời trong terminal hoặc ứng dụng chính thức.

## A question

composer-question-from = Câu hỏi từ { $agent }
composer-question-many = Có thể chọn nhiều mục
composer-question-as-message = Không thể trả lời trực tiếp câu hỏi này từ Gasho. Khi bạn trả lời, câu hỏi trong terminal sẽ đóng và câu trả lời được gửi đến Claude dưới dạng tin nhắn tiếp theo.
composer-question-answered = Đã trả lời { $answered }/{ $total }
composer-question-sent = Đã gửi
composer-question-answer = Trả lời
composer-question-answer-all = Hãy trả lời tất cả câu hỏi
composer-question-stop = Dừng mà không trả lời
composer-question-stop-claude = Dừng Claude mà không trả lời. Claude chờ prompt tiếp theo của bạn.
composer-question-stop-agent = Trả lại cho { $agent } mà không có câu trả lời
composer-question-bubble = ✋ Câu hỏi

## A question to answer in the terminal

composer-terminal-badge = Trả lời trong terminal
composer-terminal-expired = Câu hỏi đã hết thời gian chờ nên không thể trả lời từ Gasho nữa. Hãy trả lời trong terminal.
composer-terminal-undelivered = Câu hỏi này không đến được Gasho nên không thể trả lời từ đây. Hãy trả lời trong terminal.
composer-terminal-unanswerable = Không thể trả lời câu hỏi này từ Gasho nữa. Hãy trả lời trong terminal.
composer-terminal-attach = Chạy lệnh này trên máy chủ làm việc để mở terminal của phiên này (Ctrl+] để thoát).
composer-terminal-list = Chạy lệnh này trên máy chủ làm việc để liệt kê terminal của các phiên.
composer-terminal-pick = Tìm tên ứng với thư mục của phiên này ({ $folder }) trong danh sách rồi mở bằng { $command } (Ctrl+] để thoát).
composer-terminal-pick-command = gasho-daemon attach <tên>
composer-open-official-app = Mở trong ứng dụng chính thức

## A plan to approve

composer-plan-heading = Phê duyệt kế hoạch
composer-plan-question = { $agent } đã lập kế hoạch. Tiến hành theo kế hoạch này?
composer-plan-auto = Có, ở chế độ auto
composer-plan-edits = Có, và phê duyệt từng chỉnh sửa
composer-plan-edits-tip = Yêu cầu cấp quyền mỗi khi chỉnh sửa tệp
composer-plan-revise = Nêu điều cần thay đổi
composer-plan-send = Gửi
composer-plan-stop = Dừng
composer-plan-stop-tip = Dừng Claude mà không phê duyệt kế hoạch. Claude chờ prompt tiếp theo của bạn.

## The work running in the background

composer-background-heading = Đang chạy trong nền
composer-background-show = Hiện danh sách đang chạy trong nền
composer-background-hide = Ẩn danh sách đang chạy trong nền
composer-background-stop = Dừng
composer-background-stop-tip = Dừng trong danh sách tác vụ của Claude Code. Claude sẽ được báo là tác vụ đã dừng.
composer-background-stop-all = Dừng tất cả
composer-background-stop-all-tip = Dừng mọi thứ đang chạy trong nền
composer-background-stopping = Đang dừng…

## A paused session coming back

composer-resuming = Đang tiếp tục { $agent }.
composer-not-resumed = Không thể tiếp tục: { $error }
composer-resume-again = Thử lại
