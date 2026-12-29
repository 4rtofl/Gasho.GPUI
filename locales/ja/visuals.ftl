# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } 秒
visuals-minutes-seconds = { $minutes } 分 { $seconds } 秒
visuals-minutes = { $minutes } 分
visuals-hours-minutes = { $hours } 時間 { $minutes } 分
visuals-hours = { $hours } 時間

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = 表で見る
visuals-hide-table = 表を閉じる
visuals-copy-json = JSON をコピー
visuals-json-copied = コピーしました
# Before where the numbers of a figure come from, such as a command.
visuals-source = 出どころ：
# While the agent is still writing it. { $name }: the kind of chart, such as Bar Chart.
visuals-being-made = 図を用意しています…
visuals-being-made-named = 図を用意しています…（{ $name }）
visuals-not-drawn = 図を描けませんでした
visuals-not-drawn-named = 図を描けませんでした（{ $name }）
# Under the first reasons why it could not be drawn: how many more there are.
visuals-more-reasons = ほかに { $count } 件
# Opens what the agent wrote, as code.
visuals-show-block = 元のブロックを見る

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = データがありません
visuals-too-little-data = データが足りません
visuals-total = 合計
# After a number, where the agent did not say what is counted.
visuals-unit = 件
# The titles of charts the agent gave none.
visuals-trend = 推移
visuals-traffic = 流入
visuals-earnings = 収益
# Before the name of the range shown, such as 30d.
visuals-last-range = 直近{ " " }
# { $share }: a percentage.
visuals-share-of-total = 全体の { $share }
# A point of a line that has no name, by its number: of an earnings chart, and of a number tile.
visuals-point = { $number } 点目
visuals-nth = { $number } 番目
# Beside a change.
visuals-since-previous-period = 前の期間と比べて
# The columns of tables. Those of a funnel are also in its tooltip.
visuals-item = 項目
visuals-value = 値
visuals-previous-value = 前の値
visuals-period = 期間
visuals-share = 割合
visuals-date = 日付
visuals-interval = 区間
visuals-stage = 段階
visuals-count = 数
# A share: of the stage before, and of the first stage.
visuals-of-previous-stage = 前の段階から
visuals-of-first-stage = 最初から
visuals-revenue-source = 出どころ
visuals-amount = 金額
# A change in %.
visuals-since-previous = 前の期間から
# The prices of a stock over a day, and how many shares were traded.
visuals-open = 始値
visuals-high = 高値
visuals-low = 安値
visuals-close = 終値
visuals-volume = 出来高
# In a funnel: after the percentage that went through it all, before the two stages the most were lost between, and the
# change to the stage after.
visuals-conversion = 全体の転換率
visuals-biggest-drop = 一番大きな抜け：
visuals-to-next-stage = 次の段階まで

## A chart of the prices of a stock

# Beside the price, while there is none.
visuals-candles-no-price = データなし
# { $date }: the day of the last price. The next one is put right after it.
visuals-candles-as-of = { $date } 時点
visuals-candles-volume = { " " }· 出来高 { $volume }
visuals-candles-waiting = データを待っています
visuals-candles-no-readout = OHLCV のデータがありません
visuals-candles-loading = データを読み込んでいます…
visuals-candles-error = グラフを描けません
# The range of all of it, beside 1M and 3M.
visuals-candles-all = 全期間
# Under the chart, side by side: what the mouse does.
visuals-candles-zoom = ホイールで拡大
visuals-candles-pan = ドラッグで移動
visuals-candles-reset = ダブルクリックで戻す
visuals-candles-reset-zoom = 拡大を戻す

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = 合計 { $total }
# { $range } and { $others }: names the agent gave, such as 30d.
visuals-table-range = 期間「{ $range }」を表にしています（ほかに { $others }）
visuals-table-latest = 直近の { $shown } 点だけ（全 { $count } 点）
visuals-table-range-latest = 期間「{ $range }」を表にしています（ほかに { $others }）。直近の { $shown } 点だけ（全 { $count } 点）
visuals-table-days = { $from } 〜 { $to }：合計 { $total }、{ $count } 日に活動（多い { $top } 日を表にしています）
visuals-table-tab = 「{ $range }」を表にしています
visuals-table-earnings = { $period }：合計 { $total }
visuals-table-earnings-previous = { $period }：合計 { $total }（前の期間 { $previous }）
# Bars of a chart of the prices of a stock.
visuals-table-bars = 直近の { $shown } 本を表にしています（全 { $count } 本）

