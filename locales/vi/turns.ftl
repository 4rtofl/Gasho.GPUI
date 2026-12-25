# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Xong
turns-state-ask = Câu hỏi
turns-state-wait = Chờ bạn
turns-state-working = Đang làm việc
turns-state-progress = Đang tiến hành
turns-state-post = Bài đăng

## What the message box says while it is empty

turns-placeholder-reaction = Viết Reaction cần làm gì và khi nào
turns-placeholder-next = Gửi prompt tiếp theo
turns-placeholder-next-number = Khi gửi sẽ bắt đầu lượt { $turn } và chuyển đến lượt mới nhất
turns-placeholder-interrupt = Gửi prompt trong khi agent làm việc
turns-placeholder-interrupt-number = Khi gửi sẽ thêm vào công việc của lượt { $turn }
turns-placeholder-after-work = Prompt sẽ gửi sau công việc này
turns-placeholder-after-work-number = Khi gửi sẽ bắt đầu lượt { $turn } sau công việc này

## The button to the latest turn, over the message box

turns-latest = Về lượt mới nhất (lượt { $turn })
turns-latest-working = Đang làm việc ở lượt { $turn } · Xem
turns-latest-waiting = Lượt { $turn } đang chờ bạn · Xem
turns-latest-ask = Lượt { $turn } có câu hỏi cho bạn · Xem
turns-latest-done = Lượt { $turn } đã xong · Xem

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } lượt trước
turns-preview = Lượt { $turn } · { $from } → { $to }
turns-preview-state = Lượt { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Bạn: { $prompt }

## The list of the turns

turns-list = Danh sách
turns-list-all = { $count } lượt, mới nhất trước
turns-list-found = { $count } lượt
turns-list-none = Không có lượt nào khớp
turns-list-gap = — Không có gì từ { $from } đến { $to }

## A turn's page

turns-heading = Lượt { $turn } · Bạn
turns-heading-at = Lượt { $turn } · Bạn · { $time }
turns-heading-post = Lượt { $turn } · { $name } đã chạy · { $time }
turns-post-event = Sự kiện: { $event }
turns-post-ran = { $name } đã chạy
turns-answers-ask = Trả lời câu hỏi ở lượt { $turn }
turns-answered-by = Câu trả lời của bạn: “{ $prompt }” (lượt { $turn })
turns-took = { $time } · { $minutes } phút
turns-added = Đã thêm
turns-added-at = Đã thêm · nhận lúc { $time }
turns-stop-hook = Đã tiếp tục nhờ hook Stop
turns-steps-hidden = Không hiển thị: { $said } tin nhắn giữa chừng và { $tools } lần gọi công cụ
turns-steps-show = Hiện
turns-steps-hide = Ẩn

## A turn just sent, or under way

turns-sent-sending = Đang gửi…
turns-sent-starting = Đang bắt đầu làm việc…
turns-working-tool = Đang làm việc · lần gọi công cụ thứ { $call }
turns-answer-comes = Câu trả lời sẽ hiện ở đây khi xong việc.
turns-waiting = Đang chờ bạn
turns-waiting-tip = Hãy trả lời trong ô nhập

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Đã cho phép { $what }
turns-answer-always = Đã cho phép { $what } từ nay về sau
turns-answer-deny = Đã từ chối { $what }
turns-answer-question = Đã trả lời câu hỏi: { $what }
turns-answer-approve = Đã phê duyệt kế hoạch
turns-answer-revise = Đã yêu cầu sửa kế hoạch: { $what }

## Skills

turns-skill = Kỹ năng
turns-skill-started = Đã bắt đầu { $skill }
turns-skills-used = Kỹ năng đã dùng
turns-skill-by-person = Bạn đã nhập
turns-skill-by-claude = Claude đã dùng
turns-skill-args = Đối số
turns-skill-tools = { $count } lần gọi công cụ trong lúc chạy
turns-skill-using = Đang dùng { $skill }
turns-skill-using-since = Đang dùng { $skill } · từ { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Đang tạo
turns-reply-complete = Xong
turns-reply-error = Lỗi
turns-reply-cancelled = Đã ngắt
turns-working-since = Đang làm việc · từ { $time }
turns-reply-haiku = Tiêu đề do Haiku viết
turns-reply-regenerate = Tạo lại
turns-reply-not-regenerated = Không thể tạo lại phản hồi: { $error }
turns-reply-not-sent = Không thể gửi prompt.
turns-reply-maybe-sent = Có thể prompt chưa được gửi. Nếu không thấy trong cuộc trò chuyện, hãy thử lại.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP đang bật trong cài đặt của tài khoản
turns-cvp-on = CVP đang bật

## What the agent does while it works

turns-now = Lúc này
turns-awaiting-what = Đang chờ
turns-awaiting-then = Sau đó
turns-told = Nội dung đã viết
turns-activity-empty = Chưa làm gì
turns-activity-waiting = Đang chờ
turns-activity-more = Thêm { $count } bước
turns-activity-less = Thu gọn

## Its steps, and the tool calls in them

turns-steps = Các bước
turns-steps-done = Xong { $done }/{ $count }
turns-waiting-steps = Các bước
turns-waiting-steps-at = Bước { $step } / { $steps }
turns-step-tools = { $count } lần gọi công cụ
turns-step-errors = { $count } lỗi
turns-step-running = Đang chạy
turns-step-success = Thành công
turns-step-error = Lỗi
turns-step-stopped = Đã dừng
turns-step-no-result = Không có kết quả
turns-step-said = Tin nhắn giữa chừng
turns-step-args = Đối số
turns-step-no-args = (Không có)

## What runs in the background

turns-background = Đang chạy trong nền
turns-background-still = Vẫn đang chạy
turns-task-monitor = Giám sát
turns-task-agent = Subagent
turns-task-workflow = Quy trình
turns-task-shell = Shell
turns-task-since = đã chạy { $time }
turns-task-stop = Dừng
turns-task-stopping = Đang dừng…
turns-task-stop-tip = Dừng trong danh sách tác vụ của Claude Code và báo cho Claude biết
