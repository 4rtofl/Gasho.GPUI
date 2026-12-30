# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } с
visuals-minutes-seconds = { $minutes } хв { $seconds } с
visuals-minutes = { $minutes } хв
visuals-hours-minutes = { $hours } год { $minutes } хв
visuals-hours = { $hours } год

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Показати таблицю
visuals-hide-table = Сховати таблицю
visuals-copy-json = Копіювати JSON
visuals-json-copied = Скопійовано
visuals-source = Джерело:{ " " }
visuals-being-made = Підготовка діаграми…
visuals-being-made-named = Підготовка діаграми… ({ $name })
visuals-not-drawn = Не вдалося побудувати діаграму
visuals-not-drawn-named = Не вдалося побудувати діаграму ({ $name })
visuals-more-reasons = Ще { $count }
visuals-show-block = Показати початковий блок

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Немає даних
visuals-too-little-data = Замало даних
visuals-total = Усього
visuals-unit = елементів
visuals-trend = Тенденція
visuals-traffic = Трафік
visuals-earnings = Дохід
visuals-last-range = останні{ " " }
visuals-share-of-total = { $share } від загалу
visuals-point = Точка { $number }
visuals-nth = Точка { $number }
visuals-since-previous-period = порівняно з попереднім періодом
visuals-item = Елемент
visuals-value = Значення
visuals-previous-value = Попереднє
visuals-period = Період
visuals-share = Частка
visuals-date = Дата
visuals-interval = Інтервал
visuals-stage = Етап
visuals-count = Кількість
visuals-of-previous-stage = Від попереднього
visuals-of-first-stage = Від першого
visuals-revenue-source = Джерело
visuals-amount = Сума
visuals-since-previous = Проти попереднього
visuals-open = Відкр.
visuals-high = Макс.
visuals-low = Мін.
visuals-close = Закр.
visuals-volume = Обсяг
visuals-conversion = загальна конверсія
visuals-biggest-drop = Найбільша втрата:{ " " }
visuals-to-next-stage = До наступного етапу

## A chart of the prices of a stock

