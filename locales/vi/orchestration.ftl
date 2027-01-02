# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Điều phối

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Phiên này sẽ trở thành agent điều phối: giao việc cho phiên của các agent và mô hình khác, rồi tổng hợp kết quả.
orchestration-commander-model = Mô hình của agent điều phối
orchestration-launch = Bắt đầu ở chế độ điều phối…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } của { $agent }
orchestration-limit-of-account = { $limit } của { $agent } ({ $account })
orchestration-limit-of-model = Giới hạn { $model }
orchestration-reached = { $limit } đã dùng hết.
orchestration-used = { $limit } đã dùng { $percent }%.
orchestration-near = { $limit } sắp dùng hết.
orchestration-as-reached = { $limit } đã dùng hết
orchestration-as-used = { $limit } đã dùng { $percent }%
orchestration-as-near = { $limit } sắp dùng hết
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Giới hạn đã được đặt lại.
orchestration-stays-once-usable = Bạn có thể tiếp tục trong cuộc trò chuyện này khi dùng lại được
orchestration-stays-after-reset = Bạn có thể tiếp tục trong cuộc trò chuyện này sau khi giới hạn được đặt lại
orchestration-stays = Bạn có thể tiếp tục ngay trong cuộc trò chuyện này
orchestration-not-switched = “Không chuyển”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Bàn giao việc điều phối
orchestration-handoff-about = Nhấn “Bàn giao và tiếp tục” để mô hình bạn chọn trở thành agent điều phối mới. Mô hình đó sẽ tiếp nhận tiến độ các bước cùng công việc đang chạy và làm tiếp. Cuộc trò chuyện này vẫn được giữ lại.
orchestration-handoff-none = Hiện không có mô hình nào có thể tiếp nhận: tất cả đều không dùng được hoặc sắp hết mức sử dụng. Cuộc trò chuyện này vẫn được giữ lại.
orchestration-handoff-best = Đề xuất
orchestration-handoff-keep = Không chuyển
orchestration-handoff-go = Bàn giao và tiếp tục
orchestration-handoff-going = Đang bàn giao…
orchestration-handoff-failed = Không thể hoàn tất. Hãy thử lại.
orchestration-handoff-notice = Bàn giao “{ $session }”: { $says }
orchestration-rerouted = Đã chuyển từ { $from } sang { $to }
orchestration-trust = Tin cậy thư mục
orchestration-trust-asks = Tin cậy thư mục này và bắt đầu “{ $name }”?
orchestration-trust-about = Nếu bạn tin cậy thư mục này, Claude Code có thể đọc và ghi các tệp trong đó và chạy lệnh. Các cài đặt và hook trong thư mục có thể chạy mà không hỏi bạn. Claude Code sẽ ghi nhớ lựa chọn và không hỏi lại.
orchestration-trust-changed = Cảnh báo từ Claude Code đã thay đổi nên thư mục chưa được tin cậy. Hãy xem các cảnh báo mới rồi trả lời lại.
orchestration-trust-refusing = “Không tin cậy”: tác vụ này sẽ không bắt đầu và agent điều phối sẽ được báo
orchestration-trust-refuse = Không tin cậy
orchestration-trust-go = Tin cậy và bắt đầu
orchestration-trust-going = Đang bắt đầu…
orchestration-trust-notice = Tin cậy thư mục của “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = Chưa cài { $agent }
orchestration-logged-out = Chưa đăng nhập vào { $agent }
orchestration-untold = Không thể kiểm tra { $agent }
orchestration-no-account = Kết nối API này không tồn tại

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count } vai trò · { $changed }
orchestration-value-built-in = cài đặt có sẵn
orchestration-value-changed = đã thay đổi
orchestration-needs-update = Cần cập nhật
orchestration-old-hub = Cần có máy chủ Gasho (gasho-hub) lưu được các cài đặt này. Hãy cập nhật gasho-hub để thay đổi chúng tại đây.
orchestration-old-daemon = Không có máy chủ làm việc nào có gasho-daemon hỗ trợ các cài đặt này. Hãy cập nhật gasho-daemon để thay đổi chúng tại đây.
orchestration-not-saved-yet = Nội dung hiển thị ở đây chưa được lưu. Các thiết bị khác của bạn và gasho-daemon vẫn dùng cài đặt trước đó.
orchestration-not-kept = Không thể lưu: { $why }
orchestration-discard = Bỏ các thay đổi
orchestration-save-again = Thử lưu lại
orchestration-reset = Đặt lại về mặc định
orchestration-reset-ask = Xóa mọi cài đặt điều phối và trở về mặc định có sẵn? Các vai trò bạn đã thêm và đặc điểm bạn đã sửa cũng sẽ bị xóa.
orchestration-reset-confirm = Trở về mặc định có sẵn

