# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } 秒
visuals-minutes-seconds = { $minutes } 分 { $seconds } 秒
visuals-minutes = { $minutes } 分钟
visuals-hours-minutes = { $hours } 小时 { $minutes } 分
visuals-hours = { $hours } 小时

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = 显示表格
visuals-hide-table = 隐藏表格
visuals-copy-json = 复制 JSON
visuals-json-copied = 已复制
visuals-source = 来源：
visuals-being-made = 正在准备图表…
visuals-being-made-named = 正在准备图表…（{ $name }）
visuals-not-drawn = 无法绘制图表
visuals-not-drawn-named = 无法绘制图表（{ $name }）
visuals-more-reasons = 另有 { $count } 项
visuals-show-block = 显示原始代码块

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = 没有数据
visuals-too-little-data = 数据不足
visuals-total = 合计
visuals-unit = 项
visuals-trend = 趋势
visuals-traffic = 流量
visuals-earnings = 收益
visuals-last-range = 最近{ " " }
visuals-share-of-total = 占总数的 { $share }
visuals-point = 第 { $number } 点
visuals-nth = 第 { $number } 点
visuals-since-previous-period = 与上一期相比
visuals-item = 项目
visuals-value = 数值
visuals-previous-value = 上期数值
visuals-period = 期间
visuals-share = 占比
visuals-date = 日期
visuals-interval = 区间
visuals-stage = 阶段
visuals-count = 数量
visuals-of-previous-stage = 占上一阶段
visuals-of-first-stage = 占第一阶段
visuals-revenue-source = 来源
visuals-amount = 金额
visuals-since-previous = 与上期相比
visuals-open = 开盘
visuals-high = 最高
visuals-low = 最低
visuals-close = 收盘
visuals-volume = 成交量
visuals-conversion = 总转化率
visuals-biggest-drop = 最大流失：
visuals-to-next-stage = 到下一阶段

## A chart of the prices of a stock

visuals-candles-no-price = 无数据
visuals-candles-as-of = 截至 { $date }
visuals-candles-volume = { " " }· 成交量 { $volume }
visuals-candles-waiting = 正在等待数据
visuals-candles-no-readout = 没有 OHLCV 数据
visuals-candles-loading = 正在加载数据…
visuals-candles-error = 无法绘制图表
visuals-candles-all = 全部
visuals-candles-zoom = 滚动缩放
visuals-candles-pan = 拖动平移
visuals-candles-reset = 双击重置
visuals-candles-reset-zoom = 重置缩放

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = 合计 { $total }
visuals-table-range = 表格显示期间“{ $range }”（其他期间：{ $others }）
visuals-table-latest = 仅显示最近 { $shown } 个点（共 { $count } 个）
visuals-table-range-latest = 表格显示期间“{ $range }”（其他期间：{ $others }），仅最近 { $shown } 个点（共 { $count } 个）
visuals-table-days = { $from } – { $to }：合计 { $total }，有 { $count } 天活跃（表格显示最多的 { $top } 天）
visuals-table-tab = 表格显示“{ $range }”
visuals-table-earnings = { $period }：合计 { $total }
visuals-table-earnings-previous = { $period }：合计 { $total }（上期 { $previous }）
visuals-table-bars = 表格显示最近 { $shown } 根 K 线（共 { $count } 根）

## Currencies, before an amount

