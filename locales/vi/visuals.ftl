# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } giây
visuals-minutes-seconds = { $minutes } phút { $seconds } giây
visuals-minutes = { $minutes } phút
visuals-hours-minutes = { $hours } giờ { $minutes } phút
visuals-hours = { $hours } giờ

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Hiện bảng
visuals-hide-table = Ẩn bảng
visuals-copy-json = Sao chép JSON
visuals-json-copied = Đã sao chép
visuals-source = Nguồn:{ " " }
visuals-being-made = Đang chuẩn bị biểu đồ…
visuals-being-made-named = Đang chuẩn bị biểu đồ… ({ $name })
visuals-not-drawn = Không thể vẽ biểu đồ
visuals-not-drawn-named = Không thể vẽ biểu đồ ({ $name })
visuals-more-reasons = Còn { $count } lý do khác
visuals-show-block = Xem khối gốc

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Không có dữ liệu
visuals-too-little-data = Không đủ dữ liệu
visuals-total = Tổng
visuals-unit = mục
visuals-trend = Xu hướng
visuals-traffic = Lượng truy cập
visuals-earnings = Doanh thu
visuals-last-range = gần nhất:{ " " }
visuals-share-of-total = { $share } tổng số
visuals-point = Điểm { $number }
visuals-nth = Điểm { $number }
visuals-since-previous-period = so với kỳ trước
visuals-item = Mục
visuals-value = Giá trị
visuals-previous-value = Giá trị trước
visuals-period = Kỳ
visuals-share = Tỷ lệ
visuals-date = Ngày
visuals-interval = Khoảng
visuals-stage = Giai đoạn
visuals-count = Số lượng
visuals-of-previous-stage = So với giai đoạn trước
visuals-of-first-stage = So với giai đoạn đầu
visuals-revenue-source = Nguồn
visuals-amount = Số tiền
visuals-since-previous = So với kỳ trước
visuals-open = Mở
visuals-high = Cao
visuals-low = Thấp
visuals-close = Đóng
visuals-volume = Khối lượng
visuals-conversion = chuyển đổi tổng thể
visuals-biggest-drop = Giảm nhiều nhất:{ " " }
visuals-to-next-stage = Đến giai đoạn sau

## A chart of the prices of a stock