## Its orchestrator

orchestration-commander = Agent điều phối
orchestration-commander-about = Mô hình được chọn sẵn khi bạn bật “Điều phối” trong màn hình “Bắt đầu phiên mới”
orchestration-commander-none = Không đặt (chọn khi bắt đầu phiên)
orchestration-own-model = Mô hình mặc định
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (kết nối API)
orchestration-api-of = Kết nối API của { $agent }

## Its roles

orchestration-roles = Mô hình cho từng vai trò
orchestration-roles-about = Các vai trò trong công việc mà agent điều phối giao. Tính từ trên xuống, ứng viên đầu tiên dùng được sẽ đảm nhận vai trò. Giống nhau trên mọi thiết bị.
orchestration-role = Vai trò
orchestration-role-model = Mô hình
orchestration-role-and-model = Vai trò và mô hình
orchestration-role-own = Tùy chỉnh
orchestration-role-changed = Đã thay đổi
orchestration-role-no-model = Hiện không có mô hình nào dùng được
orchestration-role-others = và { $count } mô hình khác
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon sẽ đọc danh sách mô hình của { $agent } khi giao việc cho agent này lần đầu
orchestration-unread-short = Chưa biết có dùng được không
orchestration-role-reset = Đưa vai trò này về cài đặt có sẵn
orchestration-role-delete = Xóa vai trò này
orchestration-candidate-add = Thêm mô hình…
orchestration-candidate-remove = Gỡ khỏi danh sách ứng viên
orchestration-role-new = Thêm vai trò
orchestration-role-new-name = Tên vai trò (ví dụ: Dịch thuật)
orchestration-role-new-model = Chọn mô hình…
orchestration-role-new-add = Thêm
orchestration-role-no-name = Hãy nhập tên cho vai trò.
orchestration-role-there = “{ $name }” đã tồn tại.
orchestration-role-pick-model = Hãy chọn mô hình cho vai trò.
orchestration-role-too-many = Bạn có thể thay đổi và thêm tổng cộng tối đa { $max } vai trò.

## The Effort of a role

orchestration-effort-recommended = Đề xuất
orchestration-effort-recommended-of = Đề xuất ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Cố định
orchestration-effort-as-role = Giống vai trò
orchestration-effort-fixed-about = Luôn chạy ở mức này, dù agent điều phối quyết định thế nào. Nếu mô hình không có mức này, một mức gần đó sẽ được dùng.
orchestration-effort-about = Agent điều phối quyết định theo độ khó của công việc.
orchestration-effort-usual-about = Thường là { $usual }. Agent điều phối có thể thay đổi cho phù hợp với công việc.
orchestration-effort-range-about = Thường là { $usual }, còn với công việc khó là { $hard }. Agent điều phối có thể thay đổi.

## What the models are good at

orchestration-models = Đặc điểm của các mô hình
orchestration-models-about = Agent điều phối đọc phần này khi chọn mô hình để giao việc. Giống nhau trên mọi thiết bị.
orchestration-models-others = Mô hình khác ({ $count })
orchestration-models-none = Chưa ghi đặc điểm nào
orchestration-tags = Điểm mạnh (phân tách bằng dấu phẩy)
orchestration-tags-example = Ví dụ: làm nhanh, nghiên cứu
orchestration-tags-too-many = Bạn có thể nhập tối đa { $max } điểm mạnh.
orchestration-tag-too-long = Mỗi điểm mạnh dài tối đa { $max } ký tự.
orchestration-note = Ghi chú
orchestration-note-example = Ví dụ: Giỏi review mã Rust
orchestration-model-reset = Trở về cài đặt có sẵn
orchestration-model-clear = Xóa đặc điểm

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Khi sắp hết mức sử dụng
orchestration-limits-about = Tỷ lệ giới hạn được phép dùng trước khi chuyển sang mô hình khác, để công việc không bị dừng. Công việc được giao sẽ tự động chuyển; với agent điều phối, bạn sẽ được hỏi trước. Giống nhau trên mọi thiết bị.
orchestration-limits-worker = Công việc được giao
orchestration-limits-worker-about = Khi mức sử dụng đạt tỷ lệ này, công việc tự động chuyển sang ứng viên tiếp theo của vai trò
orchestration-limits-commander-about = Khi mức sử dụng đạt tỷ lệ này, bạn sẽ được hỏi trong cuộc trò chuyện có muốn bàn giao cho mô hình khác không
orchestration-limits-default = { $share }% (mặc định)
