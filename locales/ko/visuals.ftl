# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds }초
visuals-minutes-seconds = { $minutes }분 { $seconds }초
visuals-minutes = { $minutes }분
visuals-hours-minutes = { $hours }시간 { $minutes }분
visuals-hours = { $hours }시간

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = 표로 보기
visuals-hide-table = 표 닫기
visuals-copy-json = JSON 복사
visuals-json-copied = 복사됨
visuals-source = 출처:{ " " }
visuals-being-made = 차트를 준비하는 중…
visuals-being-made-named = 차트를 준비하는 중…({ $name })
visuals-not-drawn = 차트를 그리지 못했습니다
visuals-not-drawn-named = 차트를 그리지 못했습니다({ $name })
visuals-more-reasons = 그 외 { $count }개
visuals-show-block = 원본 블록 보기

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = 데이터 없음
visuals-too-little-data = 데이터 부족
visuals-total = 합계
visuals-unit = 개
visuals-trend = 추이
visuals-traffic = 유입
visuals-earnings = 수익
visuals-last-range = 최근{ " " }
visuals-share-of-total = 전체의 { $share }
visuals-point = { $number }번째 지점
visuals-nth = { $number }번째
visuals-since-previous-period = 이전 기간 대비
visuals-item = 항목
visuals-value = 값
visuals-previous-value = 이전 값
visuals-period = 기간
visuals-share = 비율
visuals-date = 날짜
visuals-interval = 구간
visuals-stage = 단계
visuals-count = 수
visuals-of-previous-stage = 이전 단계 대비
visuals-of-first-stage = 첫 단계 대비
visuals-revenue-source = 출처
visuals-amount = 금액
visuals-since-previous = 이전 기간 대비
visuals-open = 시가
visuals-high = 고가
visuals-low = 저가
visuals-close = 종가
visuals-volume = 거래량
visuals-conversion = 전체 전환율
visuals-biggest-drop = 최대 이탈:{ " " }
visuals-to-next-stage = 다음 단계까지

## A chart of the prices of a stock

