# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } с
visuals-minutes-seconds = { $minutes } мин { $seconds } с
visuals-minutes = { $minutes } мин
visuals-hours-minutes = { $hours } ч { $minutes } мин
visuals-hours = { $hours } ч

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Показать таблицу
visuals-hide-table = Скрыть таблицу
visuals-copy-json = Копировать JSON
visuals-json-copied = Скопировано
visuals-source = Источник:{ " " }
visuals-being-made = Подготовка диаграммы…
visuals-being-made-named = Подготовка диаграммы… ({ $name })
visuals-not-drawn = Не удалось построить диаграмму
visuals-not-drawn-named = Не удалось построить диаграмму ({ $name })
visuals-more-reasons = Ещё { $count }
visuals-show-block = Показать исходный блок

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Нет данных
visuals-too-little-data = Недостаточно данных
visuals-total = Всего
visuals-unit = шт.
visuals-trend = Динамика
visuals-traffic = Трафик
visuals-earnings = Доход
visuals-last-range = за{ " " }
visuals-share-of-total = { $share } от общего
visuals-point = Точка { $number }
visuals-nth = Точка { $number }
visuals-since-previous-period = к предыдущему периоду
visuals-item = Элемент
visuals-value = Значение
visuals-previous-value = Предыдущее
visuals-period = Период
visuals-share = Доля
visuals-date = Дата
visuals-interval = Интервал
visuals-stage = Этап
visuals-count = Количество
visuals-of-previous-stage = От предыдущего
visuals-of-first-stage = От первого
visuals-revenue-source = Источник
visuals-amount = Сумма
visuals-since-previous = К предыдущему
visuals-open = Откр.
visuals-high = Макс.
visuals-low = Мин.
visuals-close = Закр.
visuals-volume = Объём
visuals-conversion = общая конверсия
visuals-biggest-drop = Самая большая потеря:{ " " }
visuals-to-next-stage = До следующего этапа

## A chart of the prices of a stock