visuals-yen = JP¥
visuals-yuan = ¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = 搜索行…
visuals-rows-count = { $count } 行
visuals-rows-selected = 已选择 { $count } 行
visuals-rows-clear-selection = 清除
visuals-rows-default-order = 排序：默认顺序
visuals-rows-sort-by = 排序：{ $column }
visuals-rows-no-results = 没有结果
visuals-rows-empty = 这里还没有内容。
visuals-rows-no-matches = 没有与“{ $query }”匹配的行。
visuals-rows-clear-search = 清除搜索
visuals-rows-showing = 显示 { $shown } 行，共 { $total } 行
visuals-rows-show-more = 再显示 { $count } 行

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = 需要一个字符串。
visuals-check-text = 必须是非空字符串。
visuals-check-number-missing = 需要一个数字。
visuals-check-number = 必须是数字。
visuals-check-number-quoted = 此数字被写成了字符串。请去掉引号。
visuals-check-number-from-zero = 必须是大于或等于 0 的数字。
visuals-check-amount = 必须大于或等于 0。
visuals-check-negative = 不能为负值。
visuals-check-text-or-number = 必须是字符串或数字。
visuals-check-flag = 必须是 true 或 false。
visuals-check-list-missing = 需要一个数组。
visuals-check-list = 必须是数组。
visuals-check-list-short = 至少需要 { $count } 项。
visuals-check-numbers = 必须是数字数组。
visuals-check-texts = 必须是字符串数组。
visuals-check-object = 必须是对象。
visuals-check-shape = 必须写成 { $shape } 的形式。
visuals-check-one-of = 必须是以下之一：{ $values }。
visuals-check-unit = 必须是不超过 8 个字符的字符串。
visuals-check-currency = 必须是 3 个字母的 ISO 4217 代码，例如 JPY 或 USD。
visuals-check-currency-unused = style 不是 currency，因此不会使用该货币。
visuals-check-digits = 必须是 0–6 的整数。
visuals-check-sorted = 已按日期排序。
visuals-check-same-date = 有 { $count } 个日期重复，已保留后面的。
visuals-check-trend-short = 数字少于 { $count } 个，因此不绘制小折线。
visuals-check-trend-labels = 项数必须与 trend 相同。
visuals-check-trend-missing = 需要一个表示趋势的数字数组。
visuals-check-bad-metric = “{ $name }”看起来是越高越差的指标。如果是这样，请设置 "goodWhen": "down"。
visuals-check-bad-amount = “{ $name }”看起来是越多越差的数量。如果是这样，请设置 "goodWhen": "down"。
visuals-check-bad-money = “{ $name }”看起来是越多越差的金额。如果是这样，请设置 "goodWhen": "down"。
visuals-check-too-many = 为避免颜色重复，最多 8 个。请将较小的合并为“其他”。
visuals-check-many-stats = 共有 { $count } 个。5 个或更多时，用表格更易读。
visuals-check-many-series = 系列超过 5 个时，难以用颜色区分。
visuals-check-many-channels = 来源超过 5 个时，难以用颜色区分。
visuals-check-many-bars = 共有 { $count } 项。超过 24 项时，横轴上的部分标签会被省略。
visuals-check-many-slices = 共有 { $count } 项。6 项或更多时，难以通过角度区分，建议使用 bar-chart。
visuals-check-many-ranges = 期间达到 5 个或更多时，切换按钮在窄屏上放不下。
visuals-check-many-points = 共有 { $count } 个点。最多 { $most } 个。
visuals-check-key-twice = key“{ $key }”重复了。
visuals-check-no-value = 没有数值，因此按 0 绘制。
visuals-check-no-series = 此 key 不在 series 中，因此不绘制。
visuals-check-negative-bars = 有 { $count } 个负值。柱状图会将其绘制为 0，请用文字或表格表示增减。
visuals-check-negative-as-zero = 负值会绘制为 0。
visuals-check-one-slice = 只有 1 项。要显示占比，请将其余部分也作为一项。
visuals-check-total-zero = 合计为 0，无法绘制。
visuals-check-more-than-before = 此值大于上一阶段（{ $stage }），因此流失率为负。如果不是逐阶段递减，建议使用 bar-chart。
visuals-check-ranges = 必须写成 { "{" } "<期间>": [{ "{" } "date", "value" { "}" }] { "}" } 的形式。
visuals-check-no-range = ranges 中没有“{ $range }”，因此显示第一个期间。
visuals-check-point = 必须写成 { "{" } "label", "values": { "{" } "<id>": 数字 { "}" } { "}" } 的形式。
visuals-check-heatmap-unit = 在 unit 中写明统计的内容（例如“提交”或“会话”），提示框会更易读。
visuals-check-heatmap-long = 仅绘制最近 53 周。
visuals-check-heatmap-short = 期间短于 2 周时，看不出规律。建议使用 bar-chart。
visuals-check-candle = 最高价低于开盘价或收盘价，或最低价高于其中之一。
visuals-check-more-candles = 另有 { $count } 根 K 线的价格也不一致。
visuals-check-many-columns = 最多 { $count } 列。
visuals-check-many-rows = 最多 { $count } 行。
visuals-check-many-cells = 共有 { $count } 个单元格。最多 { $most } 个。
visuals-check-format-unused = 此列不是 number 或 sparkline 列，因此不会使用 format。
visuals-check-good-when-unused = 此列不是 delta 列，因此不会使用 goodWhen。
visuals-check-no-column = 此 key 不在 columns 中，因此不显示。
visuals-check-no-sort-column = columns 中没有“{ $key }”，因此不对行排序。
visuals-check-sort-sparkline = 无法按 sparkline 列排序。
visuals-check-json-too-large = JSON 超过 { $size } KB。请减少点数，或进行合并。
visuals-check-json = 无法作为 JSON 读取：{ $error }
visuals-check-json-trailing-comma = 无法作为 JSON 读取。请删除最后一项后面的“,”。
visuals-check-json-comment = 无法作为 JSON 读取。JSON 中不能有注释。
visuals-check-json-object = 必须是 JSON 对象（{ "{" } … { "}" }）。
visuals-check-no-component = 需要组件的名称（{ $names }）。
visuals-check-unknown-component = 没有名为“{ $component }”的组件（{ $names }）。
visuals-check-live-line-chart = { $component }：需要持续发送数据的数据源，因此不能在回复中使用（将在第 3 阶段另行设计）。对于过去的数据，请使用 interactive-area-chart。
visuals-check-pull-to-refresh = { $component }：这是用于下拉刷新的组件，不是用于显示数据的。
visuals-check-version = 格式的版本为 1。
visuals-check-title = 有了标题（title），不看正文也能知道图表显示的是什么。
visuals-check-source = 注明数字的来源（source）后，读者就可以核实。
visuals-check-key-unused = 此组件不使用该项，已忽略。
