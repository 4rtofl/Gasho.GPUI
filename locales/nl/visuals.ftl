# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } sec
visuals-minutes-seconds = { $minutes } min { $seconds } sec
visuals-minutes = { $minutes } min
visuals-hours-minutes = { $hours } uur { $minutes } min
visuals-hours = { $hours } uur

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Tabel tonen
visuals-hide-table = Tabel verbergen
visuals-copy-json = JSON kopiëren
visuals-json-copied = Gekopieerd
visuals-source = Bron:{ " " }
visuals-being-made = Grafiek voorbereiden…
visuals-being-made-named = Grafiek voorbereiden… ({ $name })
visuals-not-drawn = Kon de grafiek niet tekenen
visuals-not-drawn-named = Kon de grafiek niet tekenen ({ $name })
visuals-more-reasons = Nog { $count }
visuals-show-block = Oorspronkelijk blok tonen

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Geen gegevens
visuals-too-little-data = Te weinig gegevens
visuals-total = Totaal
visuals-unit = items
visuals-trend = Trend
visuals-traffic = Verkeer
visuals-earnings = Inkomsten
visuals-last-range = laatste{ " " }
visuals-share-of-total = { $share } van het totaal
visuals-point = Punt { $number }
visuals-nth = Punt { $number }
visuals-since-previous-period = t.o.v. vorige periode
visuals-item = Item
visuals-value = Waarde
visuals-previous-value = Vorige
visuals-period = Periode
visuals-share = Aandeel
visuals-date = Datum
visuals-interval = Interval
visuals-stage = Fase
visuals-count = Aantal
visuals-of-previous-stage = Van vorige
visuals-of-first-stage = Van eerste
visuals-revenue-source = Bron
visuals-amount = Bedrag
visuals-since-previous = T.o.v. vorige
visuals-open = Open
visuals-high = Hoog
visuals-low = Laag
visuals-close = Slot
visuals-volume = Volume
visuals-conversion = totale conversie
visuals-biggest-drop = Grootste uitval:{ " " }
visuals-to-next-stage = Naar volgende fase

## A chart of the prices of a stock

