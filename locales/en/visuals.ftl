# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } sec
visuals-minutes-seconds = { $minutes } min { $seconds } sec
visuals-minutes = { $minutes } min
visuals-hours-minutes = { $hours } hr { $minutes } min
visuals-hours = { $hours } hr

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Show table
visuals-hide-table = Hide table
visuals-copy-json = Copy JSON
visuals-json-copied = Copied
# Before where the numbers of a figure come from, such as a command.
visuals-source = Source:{ " " }
# While the agent is still writing it. { $name }: the kind of chart, such as Bar Chart.
visuals-being-made = Preparing a chart…
visuals-being-made-named = Preparing a chart… ({ $name })
visuals-not-drawn = Couldn’t draw the chart
visuals-not-drawn-named = Couldn’t draw the chart ({ $name })
# Under the first reasons why it could not be drawn: how many more there are.
visuals-more-reasons = { $count } more
# Opens what the agent wrote, as code.
visuals-show-block = Show the original block

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = No data
visuals-too-little-data = Not enough data
visuals-total = Total
# After a number, where the agent did not say what is counted.
visuals-unit = items
# The titles of charts the agent gave none.
visuals-trend = Trend
visuals-traffic = Traffic
visuals-earnings = Earnings
# Before the name of the range shown, such as 30d.
visuals-last-range = last{ " " }
# { $share }: a percentage.
visuals-share-of-total = { $share } of total
# A point of a line that has no name, by its number: of an earnings chart, and of a number tile.
visuals-point = Point { $number }
visuals-nth = Point { $number }
# Beside a change.
visuals-since-previous-period = vs. previous period
# The columns of tables. Those of a funnel are also in its tooltip.
visuals-item = Item
visuals-value = Value
visuals-previous-value = Previous
visuals-period = Period
visuals-share = Share
visuals-date = Date
visuals-interval = Interval
visuals-stage = Stage
visuals-count = Count
# A share: of the stage before, and of the first stage.
visuals-of-previous-stage = Of previous
visuals-of-first-stage = Of first
visuals-revenue-source = Source
visuals-amount = Amount
# A change in %.
visuals-since-previous = Vs. previous
# The prices of a stock over a day, and how many shares were traded.
visuals-open = Open
visuals-high = High
visuals-low = Low
visuals-close = Close
visuals-volume = Volume
# In a funnel: after the percentage that went through it all, before the two stages the most were lost between, and the
# change to the stage after.
visuals-conversion = overall conversion
visuals-biggest-drop = Biggest drop:{ " " }
visuals-to-next-stage = To next stage

## A chart of the prices of a stock

# Beside the price, while there is none.
visuals-candles-no-price = No data
# { $date }: the day of the last price. The next one is put right after it.
visuals-candles-as-of = As of { $date }
visuals-candles-volume = { " " }· Vol { $volume }
visuals-candles-waiting = Waiting for data
visuals-candles-no-readout = No OHLCV data
visuals-candles-loading = Loading data…
visuals-candles-error = Can’t draw the chart
# The range of all of it, beside 1M and 3M.
visuals-candles-all = All
# Under the chart, side by side: what the mouse does.
visuals-candles-zoom = Scroll to zoom
visuals-candles-pan = Drag to pan
visuals-candles-reset = Double-click to reset
visuals-candles-reset-zoom = Reset zoom

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Total { $total }
# { $range } and { $others }: names the agent gave, such as 30d.
visuals-table-range = The table shows the range “{ $range }” (others: { $others })
visuals-table-latest = Only the latest { $shown } of { $count } points
visuals-table-range-latest = The table shows the range “{ $range }” (others: { $others }), only the latest { $shown } of { $count } points
visuals-table-days = { $from } – { $to }: total { $total }, active on { $count ->
    [one] { $count } day
   *[other] { $count } days
} (the table shows the top { $top } days)
visuals-table-tab = The table shows “{ $range }”
visuals-table-earnings = { $period }: total { $total }
visuals-table-earnings-previous = { $period }: total { $total } (previous period: { $previous })
# Bars of a chart of the prices of a stock.
visuals-table-bars = The table shows the latest { $shown } of { $count } bars

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Search rows…
visuals-rows-count = { $count ->
    [one] { $count } row
   *[other] { $count } rows
}
visuals-rows-selected = { $count } selected
visuals-rows-clear-selection = Clear
# On a narrow screen: the choices of the menu of what the rows are sorted by.
visuals-rows-default-order = Sort: default order
visuals-rows-sort-by = Sort: { $column }
# A heading; one of the next two is under it.
visuals-rows-no-results = No results
visuals-rows-empty = There’s nothing here yet.
visuals-rows-no-matches = No rows match “{ $query }”.
visuals-rows-clear-search = Clear search
visuals-rows-showing = Showing { $shown } of { $total }
visuals-rows-show-more = Show { $count } more