visuals-candles-no-price = 데이터 없음
visuals-candles-as-of = { $date } 기준
visuals-candles-volume = { " " }· 거래량 { $volume }
visuals-candles-waiting = 데이터를 기다리는 중
visuals-candles-no-readout = OHLCV 데이터 없음
visuals-candles-loading = 데이터를 불러오는 중…
visuals-candles-error = 차트를 그릴 수 없습니다
visuals-candles-all = 전체
visuals-candles-zoom = 스크롤하여 확대/축소
visuals-candles-pan = 드래그하여 이동
visuals-candles-reset = 두 번 클릭하여 초기화
visuals-candles-reset-zoom = 확대/축소 초기화

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = 합계 { $total }
visuals-table-range = 기간 ‘{ $range }’의 표입니다(그 외: { $others })
visuals-table-latest = 전체 { $count }개 지점 중 최근 { $shown }개만
visuals-table-range-latest = 기간 ‘{ $range }’의 표입니다(그 외: { $others }). 전체 { $count }개 지점 중 최근 { $shown }개만
visuals-table-days = { $from } ~ { $to }: 합계 { $total }, { $count }일 활동(활동이 많은 상위 { $top }일의 표입니다)
visuals-table-tab = ‘{ $range }’의 표입니다
visuals-table-earnings = { $period }: 합계 { $total }
visuals-table-earnings-previous = { $period }: 합계 { $total }(이전 기간: { $previous })
visuals-table-bars = 전체 { $count }개 봉 중 최근 { $shown }개의 표입니다

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = 행 검색…
visuals-rows-count = { $count }개
visuals-rows-selected = { $count }개 선택됨
visuals-rows-clear-selection = 선택 해제
visuals-rows-default-order = 정렬: 기본 순서
visuals-rows-sort-by = 정렬: { $column }
visuals-rows-no-results = 결과 없음
visuals-rows-empty = 아직 아무것도 없습니다.
visuals-rows-no-matches = ‘{ $query }’에 해당하는 행이 없습니다.
visuals-rows-clear-search = 검색 지우기
visuals-rows-showing = { $total }개 중 { $shown }개 표시
visuals-rows-show-more = { $count }개 더 보기

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = 문자열이 필요합니다.
visuals-check-text = 비어 있지 않은 문자열이어야 합니다.
visuals-check-number-missing = 숫자가 필요합니다.
visuals-check-number = 숫자여야 합니다.
visuals-check-number-quoted = 숫자를 문자열로 작성했습니다. 따옴표를 제거하세요.
visuals-check-number-from-zero = 0 이상의 숫자여야 합니다.
visuals-check-amount = 0 이상이어야 합니다.
visuals-check-negative = 음수 값은 사용할 수 없습니다.
visuals-check-text-or-number = 문자열 또는 숫자여야 합니다.
visuals-check-flag = true 또는 false여야 합니다.
visuals-check-list-missing = 배열이 필요합니다.
visuals-check-list = 배열이어야 합니다.
visuals-check-list-short = 항목이 { $count }개 이상 필요합니다.
visuals-check-numbers = 숫자 배열이어야 합니다.
visuals-check-texts = 문자열 배열이어야 합니다.
visuals-check-object = 객체여야 합니다.
visuals-check-shape = { $shape } 형식으로 작성해야 합니다.
visuals-check-one-of = 다음 중 하나여야 합니다: { $values }.
visuals-check-unit = 8자 이하의 문자열이어야 합니다.
visuals-check-currency = JPY나 USD 같은 ISO 4217의 세 글자 코드여야 합니다.
visuals-check-currency-unused = style이 currency가 아니므로 통화는 사용되지 않습니다.
visuals-check-digits = 0~6의 정수여야 합니다.
visuals-check-sorted = 날짜순으로 정렬했습니다.
visuals-check-same-date = 중복된 날짜가 { $count }개 있어 뒤에 나온 것을 남겼습니다.
visuals-check-trend-short = 숫자가 { $count }개 미만이므로 작은 선은 그려지지 않습니다.
visuals-check-trend-labels = 항목 수가 trend와 같아야 합니다.
visuals-check-trend-missing = 추이를 나타내는 숫자 배열이 필요합니다.
visuals-check-bad-metric = ‘{ $name }’은(는) 늘어날수록 나쁜 지표로 보입니다. 그렇다면 "goodWhen": "down"으로 설정하세요.
visuals-check-bad-amount = ‘{ $name }’은(는) 늘어날수록 나쁜 수치로 보입니다. 그렇다면 "goodWhen": "down"으로 설정하세요.
visuals-check-bad-money = ‘{ $name }’은(는) 늘어날수록 나쁜 금액으로 보입니다. 그렇다면 "goodWhen": "down"으로 설정하세요.
visuals-check-too-many = 같은 색을 두 번 쓰지 않도록 8개까지만 사용할 수 있습니다. 작은 항목은 ‘기타’로 묶으세요.
visuals-check-many-stats = { $count }개 있습니다. 5개 이상은 표가 더 읽기 쉽습니다.
visuals-check-many-series = 계열이 5개를 넘으면 색으로 구분하기 어렵습니다.
visuals-check-many-channels = 출처가 5개를 넘으면 색으로 구분하기 어렵습니다.
visuals-check-many-bars = 항목이 { $count }개 있습니다. 24개를 넘으면 가로축의 레이블이 일부 생략됩니다.
visuals-check-many-slices = 항목이 { $count }개 있습니다. 6개 이상은 각도로 구분하기 어려우므로 bar-chart를 권장합니다.
visuals-check-many-ranges = 기간이 5개 이상이면 버튼이 좁은 화면에 다 들어가지 않습니다.
visuals-check-many-points = 지점이 { $count }개 있습니다. 최대 { $most }개까지 가능합니다.
visuals-check-key-twice = ‘{ $key }’ key가 중복됩니다.
visuals-check-no-value = 값이 없으므로 0으로 그립니다.
visuals-check-no-series = series에 없는 key이므로 그리지 않습니다.
visuals-check-negative-bars = 음수 값이 { $count }개 있습니다. 막대 차트에서는 0으로 그려지므로 증감은 글이나 표로 전달하세요.
visuals-check-negative-as-zero = 음수 값은 0으로 그려집니다.
visuals-check-one-slice = 항목이 1개뿐입니다. 비율을 보여 주려면 나머지도 항목으로 추가하세요.
visuals-check-total-zero = 합계가 0이므로 그릴 수 없습니다.
visuals-check-more-than-before = 이전 단계({ $stage })보다 많아 이탈률이 음수가 됩니다. 단계마다 줄어드는 흐름이 아니라면 bar-chart를 권장합니다.
visuals-check-ranges = { "{" } "<기간>": [{ "{" } "date", "value" { "}" }] { "}" } 형식으로 작성해야 합니다.
visuals-check-no-range = ranges에 ‘{ $range }’ 기간이 없으므로 첫 번째 기간을 표시합니다.
visuals-check-point = { "{" } "label", "values": { "{" } "<id>": 숫자 { "}" } { "}" } 형식으로 작성해야 합니다.
visuals-check-heatmap-unit = unit에 세는 대상(‘커밋’, ‘세션’ 등)을 적으면 툴팁이 더 읽기 쉬워집니다.
visuals-check-heatmap-long = 최근 53주만 그립니다.
visuals-check-heatmap-short = 기간이 2주보다 짧으면 패턴이 보이지 않습니다. bar-chart를 권장합니다.
visuals-check-candle = 고가가 시가나 종가보다 낮거나, 저가가 시가나 종가보다 높습니다.
visuals-check-more-candles = 값이 서로 맞지 않는 봉이 { $count }개 더 있습니다.
visuals-check-many-columns = 열은 { $count }개까지 가능합니다.
visuals-check-many-rows = 행은 { $count }개까지 가능합니다.
visuals-check-many-cells = 셀이 { $count }개 있습니다. 최대 { $most }개까지 가능합니다.
visuals-check-format-unused = number나 sparkline 열이 아니므로 format은 사용되지 않습니다.
visuals-check-good-when-unused = delta 열이 아니므로 goodWhen은 사용되지 않습니다.
visuals-check-no-column = columns에 없는 key이므로 표시하지 않습니다.
visuals-check-no-sort-column = columns에 ‘{ $key }’ 열이 없으므로 정렬하지 않고 표시합니다.
visuals-check-sort-sparkline = sparkline 열로는 정렬할 수 없습니다.
visuals-check-json-too-large = JSON이 { $size } KB를 넘습니다. 지점을 줄이거나 묶으세요.
visuals-check-json = JSON으로 읽을 수 없습니다: { $error }
visuals-check-json-trailing-comma = JSON으로 읽을 수 없습니다. 마지막 요소 뒤의 ‘,’를 제거하세요.
visuals-check-json-comment = JSON으로 읽을 수 없습니다. JSON에는 주석을 쓸 수 없습니다.
visuals-check-json-object = JSON 객체({ "{" } … { "}" })여야 합니다.
visuals-check-no-component = 컴포넌트 이름이 필요합니다({ $names }).
visuals-check-unknown-component = ‘{ $component }’ 컴포넌트는 없습니다({ $names }).
visuals-check-live-line-chart = { $component }: 값을 계속 보내는 데이터 소스가 필요하므로 응답에서는 사용할 수 없습니다(3단계에서 별도로 설계). 과거 데이터에는 interactive-area-chart를 사용하세요.
visuals-check-pull-to-refresh = { $component }: 당겨서 새로 고치는 컴포넌트이며, 데이터를 보여 주는 컴포넌트가 아닙니다.
visuals-check-version = 형식의 버전은 1입니다.
visuals-check-title = 제목(title)을 붙이면 글을 읽지 않아도 무슨 차트인지 알 수 있습니다.
visuals-check-source = 숫자의 출처(source)를 적으면 읽는 사람이 확인할 수 있습니다.
visuals-check-key-unused = 이 컴포넌트에서 사용하지 않는 항목이므로 무시합니다.