## Currencies, before an amount

visuals-yen = ￥
visuals-yuan = 元{ "\u00A0" }

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = 行を検索…
visuals-rows-count = { $count } 件
visuals-rows-selected = { $count } 件を選択中
visuals-rows-clear-selection = 解除
# On a narrow screen: the choices of the menu of what the rows are sorted by.
visuals-rows-default-order = 並べ替え：既定の順
visuals-rows-sort-by = 並べ替え：{ $column }
# A heading; one of the next two is under it.
visuals-rows-no-results = 該当するものがありません
visuals-rows-empty = まだ何もありません。
visuals-rows-no-matches = 「{ $query }」に当たる行はありません。
visuals-rows-clear-search = 検索を解除
visuals-rows-showing = { $total } 件中 { $shown } 件を表示
visuals-rows-show-more = さらに { $count } 件を表示

## What is wrong with a chart (src/reply_visual/check.rs)

# After where it is in what the agent wrote, such as stats[0].label. The agent wrote it as JSON: “label”, “trend” and
# such are the names in it, and are not translated.
visuals-check-text-missing = 文字列が要ります
visuals-check-text = 空でない文字列で書きます
visuals-check-number-missing = 数が要ります
visuals-check-number = 数で書きます
visuals-check-number-quoted = 数を文字列で書いています（引用符を外す）
visuals-check-number-from-zero = 0 以上の数で書きます
visuals-check-amount = 0 以上で書きます
visuals-check-negative = 負の値は書けません
visuals-check-text-or-number = 文字列か数で書きます
visuals-check-flag = true か false で書きます
visuals-check-list-missing = 配列が要ります
visuals-check-list = 配列で書きます
visuals-check-list-short = { $count } 個以上要ります
visuals-check-numbers = 数の配列で書きます
visuals-check-texts = 文字列の配列で書きます
visuals-check-object = オブジェクトで書きます
# { $shape }: what it is to look like, in JSON, or as YYYY-MM-DD.
visuals-check-shape = { $shape } で書きます
# { $values }: the values it can have, each in quotation marks.
visuals-check-one-of = { $values } のどれかです
# How numbers are written: their unit, currency and decimal places.
visuals-check-unit = 8 文字までの文字列で書きます
visuals-check-currency = ISO 4217 の 3 文字（JPY・USD）で書きます
visuals-check-currency-unused = style が currency でないので、通貨は使われません
visuals-check-digits = 0〜6 の整数で書きます
# Days
visuals-check-sorted = 日付の順に並べ替えました
visuals-check-same-date = 同じ日付が { $count } 個あったので、後のほうを残しました
# The small line of a number tile, and the names of its points.
visuals-check-trend-short = { $count } 個未満なので、小さな線は出ません
visuals-check-trend-labels = trend と同じ数にします
visuals-check-trend-missing = 推移の数の配列が要ります
# Numbers where less is better.
visuals-check-bad-metric = 「{ $name }」は増えると悪い指標に見えます。そうなら "goodWhen": "down" にします
visuals-check-bad-amount = 「{ $name }」は増えると悪い量に見えます。そうなら "goodWhen": "down" にします
visuals-check-bad-money = 「{ $name }」は増えると悪い金額に見えます。そうなら "goodWhen": "down" にします
# Too many of something to tell apart
visuals-check-too-many = 色を繰り返さないため 8 個までです。小さいものは「その他」にまとめます
visuals-check-many-stats = { $count } 個あります。5 個以上は表のほうが読みやすいです
visuals-check-many-series = 系列が 5 を超えると色で見分けにくくなります
visuals-check-many-channels = 出どころが 5 を超えると色で見分けにくくなります
visuals-check-many-bars = 項目が { $count } 個あります。24 を超えると横軸のラベルが間引かれます
visuals-check-many-slices = 項目が { $count } 個あります。6 個以上は角度で見分けにくいので、bar-chart を勧めます
visuals-check-many-ranges = 期間の切替が 5 つ以上あると、ボタンが狭い画面に収まりません
visuals-check-many-points = 点が { $count } 個あります。{ $most } 個までにします
# Bars, slices and stages
visuals-check-key-twice = key「{ $key }」が重なっています
visuals-check-no-value = 値がないので 0 として描きます
visuals-check-no-series = series に無い key です（描きません）
visuals-check-negative-bars = 負の値が { $count } 個あります。棒グラフでは 0 として描かれるので、増減は文か表で伝えます
visuals-check-negative-as-zero = 負の値は 0 として描かれます
visuals-check-one-slice = 項目が 1 つだけです。割合を見せるなら、残りも項目にします
visuals-check-total-zero = 合計が 0 なので描けません
# { $stage }: the name of the stage before.
visuals-check-more-than-before = 前の段階（{ $stage }）より多いので、抜けた割合がマイナスになります。順に減る流れでなければ bar-chart を勧めます
# Lines over time
visuals-check-ranges = { "{" } "<期間>": [{ "{" } "date", "value" { "}" }] { "}" } で書きます
visuals-check-no-range = ranges に「{ $range }」が無いので、最初の期間を出します
visuals-check-point = { "{" } "label", "values": { "{" } "<id>": 数 { "}" } { "}" } で書きます
# A calendar of days
visuals-check-heatmap-unit = 数えているもの（「コミット」「セッション」）を unit に書くと、ツールチップが読みやすくなります
visuals-check-heatmap-long = 直近の 53 週だけを描きます
visuals-check-heatmap-short = 期間が 2 週間より短いと、ムラが見えません。bar-chart のほうが向きます
# The prices of a stock
visuals-check-candle = 高値が始値・終値より低いか、安値が始値・終値より高くなっています
visuals-check-more-candles = ほかにも { $count } 本、値の食い違う足があります
# Tables
visuals-check-many-columns = 列は { $count } つまでです
visuals-check-many-rows = 行は { $count } までです
visuals-check-many-cells = セルが { $count } 個あります。{ $most } 個までにします
visuals-check-format-unused = number・sparkline の列でないので、format は使われません
visuals-check-good-when-unused = delta の列でないので、goodWhen は使われません
visuals-check-no-column = columns に無い key です（出しません）
visuals-check-no-sort-column = columns に「{ $key }」が無いので、並べ替えずに出します
visuals-check-sort-sparkline = sparkline の列では並べ替えられません
# The whole of it. { $names }: the components there are, such as stat-card and bar-chart.
visuals-check-json-too-large = JSON が { $size } KB を超えています。点を減らすか、まとめます
visuals-check-json = JSON として読めません：{ $error }
visuals-check-json-trailing-comma = JSON として読めません（最後の要素の後ろの「,」を消します）
visuals-check-json-comment = JSON として読めません（JSON にコメントは書けません）
visuals-check-json-object = JSON のオブジェクト（{ "{" } … { "}" }）で書きます
visuals-check-no-component = 部品の名前が要ります（{ $names }）
visuals-check-unknown-component = 「{ $component }」という部品はありません（{ $names }）
# { $component }: the name of the component, which is not for replies.
visuals-check-live-line-chart = { $component }：値を流し続けるデータ源が要るので、返答では使えません（段階 3 で別に設計）。過去のデータなら interactive-area-chart を使います。
visuals-check-pull-to-refresh = { $component }：引っ張って取り直す操作の部品で、データを見せる部品ではありません。
visuals-check-version = 形の版は 1 です
visuals-check-title = 題（title）を付けると、何の図かが文を読まなくてもわかります
visuals-check-source = 数の出どころ（source）を書くと、読む人が確かめられます
visuals-check-key-unused = この部品では使わない項目です（無視します）