## What is wrong with a chart (src/reply_visual/check.rs)

# After where it is in what the agent wrote, such as stats[0].label. The agent wrote it as JSON: “label”, “trend” and
# such are the names in it, and are not translated.
visuals-check-text-missing = A string is required.
visuals-check-text = Must be a string that isn’t empty.
visuals-check-number-missing = A number is required.
visuals-check-number = Must be a number.
visuals-check-number-quoted = This number is written as a string. Remove the quotation marks.
visuals-check-number-from-zero = Must be a number that is 0 or more.
visuals-check-amount = Must be 0 or more.
visuals-check-negative = Can’t have negative values.
visuals-check-text-or-number = Must be a string or a number.
visuals-check-flag = Must be true or false.
visuals-check-list-missing = An array is required.
visuals-check-list = Must be an array.
visuals-check-list-short = { $count ->
    [one] Needs at least { $count } item.
   *[other] Needs at least { $count } items.
}
visuals-check-numbers = Must be an array of numbers.
visuals-check-texts = Must be an array of strings.
visuals-check-object = Must be an object.
# { $shape }: what it is to look like, in JSON, or as YYYY-MM-DD.
visuals-check-shape = Must be written as { $shape }.
# { $values }: the values it can have, each in quotation marks.
visuals-check-one-of = Must be one of these: { $values }.
# How numbers are written: their unit, currency and decimal places.
visuals-check-unit = Must be a string of up to 8 characters.
visuals-check-currency = Must be a three-letter ISO 4217 code, such as JPY or USD.
visuals-check-currency-unused = The currency isn’t used, because the style isn’t currency.
visuals-check-digits = Must be a whole number, 0–6.
# Days
visuals-check-sorted = Sorted by date.
visuals-check-same-date = { $count ->
    [one] { $count } date was repeated, so the later one was kept.
   *[other] { $count } dates were repeated, so the later ones were kept.
}
# The small line of a number tile, and the names of its points.
visuals-check-trend-short = The small line isn’t drawn, because there are fewer than { $count } numbers.
visuals-check-trend-labels = Must have as many items as trend.
visuals-check-trend-missing = An array of numbers for the trend is required.
# Numbers where less is better.
visuals-check-bad-metric = “{ $name }” looks like a metric that is worse when it goes up. If it is, set "goodWhen": "down".
visuals-check-bad-amount = “{ $name }” looks like an amount that is worse when it goes up. If it is, set "goodWhen": "down".
visuals-check-bad-money = “{ $name }” looks like an amount of money that is worse when it goes up. If it is, set "goodWhen": "down".
# Too many of something to tell apart
visuals-check-too-many = There can be up to 8, so that no color is used twice. Put the small ones together as “Other”.
visuals-check-many-stats = There are { $count }. 5 or more are easier to read in a table.
visuals-check-many-series = More than 5 series are hard to tell apart by color.
visuals-check-many-channels = More than 5 sources are hard to tell apart by color.
visuals-check-many-bars = There are { $count } items. With more than 24, some labels under the chart are left out.
visuals-check-many-slices = There are { $count } items. The angles of 6 or more are hard to tell apart, so bar-chart is a better choice.
visuals-check-many-ranges = The buttons of 5 or more ranges don’t fit on a narrow screen.
visuals-check-many-points = There are { $count } points. The most is { $most }.
# Bars, slices and stages
visuals-check-key-twice = The key “{ $key }” is used twice.
visuals-check-no-value = Drawn as 0, because there’s no value.
visuals-check-no-series = This key isn’t in series, so it isn’t drawn.
visuals-check-negative-bars = { $count ->
    [one] There is { $count } negative value.
   *[other] There are { $count } negative values.
} A bar chart draws them as 0, so show gains and losses in text or a table.
visuals-check-negative-as-zero = Negative values are drawn as 0.
visuals-check-one-slice = There’s only 1 item. To show a share, make the rest an item too.
visuals-check-total-zero = Can’t draw it, because the total is 0.
# { $stage }: the name of the stage before.
visuals-check-more-than-before = This is more than the stage before it ({ $stage }), so the share lost is negative. If it doesn’t go down at every stage, bar-chart is a better choice.
# Lines over time
visuals-check-ranges = Must be written as { "{" } "<range>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” isn’t in ranges, so the first range is shown.
visuals-check-point = Must be written as { "{" } "label", "values": { "{" } "<id>": number { "}" } { "}" }.
# A calendar of days
visuals-check-heatmap-unit = Tooltips are easier to read when unit says what is counted, such as “commits” or “sessions”.
visuals-check-heatmap-long = Only the latest 53 weeks are drawn.
visuals-check-heatmap-short = In less than 2 weeks, no pattern shows. bar-chart is a better choice.
# The prices of a stock
visuals-check-candle = The high is below the open or the close, or the low is above one of them.
visuals-check-more-candles = { $count ->
    [one] The prices of { $count } more bar don’t agree either.
   *[other] The prices of { $count } more bars don’t agree either.
}
# Tables
visuals-check-many-columns = There can be up to { $count } columns.
visuals-check-many-rows = There can be up to { $count } rows.
visuals-check-many-cells = There are { $count } cells. The most is { $most }.
visuals-check-format-unused = The format isn’t used, because this isn’t a number or sparkline column.
visuals-check-good-when-unused = goodWhen isn’t used, because this isn’t a delta column.
visuals-check-no-column = This key isn’t in columns, so it isn’t shown.
visuals-check-no-sort-column = “{ $key }” isn’t in columns, so the rows aren’t sorted.
visuals-check-sort-sparkline = Can’t sort by a sparkline column.
# The whole of it. { $names }: the components there are, such as stat-card and bar-chart.
visuals-check-json-too-large = The JSON is over { $size } KB. Use fewer points, or group them.
visuals-check-json = Can’t read it as JSON: { $error }
visuals-check-json-trailing-comma = Can’t read it as JSON. Remove the “,” after the last item.
visuals-check-json-comment = Can’t read it as JSON. JSON can’t have comments.
visuals-check-json-object = Must be a JSON object ({ "{" } … { "}" }).
visuals-check-no-component = The name of a component is required ({ $names }).
visuals-check-unknown-component = There’s no component “{ $component }” ({ $names }).
# { $component }: the name of the component, which is not for replies.
visuals-check-live-line-chart = { $component }: can’t be used in a reply, because it needs a source that keeps sending data (to be designed separately, in stage 3). For past data, use interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: this is for pulling down to refresh, not for showing data.
visuals-check-version = The version of the format is 1.
visuals-check-title = With a title, it’s clear what the chart shows without reading the text.
visuals-check-source = With the source of the numbers, readers can check them.
visuals-check-key-unused = This component doesn’t use this, so it’s ignored.
