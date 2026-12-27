# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 giờ
usage-week = Tuần
usage-model-week = { $model } (tuần)
usage-limit = Giới hạn
usage-span-minutes = { $count } phút
usage-span-hours = { $count } giờ
usage-span-days = { $count } ngày

## The limits' names where there is room

usage-five-hour-limit = Giới hạn 5 giờ
usage-week-limit = Giới hạn tuần
usage-week-limit-all = Giới hạn tuần (mọi mô hình)
usage-week-limit-of = Giới hạn tuần ({ $name })
usage-five-hour-limit-of = Giới hạn 5 giờ ({ $name })
usage-plan-limit = Giới hạn sử dụng
usage-span-limit = Giới hạn ({ $span })
usage-span-limit-of = Giới hạn ({ $span }, { $name })

## When a limit starts again

usage-reset-done = Đã đặt lại
usage-reset-at = Đặt lại lúc { $time }
usage-reset-on = Đặt lại vào { $weekday }, { $date } lúc { $time }
usage-reset-in = sau { $time }
usage-reset-until = đến { $time }
usage-week-day = Hiện tại: ngày thứ { $day } trong 7 ngày

## The footer

usage-reconnecting = Đang kết nối lại…
usage-connected-tip = Đã kết nối với máy chủ Gasho
usage-reconnecting-tip = Đang kết nối lại với máy chủ Gasho
usage-context = Ngữ cảnh
usage-machine-memory = Bộ nhớ { $machine }
usage-memory-unsupported = Không hỗ trợ

## The details the footer opens on

usage-memory-of = Bộ nhớ của { $machine }
usage-context-tokens = { $used } / { $size } token
usage-from-reply = Tính đến phản hồi gần nhất ({ $when })
usage-from-claude = Đọc từ Claude.ai ({ $when })
usage-from-agy = Đọc từ agy usage ({ $when })
usage-from-codex = Nhận từ Codex ({ $when })
usage-from-codex-plan = Nhận từ Codex, gói { $plan } ({ $when })
usage-offline = Máy chủ làm việc đang ngoại tuyến. Đang hiển thị các giá trị nhận được gần nhất.
usage-reading = Đang đọc giới hạn sử dụng…
usage-reading-models = Đang đọc giới hạn tuần của từng mô hình…
usage-none-yet = Với gói Claude.ai, giới hạn sử dụng sẽ hiện sau phản hồi đầu tiên.
usage-no-plan = Claude Code trên máy chủ làm việc này không dùng gói Claude.ai nên không có giới hạn sử dụng.
usage-models-by-login = Không thể đọc giới hạn tuần của từng mô hình bằng thông tin đăng nhập Claude Code trên máy chủ làm việc này.
usage-models-outdated = gasho-daemon trên máy chủ làm việc này quá cũ để đọc giới hạn tuần của từng mô hình.
usage-models-not-shown = { $problem } Không thể hiển thị giới hạn tuần của từng mô hình.
usage-read-again = Thử lại

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Đã { $since } không thể ghi vào cơ sở dữ liệu (hub.db) (lần lỗi gần nhất: { $last }). Màn hình vẫn cập nhật và bạn vẫn làm việc được, nhưng sự kiện, thông báo và thao tác trong thời gian này không được ghi lại. Hãy kiểm tra dung lượng đĩa trống trên máy của máy chủ Gasho và xem có ghi được vào hub.db không. { $error }
