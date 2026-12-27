# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } s
visuals-minutes-seconds = { $minutes } min { $seconds } s
visuals-minutes = { $minutes } min
visuals-hours-minutes = { $hours } h { $minutes } min
visuals-hours = { $hours } h

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = o lukin e lipu nanpa
visuals-hide-table = o len e lipu nanpa
visuals-copy-json = o pali sama e JSON
visuals-json-copied = mi pali sama
# Before where the numbers of a figure come from, such as a command.
visuals-source = ni li kama tan:{ " " }
# While the agent is still writing it. { $name }: the kind of chart, such as Bar Chart.
visuals-being-made = mi pali e sitelen…
visuals-being-made-named = mi pali e sitelen… ({ $name })
visuals-not-drawn = mi ken ala sitelen e ni
visuals-not-drawn-named = mi ken ala sitelen e ni ({ $name })
# Under the first reasons why it could not be drawn: how many more there are.
visuals-more-reasons = ante { $count }
# Opens what the agent wrote, as code.
visuals-show-block = o lukin e sitelen open

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = sona li lon ala
visuals-too-little-data = sona li lili ike
visuals-total = ale
# After a number, where the agent did not say what is counted.
visuals-unit = ijo
# The titles of charts the agent gave none.
visuals-trend = ante lon tenpo
visuals-traffic = kama jan
visuals-earnings = mani kama
# Before the name of the range shown, such as 30d.
visuals-last-range = tenpo pini{ " " }
# { $share }: a percentage.
visuals-share-of-total = { $share } pi ijo ale
# A point of a line that has no name, by its number: of an earnings chart, and of a number tile.
visuals-point = sike { $number }
visuals-nth = nanpa { $number }
# Beside a change.
visuals-since-previous-period = ante tan tenpo pini
# The columns of tables. Those of a funnel are also in its tooltip.
visuals-item = ijo
visuals-value = nanpa
visuals-previous-value = nanpa pini
visuals-period = tenpo
visuals-share = wan tan ale
visuals-date = tenpo suno
visuals-interval = ma nanpa
visuals-stage = wan nasin
visuals-count = mute
# A share: of the stage before, and of the first stage.
visuals-of-previous-stage = tan wan pini
visuals-of-first-stage = tan wan open
visuals-revenue-source = tan
visuals-amount = mute mani
# A change in %.
visuals-since-previous = ante tan tenpo pini
# The prices of a stock over a day, and how many shares were traded.
visuals-open = mani open
visuals-high = mani sewi
visuals-low = mani anpa
visuals-close = mani pini
visuals-volume = mute esun
# In a funnel: after the percentage that went through it all, before the two stages the most were lost between, and the
# change to the stage after.
visuals-conversion = ale la ni li kama tawa pini
visuals-biggest-drop = weka nanpa wan:{ " " }
visuals-to-next-stage = tawa wan kama

## A chart of the prices of a stock

# Beside the price, while there is none.
visuals-candles-no-price = sona ala
# { $date }: the day of the last price. The next one is put right after it.
visuals-candles-as-of = tenpo { $date }
visuals-candles-volume = { " " }· mute esun { $volume }
visuals-candles-waiting = mi awen e sona
visuals-candles-no-readout = sona OHLCV li lon ala
visuals-candles-loading = mi lukin e sona…
visuals-candles-error = mi ken ala sitelen e ni
# The range of all of it, beside 1M and 3M.
visuals-candles-all = tenpo ale
# Under the chart, side by side: what the mouse does.
visuals-candles-zoom = o suli kepeken sike luka
visuals-candles-pan = o tawa kepeken luka
visuals-candles-reset = o luka lon tenpo 2: suli open
visuals-candles-reset-zoom = o tawa suli open

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = ale { $total }
# { $range } and { $others }: names the agent gave, such as 30d.
visuals-table-range = lipu nanpa ni li tenpo “{ $range }” (ante: { $others })
visuals-table-latest = sike sin { $shown } taso (ale { $count })
visuals-table-range-latest = lipu nanpa ni li tenpo “{ $range }” (ante: { $others }). sike sin { $shown } taso (ale { $count })
visuals-table-days = { $from } – { $to }: ale { $total }, pali li lon tenpo suno { $count } (lipu nanpa ni li tenpo suno { $top } pi mute wawa)
visuals-table-tab = lipu nanpa ni li “{ $range }”
visuals-table-earnings = { $period }: ale { $total }
visuals-table-earnings-previous = { $period }: ale { $total } (tenpo pini { $previous })
# Bars of a chart of the prices of a stock.
visuals-table-bars = lipu nanpa ni li palisa sin { $shown } (ale { $count })

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = o alasa e linja…
visuals-rows-count = linja { $count }
visuals-rows-selected = sina wile e linja { $count }
visuals-rows-clear-selection = o wile ala
# On a narrow screen: the choices of the menu of what the rows are sorted by.
visuals-rows-default-order = nasin: nanpa wan
visuals-rows-sort-by = nasin: { $column }
# A heading; one of the next two is under it.
visuals-rows-no-results = mi lukin ala e ona
visuals-rows-empty = ala li lon.
visuals-rows-no-matches = linja ala li jo e “{ $query }”.
visuals-rows-clear-search = o pini e alasa
visuals-rows-showing = mi lukin e linja { $shown } / { $total }
visuals-rows-show-more = o lukin e linja ante { $count }