visuals-candles-no-price = Немає даних
visuals-candles-as-of = Станом на { $date }
visuals-candles-volume = { " " }· Обсяг { $volume }
visuals-candles-waiting = Очікування даних
visuals-candles-no-readout = Немає даних OHLCV
visuals-candles-loading = Завантаження даних…
visuals-candles-error = Не вдається побудувати діаграму
visuals-candles-all = Увесь
visuals-candles-zoom = Прокрутіть, щоб збільшити
visuals-candles-pan = Перетягніть, щоб зсунути
visuals-candles-reset = Двічі клацніть, щоб скинути
visuals-candles-reset-zoom = Скинути масштаб

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Усього { $total }
visuals-table-range = У таблиці — період «{ $range }» (інші: { $others })
visuals-table-latest = Лише останні { $shown } з { $count } точок
visuals-table-range-latest = У таблиці — період «{ $range }» (інші: { $others }), лише останні { $shown } з { $count } точок
visuals-table-days = { $from } – { $to }: усього { $total }, активних днів — { $count } (у таблиці — { $top } найактивніших)
visuals-table-tab = У таблиці — «{ $range }»
visuals-table-earnings = { $period }: усього { $total }
visuals-table-earnings-previous = { $period }: усього { $total } (попередній період: { $previous })
visuals-table-bars = У таблиці — останні { $shown } з { $count } свічок

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Пошук рядків…
visuals-rows-count = { $count ->
    [one] { $count } рядок
    [few] { $count } рядки
    [many] { $count } рядків
   *[other] { $count } рядків
}
visuals-rows-selected = Вибрано: { $count }
visuals-rows-clear-selection = Зняти вибір
visuals-rows-default-order = Сортування: типовий порядок
visuals-rows-sort-by = Сортування: { $column }
visuals-rows-no-results = Нічого не знайдено
visuals-rows-empty = Тут ще нічого немає.
visuals-rows-no-matches = Немає рядків, що відповідають запиту «{ $query }».
visuals-rows-clear-search = Очистити пошук
visuals-rows-showing = Показано { $shown } з { $total }
visuals-rows-show-more = Показати ще { $count }

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Потрібен рядок тексту.
visuals-check-text = Має бути непорожнім рядком тексту.
visuals-check-number-missing = Потрібне число.
visuals-check-number = Має бути числом.
visuals-check-number-quoted = Це число записано як рядок. Приберіть лапки.
visuals-check-number-from-zero = Має бути числом, не меншим за 0.
visuals-check-amount = Має бути не менше ніж 0.
visuals-check-negative = Не може мати від’ємних значень.
visuals-check-text-or-number = Має бути рядком тексту або числом.
visuals-check-flag = Має бути true або false.
visuals-check-list-missing = Потрібен масив.
visuals-check-list = Має бути масивом.
visuals-check-list-short = { $count ->
    [one] Потрібен щонайменше { $count } елемент.
    [few] Потрібно щонайменше { $count } елементи.
    [many] Потрібно щонайменше { $count } елементів.
   *[other] Потрібно щонайменше { $count } елементів.
}
visuals-check-numbers = Має бути масивом чисел.
visuals-check-texts = Має бути масивом рядків тексту.
visuals-check-object = Має бути об’єктом.
visuals-check-shape = Має бути записано у вигляді { $shape }.
visuals-check-one-of = Має бути одним із цих значень: { $values }.
visuals-check-unit = Має бути рядком тексту до 8 символів.
visuals-check-currency = Має бути трилітерним кодом ISO 4217, наприклад JPY чи USD.
visuals-check-currency-unused = Валюта не використовується, бо style — не currency.
visuals-check-digits = Має бути цілим числом від 0 до 6.
visuals-check-sorted = Відсортовано за датою.
visuals-check-same-date = { $count ->
    [one] { $count } дата повторювалася, тож залишено пізніший запис.
    [few] { $count } дати повторювалися, тож залишено пізніші записи.
    [many] { $count } дат повторювалися, тож залишено пізніші записи.
   *[other] { $count } дат повторювалися, тож залишено пізніші записи.
}
visuals-check-trend-short = Маленької лінії немає, бо чисел менше ніж { $count }.
visuals-check-trend-labels = Має містити стільки ж елементів, скільки й trend.
visuals-check-trend-missing = Потрібен масив чисел для тенденції.
visuals-check-bad-metric = Схоже, «{ $name }» — це показник, зростання якого небажане. Якщо так, задайте "goodWhen": "down".
visuals-check-bad-amount = Схоже, «{ $name }» — це кількість, зростання якої небажане. Якщо так, задайте "goodWhen": "down".
visuals-check-bad-money = Схоже, «{ $name }» — це грошова сума, зростання якої небажане. Якщо так, задайте "goodWhen": "down".
visuals-check-too-many = Може бути до 8, щоб кольори не повторювалися. Малі об’єднайте в «Інше».
visuals-check-many-stats = Їх { $count }. Якщо їх 5 або більше, їх легше читати в таблиці.
visuals-check-many-series = Понад 5 рядів даних важко розрізнити за кольором.
visuals-check-many-channels = Понад 5 джерел важко розрізнити за кольором.
visuals-check-many-bars = Елементів: { $count }. Якщо їх понад 24, частину підписів під діаграмою буде пропущено.
visuals-check-many-slices = Елементів: { $count }. Якщо їх 6 або більше, кути важко розрізнити, тож краще підійде bar-chart.
visuals-check-many-ranges = Кнопки для 5 або більше періодів не вміщаються на вузькому екрані.
visuals-check-many-points = Точок: { $count }. Максимум — { $most }.
visuals-check-key-twice = Ключ «{ $key }» використано двічі.
visuals-check-no-value = Показано як 0, бо значення немає.
visuals-check-no-series = Цього ключа немає в series, тож його не показано.
visuals-check-negative-bars = Від’ємних значень: { $count }. Стовпчаста діаграма показує їх як 0, тож приріст і спад подайте текстом або в таблиці.
visuals-check-negative-as-zero = Від’ємні значення показано як 0.
visuals-check-one-slice = Є лише 1 елемент. Щоб показати частку, додайте решту як ще один елемент.
visuals-check-total-zero = Не вдається побудувати, бо сума дорівнює 0.
visuals-check-more-than-before = Це більше, ніж на попередньому етапі ({ $stage }), тож частка втрат від’ємна. Якщо значення не зменшується на кожному етапі, краще підійде bar-chart.
visuals-check-ranges = Має бути записано у вигляді { "{" } "<період>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = «{ $range }» немає в ranges, тож показано перший період.
visuals-check-point = Має бути записано у вигляді { "{" } "label", "values": { "{" } "<id>": число { "}" } { "}" }.
visuals-check-heatmap-unit = Підказки легше читати, коли в unit указано, що саме пораховано, наприклад «коміти» чи «сеанси».
visuals-check-heatmap-long = Показано лише останні 53 тижні.
visuals-check-heatmap-short = Якщо період коротший за 2 тижні, закономірностей не видно. Краще підійде bar-chart.
visuals-check-candle = Максимум нижчий за ціну відкриття чи закриття або мінімум вищий за одну з них.
visuals-check-more-candles = { $count ->
    [one] Ціни ще { $count } свічки теж не узгоджуються.
    [few] Ціни ще { $count } свічок теж не узгоджуються.
    [many] Ціни ще { $count } свічок теж не узгоджуються.
   *[other] Ціни ще { $count } свічок теж не узгоджуються.
}
visuals-check-many-columns = Може бути до { $count } стовпців.
visuals-check-many-rows = Може бути до { $count } рядків.
visuals-check-many-cells = Клітинок: { $count }. Максимум — { $most }.
visuals-check-format-unused = format не використовується, бо це не стовпець number чи sparkline.
visuals-check-good-when-unused = goodWhen не використовується, бо це не стовпець delta.
visuals-check-no-column = Цього ключа немає в columns, тож його не показано.
visuals-check-no-sort-column = «{ $key }» немає в columns, тож рядки не відсортовано.
visuals-check-sort-sparkline = Не можна сортувати за стовпцем sparkline.
visuals-check-json-too-large = JSON перевищує { $size } КБ. Зменште кількість точок або згрупуйте їх.
visuals-check-json = Не вдається прочитати як JSON: { $error }
visuals-check-json-trailing-comma = Не вдається прочитати як JSON. Приберіть «,» після останнього елемента.
visuals-check-json-comment = Не вдається прочитати як JSON. У JSON не може бути коментарів.
visuals-check-json-object = Має бути об’єктом JSON ({ "{" } … { "}" }).
visuals-check-no-component = Потрібна назва компонента ({ $names }).
visuals-check-unknown-component = Немає компонента «{ $component }» ({ $names }).
visuals-check-live-line-chart = { $component }: не можна використати у відповіді, бо потрібне джерело, яке постійно надсилає дані (буде спроєктовано окремо, на етапі 3). Для минулих даних використовуйте interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: це для оновлення потягуванням униз, а не для показу даних.
visuals-check-version = Версія формату — 1.
visuals-check-title = Із заголовком (title) зрозуміло, що показує діаграма, навіть без читання тексту.
visuals-check-source = Якщо вказати джерело чисел (source), читачі зможуть їх перевірити.
visuals-check-key-unused = Цей компонент цього не використовує, тож його проігноровано.
