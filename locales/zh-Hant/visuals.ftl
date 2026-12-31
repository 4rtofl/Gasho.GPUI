# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } 秒
visuals-minutes-seconds = { $minutes } 分 { $seconds } 秒
visuals-minutes = { $minutes } 分鐘
visuals-hours-minutes = { $hours } 小時 { $minutes } 分
visuals-hours = { $hours } 小時

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = 顯示表格
visuals-hide-table = 隱藏表格
visuals-copy-json = 複製 JSON
visuals-json-copied = 已複製
visuals-source = 來源：
visuals-being-made = 正在準備圖表…
visuals-being-made-named = 正在準備圖表…（{ $name }）
visuals-not-drawn = 無法繪製圖表
visuals-not-drawn-named = 無法繪製圖表（{ $name }）
visuals-more-reasons = 還有 { $count } 項
visuals-show-block = 顯示原始區塊

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = 沒有資料
visuals-too-little-data = 資料不足
visuals-total = 總計
visuals-unit = 項
visuals-trend = 趨勢
visuals-traffic = 流量
visuals-earnings = 收益
visuals-last-range = 最近{ " " }
visuals-share-of-total = 占全部的 { $share }
visuals-point = 第 { $number } 點
visuals-nth = 第 { $number } 點
visuals-since-previous-period = 與前一期間相比
visuals-item = 項目
visuals-value = 數值
visuals-previous-value = 先前的數值
visuals-period = 期間
visuals-share = 比例
visuals-date = 日期
visuals-interval = 區間
visuals-stage = 階段
visuals-count = 數量
visuals-of-previous-stage = 占前一階段
visuals-of-first-stage = 占第一階段
visuals-revenue-source = 來源
visuals-amount = 金額
visuals-since-previous = 較前期
visuals-open = 開盤價
visuals-high = 最高價
visuals-low = 最低價
visuals-close = 收盤價
visuals-volume = 成交量
visuals-conversion = 整體轉換率
visuals-biggest-drop = 流失最多：
visuals-to-next-stage = 到下一階段

## A chart of the prices of a stock