visuals-candles-no-price = Нет данных
visuals-candles-as-of = На { $date }
visuals-candles-volume = { " " }· Объём { $volume }
visuals-candles-waiting = Ожидание данных
visuals-candles-no-readout = Нет данных OHLCV
visuals-candles-loading = Загрузка данных…
visuals-candles-error = Не удаётся построить график
visuals-candles-all = Всё
visuals-candles-zoom = Прокрутка — масштаб
visuals-candles-pan = Перетаскивание — сдвиг
visuals-candles-reset = Двойной щелчок — сброс
visuals-candles-reset-zoom = Сбросить масштаб

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Всего { $total }
visuals-table-range = В таблице период «{ $range }» (другие: { $others })
visuals-table-latest = Только последние точки: { $shown } из { $count }
visuals-table-range-latest = В таблице период «{ $range }» (другие: { $others }), только последние точки: { $shown } из { $count }
visuals-table-days = { $from } – { $to }: всего { $total }, активность в течение { $count ->
    [one] { $count } дня
    [few] { $count } дней
    [many] { $count } дней
   *[other] { $count } дней
} (в таблице — самые активные дни: { $top })
visuals-table-tab = В таблице «{ $range }»
visuals-table-earnings = { $period }: всего { $total }
visuals-table-earnings-previous = { $period }: всего { $total } (предыдущий период: { $previous })
visuals-table-bars = В таблице последние свечи: { $shown } из { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Поиск строк…
visuals-rows-count = { $count ->
    [one] { $count } строка
    [few] { $count } строки
    [many] { $count } строк
   *[other] { $count } строк
}
visuals-rows-selected = Выбрано: { $count }
visuals-rows-clear-selection = Снять
visuals-rows-default-order = Сортировка: по умолчанию
visuals-rows-sort-by = Сортировка: { $column }
visuals-rows-no-results = Нет результатов
visuals-rows-empty = Здесь пока ничего нет.
visuals-rows-no-matches = Нет строк по запросу «{ $query }».
visuals-rows-clear-search = Очистить поиск
visuals-rows-showing = Показано { $shown } из { $total }
visuals-rows-show-more = Показать ещё { $count }

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Нужна строка.
visuals-check-text = Должна быть непустая строка.
visuals-check-number-missing = Нужно число.
visuals-check-number = Должно быть число.
visuals-check-number-quoted = Это число записано строкой. Уберите кавычки.
visuals-check-number-from-zero = Должно быть число не меньше 0.
visuals-check-amount = Должно быть не меньше 0.
visuals-check-negative = Отрицательные значения не допускаются.
visuals-check-text-or-number = Должна быть строка или число.
visuals-check-flag = Должно быть true или false.
visuals-check-list-missing = Нужен массив.
visuals-check-list = Должен быть массив.
visuals-check-list-short = { $count ->
    [one] Нужен хотя бы { $count } элемент.
    [few] Нужно хотя бы { $count } элемента.
    [many] Нужно хотя бы { $count } элементов.
   *[other] Нужно хотя бы { $count } элементов.
}
visuals-check-numbers = Должен быть массив чисел.
visuals-check-texts = Должен быть массив строк.
visuals-check-object = Должен быть объект.
visuals-check-shape = Нужно записать в виде { $shape }.
visuals-check-one-of = Допустимые значения: { $values }.
visuals-check-unit = Должна быть строка не длиннее 8 символов.
visuals-check-currency = Должен быть трёхбуквенный код ISO 4217, например JPY или USD.
visuals-check-currency-unused = Валюта не используется, потому что style — не currency.
visuals-check-digits = Должно быть целое число от 0 до 6.
visuals-check-sorted = Отсортировано по дате.
visuals-check-same-date = { $count ->
    [one] Повторялась { $count } дата, оставлена более поздняя запись.
    [few] Повторялись { $count } даты, оставлены более поздние записи.
    [many] Повторялось { $count } дат, оставлены более поздние записи.
   *[other] Повторялось { $count } дат, оставлены более поздние записи.
}
visuals-check-trend-short = Маленькая линия не рисуется: чисел меньше { $count }.
visuals-check-trend-labels = Элементов должно быть столько же, сколько в trend.
visuals-check-trend-missing = Нужен массив чисел для динамики.
visuals-check-bad-metric = Похоже, рост показателя «{ $name }» — это плохо. Если так, укажите "goodWhen": "down".
visuals-check-bad-amount = Похоже, рост количества «{ $name }» — это плохо. Если так, укажите "goodWhen": "down".
visuals-check-bad-money = Похоже, рост суммы «{ $name }» — это плохо. Если так, укажите "goodWhen": "down".
visuals-check-too-many = Допускается до 8, чтобы цвета не повторялись. Объедините мелкие в «Другое».
visuals-check-many-stats = Сейчас их { $count }. 5 и больше удобнее читать в таблице.
visuals-check-many-series = Больше 5 рядов трудно различить по цвету.
visuals-check-many-channels = Больше 5 источников трудно различить по цвету.
visuals-check-many-bars = Элементов: { $count }. Если их больше 24, часть подписей под диаграммой пропускается.
visuals-check-many-slices = Элементов: { $count }. Углы 6 и более секторов трудно различить, лучше подойдёт bar-chart.
visuals-check-many-ranges = Кнопки 5 и более периодов не помещаются на узком экране.
visuals-check-many-points = Точек: { $count }. Максимум — { $most }.
visuals-check-key-twice = Ключ «{ $key }» повторяется.
visuals-check-no-value = Рисуется как 0, потому что значения нет.
visuals-check-no-series = Этого ключа нет в series, поэтому он не рисуется.
visuals-check-negative-bars = { $count ->
    [one] Есть { $count } отрицательное значение.
    [few] Есть { $count } отрицательных значения.
    [many] Есть { $count } отрицательных значений.
   *[other] Есть { $count } отрицательных значений.
} Столбчатая диаграмма рисует их как 0, поэтому рост и падение покажите текстом или таблицей.
visuals-check-negative-as-zero = Отрицательные значения рисуются как 0.
visuals-check-one-slice = Элемент только один. Чтобы показать долю, добавьте остаток отдельным элементом.
visuals-check-total-zero = Построить нельзя: сумма равна 0.
visuals-check-more-than-before = Это больше предыдущего этапа ({ $stage }), поэтому доля потерь отрицательная. Если значения не убывают от этапа к этапу, лучше подойдёт bar-chart.
visuals-check-ranges = Нужно записать в виде { "{" } "<период>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = Периода «{ $range }» нет в ranges, поэтому показан первый.
visuals-check-point = Нужно записать в виде { "{" } "label", "values": { "{" } "<id>": число { "}" } { "}" }.
visuals-check-heatmap-unit = Подсказки понятнее, если в unit указано, что считается, например «коммитов» или «сеансов».
visuals-check-heatmap-long = Рисуются только последние 53 недели.
visuals-check-heatmap-short = За период меньше 2 недель закономерность не видна. Лучше подойдёт bar-chart.
visuals-check-candle = Максимум ниже цены открытия или закрытия либо минимум выше одной из них.
visuals-check-more-candles = { $count ->
    [one] Цены не сходятся ещё у { $count } свечи.
    [few] Цены не сходятся ещё у { $count } свечей.
    [many] Цены не сходятся ещё у { $count } свечей.
   *[other] Цены не сходятся ещё у { $count } свечей.
}
visuals-check-many-columns = Столбцов может быть не больше { $count }.
visuals-check-many-rows = Строк может быть не больше { $count }.
visuals-check-many-cells = Ячеек: { $count }. Максимум — { $most }.
visuals-check-format-unused = format не используется, потому что это не столбец number или sparkline.
visuals-check-good-when-unused = goodWhen не используется, потому что это не столбец delta.
visuals-check-no-column = Этого ключа нет в columns, поэтому он не показан.
visuals-check-no-sort-column = Ключа «{ $key }» нет в columns, поэтому строки не сортируются.
visuals-check-sort-sparkline = По столбцу sparkline нельзя сортировать.
visuals-check-json-too-large = JSON больше { $size } КБ. Уменьшите число точек или сгруппируйте их.
visuals-check-json = Не удаётся прочитать как JSON: { $error }
visuals-check-json-trailing-comma = Не удаётся прочитать как JSON. Уберите «,» после последнего элемента.
visuals-check-json-comment = Не удаётся прочитать как JSON. В JSON не может быть комментариев.
visuals-check-json-object = Должен быть объект JSON ({ "{" } … { "}" }).
visuals-check-no-component = Нужно имя компонента ({ $names }).
visuals-check-unknown-component = Компонента «{ $component }» нет ({ $names }).
visuals-check-live-line-chart = { $component }: нельзя использовать в ответе, потому что нужен источник, который постоянно присылает данные (будет спроектирован отдельно, на этапе 3). Для прошлых данных используйте interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: этот компонент нужен, чтобы обновлять потягиванием вниз, а не чтобы показывать данные.
visuals-check-version = Версия формата — 1.
visuals-check-title = С заголовком сразу понятно, что показывает диаграмма, даже без чтения текста.
visuals-check-source = Если указать источник чисел, читатели смогут их проверить.
visuals-check-key-unused = Этот компонент не использует это поле, поэтому оно пропущено.