visuals-candles-no-price = Không có dữ liệu
visuals-candles-as-of = Tính đến { $date }
visuals-candles-volume = { " " }· KL { $volume }
visuals-candles-waiting = Đang chờ dữ liệu
visuals-candles-no-readout = Không có dữ liệu OHLCV
visuals-candles-loading = Đang tải dữ liệu…
visuals-candles-error = Không thể vẽ biểu đồ
visuals-candles-all = Tất cả
visuals-candles-zoom = Cuộn để thu phóng
visuals-candles-pan = Kéo để di chuyển
visuals-candles-reset = Nhấp đúp để đặt lại
visuals-candles-reset-zoom = Đặt lại mức thu phóng

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Tổng { $total }
visuals-table-range = Bảng hiển thị khoảng “{ $range }” (khác: { $others })
visuals-table-latest = Chỉ { $shown } điểm mới nhất trong số { $count } điểm
visuals-table-range-latest = Bảng hiển thị khoảng “{ $range }” (khác: { $others }), chỉ { $shown } điểm mới nhất trong số { $count } điểm
visuals-table-days = { $from } – { $to }: tổng { $total }, có hoạt động trong { $count } ngày (bảng hiển thị { $top } ngày cao nhất)
visuals-table-tab = Bảng hiển thị “{ $range }”
visuals-table-earnings = { $period }: tổng { $total }
visuals-table-earnings-previous = { $period }: tổng { $total } (kỳ trước: { $previous })
visuals-table-bars = Bảng hiển thị { $shown } nến mới nhất trong số { $count } nến

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Tìm hàng…
visuals-rows-count = { $count } hàng
visuals-rows-selected = Đã chọn { $count }
visuals-rows-clear-selection = Bỏ chọn
visuals-rows-default-order = Sắp xếp: thứ tự mặc định
visuals-rows-sort-by = Sắp xếp: { $column }
visuals-rows-no-results = Không có kết quả
visuals-rows-empty = Chưa có gì ở đây.
visuals-rows-no-matches = Không có hàng nào khớp với “{ $query }”.
visuals-rows-clear-search = Xóa tìm kiếm
visuals-rows-showing = Đang hiển thị { $shown } trong số { $total }
visuals-rows-show-more = Hiện thêm { $count }

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Cần có một chuỗi.
visuals-check-text = Phải là một chuỗi không rỗng.
visuals-check-number-missing = Cần có một số.
visuals-check-number = Phải là một số.
visuals-check-number-quoted = Số này được viết dưới dạng chuỗi. Hãy bỏ dấu ngoặc kép.
visuals-check-number-from-zero = Phải là một số từ 0 trở lên.
visuals-check-amount = Phải từ 0 trở lên.
visuals-check-negative = Không được có giá trị âm.
visuals-check-text-or-number = Phải là một chuỗi hoặc một số.
visuals-check-flag = Phải là true hoặc false.
visuals-check-list-missing = Cần có một mảng.
visuals-check-list = Phải là một mảng.
visuals-check-list-short = Cần ít nhất { $count } mục.
visuals-check-numbers = Phải là một mảng các số.
visuals-check-texts = Phải là một mảng các chuỗi.
visuals-check-object = Phải là một đối tượng.
visuals-check-shape = Phải được viết theo dạng { $shape }.
visuals-check-one-of = Phải là một trong các giá trị sau: { $values }.
visuals-check-unit = Phải là một chuỗi dài tối đa 8 ký tự.
visuals-check-currency = Phải là mã ISO 4217 gồm ba chữ cái, như JPY hoặc USD.
visuals-check-currency-unused = Đơn vị tiền tệ không được dùng vì style không phải là currency.
visuals-check-digits = Phải là một số nguyên từ 0 đến 6.
visuals-check-sorted = Đã sắp xếp theo ngày.
visuals-check-same-date = Có { $count } ngày bị trùng nên giá trị sau được giữ lại.
visuals-check-trend-short = Đường nhỏ không được vẽ vì có ít hơn { $count } số.
visuals-check-trend-labels = Phải có cùng số mục với trend.
visuals-check-trend-missing = Cần có một mảng các số cho xu hướng.
visuals-check-bad-metric = “{ $name }” có vẻ là chỉ số càng tăng càng xấu. Nếu đúng vậy, hãy đặt "goodWhen": "down".
visuals-check-bad-amount = “{ $name }” có vẻ là đại lượng càng tăng càng xấu. Nếu đúng vậy, hãy đặt "goodWhen": "down".
visuals-check-bad-money = “{ $name }” có vẻ là số tiền càng tăng càng xấu. Nếu đúng vậy, hãy đặt "goodWhen": "down".
visuals-check-too-many = Chỉ được có tối đa 8 mục để không màu nào bị dùng hai lần. Hãy gộp các mục nhỏ thành “Khác”.
visuals-check-many-stats = Có { $count } mục. Từ 5 mục trở lên thì xem trong bảng sẽ dễ hơn.
visuals-check-many-series = Khi có hơn 5 chuỗi dữ liệu, khó phân biệt chúng bằng màu sắc.
visuals-check-many-channels = Khi có hơn 5 nguồn, khó phân biệt chúng bằng màu sắc.
visuals-check-many-bars = Có { $count } mục. Khi có hơn 24 mục, một số nhãn dưới biểu đồ sẽ bị lược bớt.
visuals-check-many-slices = Có { $count } mục. Từ 6 mục trở lên thì khó phân biệt các góc, nên bar-chart là lựa chọn tốt hơn.
visuals-check-many-ranges = Các nút của 5 khoảng trở lên không vừa trên màn hình hẹp.
visuals-check-many-points = Có { $count } điểm. Tối đa là { $most }.
visuals-check-key-twice = key “{ $key }” bị dùng hai lần.
visuals-check-no-value = Được vẽ là 0 vì không có giá trị.
visuals-check-no-series = key này không có trong series nên không được vẽ.
visuals-check-negative-bars = Có { $count } giá trị âm. Biểu đồ cột vẽ chúng là 0, nên hãy thể hiện phần tăng giảm bằng văn bản hoặc bảng.
visuals-check-negative-as-zero = Các giá trị âm được vẽ là 0.
visuals-check-one-slice = Chỉ có 1 mục. Để thể hiện tỷ lệ, hãy thêm cả phần còn lại thành một mục.
visuals-check-total-zero = Không thể vẽ vì tổng bằng 0.
visuals-check-more-than-before = Giá trị này lớn hơn giai đoạn trước ({ $stage }) nên tỷ lệ hao hụt là số âm. Nếu không giảm dần qua từng giai đoạn, bar-chart là lựa chọn tốt hơn.
visuals-check-ranges = Phải được viết theo dạng { "{" } "<khoảng>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” không có trong ranges nên khoảng đầu tiên được hiển thị.
visuals-check-point = Phải được viết theo dạng { "{" } "label", "values": { "{" } "<id>": số { "}" } { "}" }.
visuals-check-heatmap-unit = Chú thích sẽ dễ đọc hơn khi unit cho biết đang đếm gì, như “commit” hoặc “phiên”.
visuals-check-heatmap-long = Chỉ vẽ 53 tuần gần nhất.
visuals-check-heatmap-short = Khoảng dưới 2 tuần không cho thấy quy luật nào. bar-chart là lựa chọn tốt hơn.
visuals-check-candle = Giá cao nhất thấp hơn giá mở cửa hoặc đóng cửa, hoặc giá thấp nhất cao hơn một trong hai giá đó.
visuals-check-more-candles = Còn { $count } nến khác cũng có các mức giá không khớp nhau.
visuals-check-many-columns = Chỉ được có tối đa { $count } cột.
visuals-check-many-rows = Chỉ được có tối đa { $count } hàng.
visuals-check-many-cells = Có { $count } ô. Tối đa là { $most }.
visuals-check-format-unused = format không được dùng vì đây không phải là cột number hay sparkline.
visuals-check-good-when-unused = goodWhen không được dùng vì đây không phải là cột delta.
visuals-check-no-column = key này không có trong columns nên không được hiển thị.
visuals-check-no-sort-column = “{ $key }” không có trong columns nên các hàng không được sắp xếp.
visuals-check-sort-sparkline = Không thể sắp xếp theo cột sparkline.
visuals-check-json-too-large = JSON vượt quá { $size } KB. Hãy dùng ít điểm hơn hoặc gộp các điểm lại.
visuals-check-json = Không thể đọc dưới dạng JSON: { $error }
visuals-check-json-trailing-comma = Không thể đọc dưới dạng JSON. Hãy bỏ dấu “,” sau mục cuối cùng.
visuals-check-json-comment = Không thể đọc dưới dạng JSON. JSON không được có chú thích.
visuals-check-json-object = Phải là một đối tượng JSON ({ "{" } … { "}" }).
visuals-check-no-component = Cần có tên của thành phần ({ $names }).
visuals-check-unknown-component = Không có thành phần “{ $component }” ({ $names }).
visuals-check-live-line-chart = { $component }: không thể dùng trong phản hồi vì cần một nguồn liên tục gửi dữ liệu (sẽ được thiết kế riêng, ở giai đoạn 3). Với dữ liệu quá khứ, hãy dùng interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: dùng cho thao tác kéo xuống để làm mới, không phải để hiển thị dữ liệu.
visuals-check-version = Phiên bản của định dạng là 1.
visuals-check-title = Khi có tiêu đề (title), người đọc biết ngay biểu đồ thể hiện gì mà không cần đọc văn bản.
visuals-check-source = Khi có nguồn của số liệu (source), người đọc có thể kiểm chứng.
visuals-check-key-unused = Thành phần này không dùng mục này nên mục này bị bỏ qua.