visuals-candles-no-price = 沒有資料
visuals-candles-as-of = 截至 { $date }
visuals-candles-volume = { " " }· 成交量 { $volume }
visuals-candles-waiting = 正在等待資料
visuals-candles-no-readout = 沒有 OHLCV 資料
visuals-candles-loading = 正在載入資料…
visuals-candles-error = 無法繪製圖表
visuals-candles-all = 全部
visuals-candles-zoom = 用滾輪縮放
visuals-candles-pan = 拖曳以移動
visuals-candles-reset = 按兩下重設
visuals-candles-reset-zoom = 重設縮放

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = 總計 { $total }
visuals-table-range = 表格顯示的是期間「{ $range }」（其他：{ $others }）
visuals-table-latest = 只顯示最近的 { $shown } 點（共 { $count } 點）
visuals-table-range-latest = 表格顯示的是期間「{ $range }」（其他：{ $others }），只包含最近的 { $shown } 點（共 { $count } 點）
visuals-table-days = { $from } – { $to }：總計 { $total }，{ $count } 天有活動（表格顯示最多的 { $top } 天）
visuals-table-tab = 表格顯示的是「{ $range }」
visuals-table-earnings = { $period }：總計 { $total }
visuals-table-earnings-previous = { $period }：總計 { $total }（前一期間：{ $previous }）
visuals-table-bars = 表格顯示最近的 { $shown } 根（共 { $count } 根）

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = 搜尋列…
visuals-rows-count = { $count } 列
visuals-rows-selected = 已選取 { $count } 列
visuals-rows-clear-selection = 清除
visuals-rows-default-order = 排序：預設順序
visuals-rows-sort-by = 排序：{ $column }
visuals-rows-no-results = 沒有結果
visuals-rows-empty = 這裡還沒有任何內容。
visuals-rows-no-matches = 沒有符合「{ $query }」的列。
visuals-rows-clear-search = 清除搜尋
visuals-rows-showing = 顯示 { $total } 列中的 { $shown } 列
visuals-rows-show-more = 再顯示 { $count } 列

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = 需要字串。
visuals-check-text = 必須是非空字串。
visuals-check-number-missing = 需要數字。
visuals-check-number = 必須是數字。
visuals-check-number-quoted = 這個數字寫成了字串。請移除引號。
visuals-check-number-from-zero = 必須是大於或等於 0 的數字。
visuals-check-amount = 必須大於或等於 0。
visuals-check-negative = 不能是負值。
visuals-check-text-or-number = 必須是字串或數字。
visuals-check-flag = 必須是 true 或 false。
visuals-check-list-missing = 需要陣列。
visuals-check-list = 必須是陣列。
visuals-check-list-short = 至少需要 { $count } 個項目。
visuals-check-numbers = 必須是數字陣列。
visuals-check-texts = 必須是字串陣列。
visuals-check-object = 必須是物件。
visuals-check-shape = 必須寫成 { $shape }。
visuals-check-one-of = 必須是下列其中之一：{ $values }。
visuals-check-unit = 必須是最多 8 個字元的字串。
visuals-check-currency = 必須是 ISO 4217 的三字母代碼，例如 JPY 或 USD。
visuals-check-currency-unused = style 不是 currency，因此不會使用貨幣。
visuals-check-digits = 必須是 0 到 6 的整數。
visuals-check-sorted = 已依日期排序。
visuals-check-same-date = 有 { $count } 個日期重複，因此保留後面的資料。
visuals-check-trend-short = 數字少於 { $count } 個，因此不會畫出小折線。
visuals-check-trend-labels = 項目數必須與 trend 相同。
visuals-check-trend-missing = 需要表示趨勢的數字陣列。
visuals-check-bad-metric = 「{ $name }」看起來是越高越差的指標。如果是，請設定 "goodWhen": "down"。
visuals-check-bad-amount = 「{ $name }」看起來是越多越差的數量。如果是，請設定 "goodWhen": "down"。
visuals-check-bad-money = 「{ $name }」看起來是越多越差的金額。如果是，請設定 "goodWhen": "down"。
visuals-check-too-many = 為了不重複使用顏色，最多只能有 8 個。請將較小的項目合併為「其他」。
visuals-check-many-stats = 共有 { $count } 個。5 個以上時，改用表格會比較容易閱讀。
visuals-check-many-series = 數列超過 5 個時，很難用顏色區分。
visuals-check-many-channels = 來源超過 5 個時，很難用顏色區分。
visuals-check-many-bars = 共有 { $count } 個項目。超過 24 個時，圖表下方的部分標籤會省略。
visuals-check-many-slices = 共有 { $count } 個項目。6 個以上時很難用角度區分，建議改用 bar-chart。
visuals-check-many-ranges = 期間有 5 個以上時，按鈕在窄螢幕上會放不下。
visuals-check-many-points = 共有 { $count } 個點。最多只能有 { $most } 個。
visuals-check-key-twice = key「{ $key }」重複了。
visuals-check-no-value = 沒有值，因此以 0 繪製。
visuals-check-no-series = 這個 key 不在 series 中，因此不會繪製。
visuals-check-negative-bars = 有 { $count } 個負值。長條圖會將負值畫成 0，因此請用文字或表格呈現增減。
visuals-check-negative-as-zero = 負值會畫成 0。
visuals-check-one-slice = 只有 1 個項目。若要呈現比例，請將其餘部分也列為項目。
visuals-check-total-zero = 總計為 0，因此無法繪製。
visuals-check-more-than-before = 這比前一個階段（{ $stage }）多，因此流失比例會是負數。如果不是逐階段遞減，建議改用 bar-chart。
visuals-check-ranges = 必須寫成 { "{" } "<期間>": [{ "{" } "date", "value" { "}" }] { "}" }。
visuals-check-no-range = ranges 中沒有「{ $range }」，因此顯示第一個期間。
visuals-check-point = 必須寫成 { "{" } "label", "values": { "{" } "<id>": 數字 { "}" } { "}" }。
visuals-check-heatmap-unit = 在 unit 中寫明計算的是什麼（例如「commit」或「工作階段」），工具提示會更容易閱讀。
visuals-check-heatmap-long = 只會繪製最近的 53 週。
visuals-check-heatmap-short = 期間少於 2 週時看不出分布的變化。建議改用 bar-chart。
visuals-check-candle = 最高價低於開盤價或收盤價，或最低價高於開盤價或收盤價。
visuals-check-more-candles = 另外還有 { $count } 根的價格互相矛盾。
visuals-check-many-columns = 最多只能有 { $count } 欄。
visuals-check-many-rows = 最多只能有 { $count } 列。
visuals-check-many-cells = 共有 { $count } 個儲存格。最多只能有 { $most } 個。
visuals-check-format-unused = 這不是 number 或 sparkline 欄，因此不會使用 format。
visuals-check-good-when-unused = 這不是 delta 欄，因此不會使用 goodWhen。
visuals-check-no-column = 這個 key 不在 columns 中，因此不會顯示。
visuals-check-no-sort-column = columns 中沒有「{ $key }」，因此不會排序。
visuals-check-sort-sparkline = 無法依 sparkline 欄排序。
visuals-check-json-too-large = JSON 超過 { $size } KB。請減少或合併資料點。
visuals-check-json = 無法以 JSON 讀取：{ $error }
visuals-check-json-trailing-comma = 無法以 JSON 讀取。請移除最後一個項目後面的「,」。
visuals-check-json-comment = 無法以 JSON 讀取。JSON 不能包含註解。
visuals-check-json-object = 必須是 JSON 物件（{ "{" } … { "}" }）。
visuals-check-no-component = 需要元件的名稱（{ $names }）。
visuals-check-unknown-component = 沒有名為「{ $component }」的元件（{ $names }）。
visuals-check-live-line-chart = { $component }：需要持續傳送資料的來源，因此無法在回覆中使用（將在第 3 階段另行設計）。如果是過去的資料，請使用 interactive-area-chart。
visuals-check-pull-to-refresh = { $component }：這是用來下拉重新整理的元件，不是用來呈現資料的。
visuals-check-version = 格式的版本是 1。
visuals-check-title = 加上標題（title），不必閱讀文字也能知道圖表的內容。
visuals-check-source = 註明數字的來源（source），讀者就能自行查證。
visuals-check-key-unused = 這個元件不使用這個項目，因此會忽略。