visuals-candles-no-price = Geen gegevens
visuals-candles-as-of = Per { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = Wachten op gegevens
visuals-candles-no-readout = Geen OHLCV-gegevens
visuals-candles-loading = Gegevens laden…
visuals-candles-error = Kan de grafiek niet tekenen
visuals-candles-all = Alles
visuals-candles-zoom = Scrol om te zoomen
visuals-candles-pan = Sleep om te verschuiven
visuals-candles-reset = Dubbelklik om te herstellen
visuals-candles-reset-zoom = Zoom herstellen

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Totaal { $total }
visuals-table-range = De tabel toont de periode “{ $range }” (andere: { $others })
visuals-table-latest = Alleen de laatste { $shown } van { $count } punten
visuals-table-range-latest = De tabel toont de periode “{ $range }” (andere: { $others }), alleen de laatste { $shown } van { $count } punten
visuals-table-days = { $from } – { $to }: totaal { $total }, actief op { $count ->
    [one] { $count } dag
   *[other] { $count } dagen
} (de tabel toont de { $top } drukste dagen)
visuals-table-tab = De tabel toont “{ $range }”
visuals-table-earnings = { $period }: totaal { $total }
visuals-table-earnings-previous = { $period }: totaal { $total } (vorige periode: { $previous })
visuals-table-bars = De tabel toont de laatste { $shown } van { $count } staven

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Rijen zoeken…
visuals-rows-count = { $count ->
    [one] { $count } rij
   *[other] { $count } rijen
}
visuals-rows-selected = { $count } geselecteerd
visuals-rows-clear-selection = Deselecteren
visuals-rows-default-order = Sorteren: standaardvolgorde
visuals-rows-sort-by = Sorteren: { $column }
visuals-rows-no-results = Geen resultaten
visuals-rows-empty = Er is hier nog niets.
visuals-rows-no-matches = Geen rijen gevonden voor “{ $query }”.
visuals-rows-clear-search = Zoekopdracht wissen
visuals-rows-showing = { $shown } van { $total } getoond
visuals-rows-show-more = Nog { $count } tonen

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Een string is verplicht.
visuals-check-text = Moet een niet-lege string zijn.
visuals-check-number-missing = Een getal is verplicht.
visuals-check-number = Moet een getal zijn.
visuals-check-number-quoted = Dit getal is als string geschreven. Verwijder de aanhalingstekens.
visuals-check-number-from-zero = Moet een getal van 0 of hoger zijn.
visuals-check-amount = Moet 0 of hoger zijn.
visuals-check-negative = Negatieve waarden zijn niet toegestaan.
visuals-check-text-or-number = Moet een string of een getal zijn.
visuals-check-flag = Moet true of false zijn.
visuals-check-list-missing = Een array is verplicht.
visuals-check-list = Moet een array zijn.
visuals-check-list-short = { $count ->
    [one] Er is minstens { $count } item nodig.
   *[other] Er zijn minstens { $count } items nodig.
}
visuals-check-numbers = Moet een array van getallen zijn.
visuals-check-texts = Moet een array van strings zijn.
visuals-check-object = Moet een object zijn.
visuals-check-shape = Moet worden geschreven als { $shape }.
visuals-check-one-of = Moet een van deze zijn: { $values }.
visuals-check-unit = Moet een string van maximaal 8 tekens zijn.
visuals-check-currency = Moet een ISO 4217-code van drie letters zijn, zoals JPY of USD.
visuals-check-currency-unused = De valuta wordt niet gebruikt, omdat style niet currency is.
visuals-check-digits = Moet een geheel getal van 0–6 zijn.
visuals-check-sorted = Gesorteerd op datum.
visuals-check-same-date = { $count ->
    [one] { $count } datum kwam dubbel voor, dus de laatste is behouden.
   *[other] { $count } datums kwamen dubbel voor, dus de laatste zijn behouden.
}
visuals-check-trend-short = De kleine lijn wordt niet getekend, omdat er minder dan { $count } getallen zijn.
visuals-check-trend-labels = Moet evenveel items hebben als trend.
visuals-check-trend-missing = Een array van getallen voor de trend is verplicht.
visuals-check-bad-metric = “{ $name }” lijkt een meetwaarde waarbij een stijging slecht is. Zo ja, stel dan "goodWhen": "down" in.
visuals-check-bad-amount = “{ $name }” lijkt een hoeveelheid waarbij een stijging slecht is. Zo ja, stel dan "goodWhen": "down" in.
visuals-check-bad-money = “{ $name }” lijkt een bedrag waarbij een stijging slecht is. Zo ja, stel dan "goodWhen": "down" in.
visuals-check-too-many = Maximaal 8, zodat geen kleur twee keer voorkomt. Voeg de kleine samen als “Overig”.
visuals-check-many-stats = Er zijn er { $count }. Vanaf 5 zijn ze makkelijker te lezen in een tabel.
visuals-check-many-series = Meer dan 5 reeksen zijn moeilijk op kleur te onderscheiden.
visuals-check-many-channels = Meer dan 5 bronnen zijn moeilijk op kleur te onderscheiden.
visuals-check-many-bars = Er zijn { $count } items. Bij meer dan 24 worden sommige labels onder de grafiek weggelaten.
visuals-check-many-slices = Er zijn { $count } items. Vanaf 6 zijn de hoeken moeilijk te onderscheiden, dus bar-chart is een betere keuze.
visuals-check-many-ranges = De knoppen van 5 of meer perioden passen niet op een smal scherm.
visuals-check-many-points = Er zijn { $count } punten. Het maximum is { $most }.
visuals-check-key-twice = De key “{ $key }” wordt twee keer gebruikt.
visuals-check-no-value = Getekend als 0, omdat er geen waarde is.
visuals-check-no-series = Deze key staat niet in series en wordt dus niet getekend.
visuals-check-negative-bars = { $count ->
    [one] Er is { $count } negatieve waarde.
   *[other] Er zijn { $count } negatieve waarden.
} Een staafdiagram tekent die als 0, dus toon stijgingen en dalingen in tekst of een tabel.
visuals-check-negative-as-zero = Negatieve waarden worden als 0 getekend.
visuals-check-one-slice = Er is maar 1 item. Maak van de rest ook een item om een aandeel te tonen.
visuals-check-total-zero = Kan dit niet tekenen, omdat het totaal 0 is.
visuals-check-more-than-before = Dit is meer dan de fase ervoor ({ $stage }), dus het verloren aandeel is negatief. Als het niet bij elke fase daalt, is bar-chart een betere keuze.
visuals-check-ranges = Moet worden geschreven als { "{" } "<periode>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” staat niet in ranges, dus de eerste periode wordt getoond.
visuals-check-point = Moet worden geschreven als { "{" } "label", "values": { "{" } "<id>": getal { "}" } { "}" }.
visuals-check-heatmap-unit = Tooltips zijn makkelijker te lezen als unit zegt wat er wordt geteld, zoals “commits” of “sessies”.
visuals-check-heatmap-long = Alleen de laatste 53 weken worden getekend.
visuals-check-heatmap-short = In minder dan 2 weken is geen patroon te zien. bar-chart is een betere keuze.
visuals-check-candle = De hoogste koers ligt onder de openings- of slotkoers, of de laagste koers ligt boven een van beide.
visuals-check-more-candles = { $count ->
    [one] Ook de koersen van nog { $count } staaf kloppen niet met elkaar.
   *[other] Ook de koersen van nog { $count } staven kloppen niet met elkaar.
}
visuals-check-many-columns = Er mogen maximaal { $count } kolommen zijn.
visuals-check-many-rows = Er mogen maximaal { $count } rijen zijn.
visuals-check-many-cells = Er zijn { $count } cellen. Het maximum is { $most }.
visuals-check-format-unused = format wordt niet gebruikt, omdat dit geen kolom van het type number of sparkline is.
visuals-check-good-when-unused = goodWhen wordt niet gebruikt, omdat dit geen kolom van het type delta is.
visuals-check-no-column = Deze key staat niet in columns en wordt dus niet getoond.
visuals-check-no-sort-column = “{ $key }” staat niet in columns, dus de rijen worden niet gesorteerd.
visuals-check-sort-sparkline = Kan niet sorteren op een kolom van het type sparkline.
visuals-check-json-too-large = De JSON is groter dan { $size } KB. Gebruik minder punten of groepeer ze.
visuals-check-json = Kan dit niet als JSON lezen: { $error }
visuals-check-json-trailing-comma = Kan dit niet als JSON lezen. Verwijder de “,” na het laatste item.
visuals-check-json-comment = Kan dit niet als JSON lezen. JSON mag geen commentaar bevatten.
visuals-check-json-object = Moet een JSON-object zijn ({ "{" } … { "}" }).
visuals-check-no-component = De naam van een component is verplicht ({ $names }).
visuals-check-unknown-component = Er is geen component “{ $component }” ({ $names }).
visuals-check-live-line-chart = { $component }: kan niet in een antwoord worden gebruikt, omdat er een bron nodig is die gegevens blijft sturen (wordt apart ontworpen, in fase 3). Gebruik interactive-area-chart voor gegevens uit het verleden.
visuals-check-pull-to-refresh = { $component }: dit is om te vernieuwen door omlaag te trekken, niet om gegevens te tonen.
visuals-check-version = De versie van de indeling is 1.
visuals-check-title = Met een titel (title) is zonder de tekst te lezen duidelijk wat de grafiek toont.
visuals-check-source = Met de bron (source) van de getallen kunnen lezers ze controleren.
visuals-check-key-unused = Deze component gebruikt dit niet, dus het wordt genegeerd.