## What is wrong with a chart (src/reply_visual/check.rs)

# After where it is in what the agent wrote, such as stats[0].label. The agent wrote it as JSON: “label”, “trend” and
# such are the names in it, and are not translated.
visuals-check-text-missing = sitelen toki li wile lon
visuals-check-text = ni o sitelen toki, o jo ala e ala
visuals-check-number-missing = nanpa li wile lon
visuals-check-number = ni o nanpa
visuals-check-number-quoted = nanpa li lon sitelen toki (o weka e “"”)
visuals-check-number-from-zero = ni o nanpa 0 anu suli
visuals-check-amount = ni o 0 anu suli
visuals-check-negative = nanpa li ken ala anpa 0
visuals-check-text-or-number = ni o sitelen toki anu nanpa
visuals-check-flag = ni o true anu false
visuals-check-list-missing = kulupu li wile lon
visuals-check-list = ni o kulupu
visuals-check-list-short = ona o { $count } anu mute
visuals-check-numbers = ni o kulupu nanpa
visuals-check-texts = ni o kulupu pi sitelen toki
visuals-check-object = ni o poki ({ "{" } … { "}" })
# { $shape }: what it is to look like, in JSON, or as YYYY-MM-DD.
visuals-check-shape = ni o sama { $shape }
# { $values }: the values it can have, each in quotation marks.
visuals-check-one-of = ni o wan pi kulupu ni: { $values }
# How numbers are written: their unit, currency and decimal places.
visuals-check-unit = ni o sitelen toki. ona o jo e sitelen 8 anu lili
visuals-check-currency = ni o sitelen 3 pi nasin ISO 4217 (JPY, USD)
visuals-check-currency-unused = style li currency ala. tan ni la mi kepeken ala e nasin mani
visuals-check-digits = ni o nanpa 0 – 6
# Days
visuals-check-sorted = mi ante e nasin: tenpo suno pini li open
visuals-check-same-date = tenpo suno sama li lon tenpo { $count }. mi awen e pini taso
# The small line of a number tile, and the names of its points.
visuals-check-trend-short = ona li lili tawa { $count }. tan ni la linja lili li kama ala
visuals-check-trend-labels = mute ona o sama trend
visuals-check-trend-missing = kulupu nanpa pi ante tenpo li wile lon
# Numbers where less is better.
visuals-check-bad-metric = ken la “{ $name }” li kama suli la ni li ike. ni li lon la o pana e "goodWhen": "down"
visuals-check-bad-amount = ken la “{ $name }” li kama mute la ni li ike. ni li lon la o pana e "goodWhen": "down"
visuals-check-bad-money = ken la mani “{ $name }” li kama mute la ni li ike. ni li lon la o pana e "goodWhen": "down"
# Too many of something to tell apart
visuals-check-too-many = ni o 8 anu lili. ni la kule li sama ala. o wan e ijo lili tawa “ante”
visuals-check-many-stats = { $count } li lon. 5 anu mute la lipu nanpa li pona tawa lukin
visuals-check-many-series = linja li mute tawa 5 la kule li pona ala tawa sona
visuals-check-many-channels = tan li mute tawa 5 la kule li pona ala tawa sona
visuals-check-many-bars = ijo { $count } li lon. ona li mute tawa 24 la nimi li weka lon anpa
visuals-check-many-slices = ijo { $count } li lon. 6 anu mute la sike li pona ala tawa sona. bar-chart li pona
visuals-check-many-ranges = tenpo 5 anu mute la nena li ken ala lon sitelen lili
visuals-check-many-points = sike { $count } li lon. ona o { $most } anu lili
# Bars, slices and stages
visuals-check-key-twice = key “{ $key }” li lon tenpo mute
visuals-check-no-value = nanpa li lon ala. mi sitelen e 0
visuals-check-no-series = key ni li lon ala series (mi sitelen ala e ona)
visuals-check-negative-bars = nanpa { $count } li anpa 0. sitelen palisa la mi sitelen e ona sama 0. o toki e ante kepeken toki anu lipu nanpa
visuals-check-negative-as-zero = nanpa li anpa 0 la mi sitelen e 0
visuals-check-one-slice = ijo 1 taso li lon. sina wile pana e wan tan ale la o pana e ijo ante
visuals-check-total-zero = ale li 0. tan ni la mi ken ala sitelen
# { $stage }: the name of the stage before.
visuals-check-more-than-before = ni li mute tawa wan pini ({ $stage }). tan ni la weka li anpa 0. nasin li kama lili ala la bar-chart li pona
# Lines over time
visuals-check-ranges = ni o { "{" } "<tenpo>": [{ "{" } "date", "value" { "}" }] { "}" }
visuals-check-no-range = ranges li jo ala e “{ $range }”. mi pana e tenpo open
visuals-check-point = ni o { "{" } "label", "values": { "{" } "<id>": nanpa { "}" } { "}" }
# A calendar of days
visuals-check-heatmap-unit = o sitelen e nimi ijo lon unit (sama ni: “ante awen”, “tenpo pali”). ni la toki lili li pona tawa lukin
visuals-check-heatmap-long = mi sitelen e tenpo esun pini 53 taso
visuals-check-heatmap-short = tenpo li lili tawa tenpo esun 2 la ante li ken ala lukin. bar-chart li pona
# The prices of a stock
visuals-check-candle = mani sewi li anpa mani open anu mani pini. ante la mani anpa li sewi ona
visuals-check-more-candles = palisa ante { $count } la nanpa li sama ala
# Tables
visuals-check-many-columns = palisa lipu o { $count } anu lili
visuals-check-many-rows = linja o { $count } anu lili
visuals-check-many-cells = poki lili { $count } li lon. ona o { $most } anu lili
visuals-check-format-unused = ni li palisa number ala, li palisa sparkline ala. tan ni la mi kepeken ala e format
visuals-check-good-when-unused = ni li palisa delta ala. tan ni la mi kepeken ala e goodWhen
visuals-check-no-column = key ni li lon ala columns (mi pana ala e ona)
visuals-check-no-sort-column = columns li jo ala e “{ $key }”. mi ante ala e nasin
visuals-check-sort-sparkline = palisa sparkline li ken ala lawa e nasin
# The whole of it. { $names }: the components there are, such as stat-card and bar-chart.
visuals-check-json-too-large = JSON li suli tawa { $size } KB. o weka e sike, anu o wan e ona
visuals-check-json = mi ken ala lukin e JSON: { $error }
visuals-check-json-trailing-comma = mi ken ala lukin e JSON (o weka e “,” lon pini kulupu)
visuals-check-json-comment = mi ken ala lukin e JSON (JSON li ken ala jo e toki lili)
visuals-check-json-object = ni o poki JSON ({ "{" } … { "}" })
visuals-check-no-component = nimi sitelen li wile lon ({ $names })
visuals-check-unknown-component = sitelen “{ $component }” li lon ala ({ $names })
# { $component }: the name of the component, which is not for replies.
visuals-check-live-line-chart = { $component }: ona li wile e ma sona pi tenpo ale. tan ni la toki li ken ala kepeken e ona (wan 3 la mi pali e ona). sona pi tenpo pini la o kepeken e interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: ona li tawa kama jo sin kepeken luka. ona li pana ala e sona.
visuals-check-version = nanpa nasin li 1
visuals-check-title = o pana e nimi (title). ni la jan li sona e sitelen, li lukin ala e toki
visuals-check-source = o pana e tan nanpa (source). ni la jan li ken lukin e ona
visuals-check-key-unused = sitelen ni li kepeken ala e ijo ni (mi lukin ala e ona)
