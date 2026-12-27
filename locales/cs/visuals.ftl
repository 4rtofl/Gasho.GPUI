# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } s
visuals-minutes-seconds = { $minutes } min { $seconds } s
visuals-minutes = { $minutes } min
visuals-hours-minutes = { $hours } h { $minutes } min
visuals-hours = { $hours } h

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Zobrazit tabulku
visuals-hide-table = Skrýt tabulku
visuals-copy-json = Kopírovat JSON
visuals-json-copied = Zkopírováno
visuals-source = Zdroj:{ " " }
visuals-being-made = Připravuje se graf…
visuals-being-made-named = Připravuje se graf… ({ $name })
visuals-not-drawn = Graf se nepodařilo vykreslit
visuals-not-drawn-named = Graf se nepodařilo vykreslit ({ $name })
visuals-more-reasons = Další: { $count }
visuals-show-block = Zobrazit původní blok

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Žádná data
visuals-too-little-data = Nedostatek dat
visuals-total = Celkem
visuals-unit = ks
visuals-trend = Vývoj
visuals-traffic = Návštěvnost
visuals-earnings = Výnosy
visuals-last-range = období{ " " }
visuals-share-of-total = { $share } z celku
visuals-point = Bod { $number }
visuals-nth = Bod { $number }
visuals-since-previous-period = oproti předchozímu období
visuals-item = Položka
visuals-value = Hodnota
visuals-previous-value = Předchozí
visuals-period = Období
visuals-share = Podíl
visuals-date = Datum
visuals-interval = Interval
visuals-stage = Fáze
visuals-count = Počet
visuals-of-previous-stage = Z předchozí
visuals-of-first-stage = Z první
visuals-revenue-source = Zdroj
visuals-amount = Částka
visuals-since-previous = Oproti předchozímu
visuals-open = Otev.
visuals-high = Max.
visuals-low = Min.
visuals-close = Zavř.
visuals-volume = Objem
visuals-conversion = celková konverze
visuals-biggest-drop = Největší pokles:{ " " }
visuals-to-next-stage = Do další fáze

## A chart of the prices of a stock

visuals-candles-no-price = Žádná data
visuals-candles-as-of = K { $date }
visuals-candles-volume = { " " }· Objem { $volume }
visuals-candles-waiting = Čeká se na data
visuals-candles-no-readout = Žádná data OHLCV
visuals-candles-loading = Načítají se data…
visuals-candles-error = Graf nelze vykreslit
visuals-candles-all = Vše
visuals-candles-zoom = Kolečkem přiblížíte
visuals-candles-pan = Tažením posunete
visuals-candles-reset = Dvojklikem obnovíte
visuals-candles-reset-zoom = Zrušit přiblížení

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Celkem { $total }
visuals-table-range = Tabulka ukazuje období „{ $range }“ (další: { $others })
visuals-table-latest = Jen posledních { $shown } z celkem { $count } bodů
visuals-table-range-latest = Tabulka ukazuje období „{ $range }“ (další: { $others }), jen posledních { $shown } z celkem { $count } bodů
visuals-table-days = { $from } – { $to }: celkem { $total }, aktivní { $count ->
    [one] { $count } den
    [few] { $count } dny
   *[other] { $count } dní
} (dny s nejvyšší hodnotou v tabulce: { $top })
visuals-table-tab = Tabulka ukazuje „{ $range }“
visuals-table-earnings = { $period }: celkem { $total }
visuals-table-earnings-previous = { $period }: celkem { $total } (předchozí období: { $previous })
visuals-table-bars = Tabulka ukazuje posledních { $shown } z celkem { $count } svíček

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Hledat řádky…
visuals-rows-count = { $count ->
    [one] { $count } řádek
    [few] { $count } řádky
   *[other] { $count } řádků
}
visuals-rows-selected = Vybráno: { $count }
visuals-rows-clear-selection = Zrušit výběr
visuals-rows-default-order = Řazení: výchozí pořadí
visuals-rows-sort-by = Řazení: { $column }
visuals-rows-no-results = Žádné výsledky
visuals-rows-empty = Zatím tu nic není.
visuals-rows-no-matches = Výrazu „{ $query }“ neodpovídá žádný řádek.
visuals-rows-clear-search = Vymazat hledání
visuals-rows-showing = Zobrazeno { $shown } z { $total }
visuals-rows-show-more = Zobrazit další ({ $count })

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Je vyžadován řetězec.
visuals-check-text = Musí to být neprázdný řetězec.
visuals-check-number-missing = Je vyžadováno číslo.
visuals-check-number = Musí to být číslo.
visuals-check-number-quoted = Toto číslo je zapsané jako řetězec. Odstraňte uvozovky.
visuals-check-number-from-zero = Musí to být číslo 0 nebo větší.
visuals-check-amount = Hodnota musí být 0 nebo větší.
visuals-check-negative = Nesmí obsahovat záporné hodnoty.
visuals-check-text-or-number = Musí to být řetězec nebo číslo.
visuals-check-flag = Musí to být true nebo false.
visuals-check-list-missing = Je vyžadováno pole.
visuals-check-list = Musí to být pole.
visuals-check-list-short = { $count ->
    [one] Je potřeba alespoň { $count } položka.
    [few] Jsou potřeba alespoň { $count } položky.
   *[other] Je potřeba alespoň { $count } položek.
}
visuals-check-numbers = Musí to být pole čísel.
visuals-check-texts = Musí to být pole řetězců.
visuals-check-object = Musí to být objekt.
visuals-check-shape = Musí mít tvar { $shape }.
visuals-check-one-of = Musí to být jedna z těchto hodnot: { $values }.
visuals-check-unit = Musí to být řetězec o nejvýše 8 znacích.
visuals-check-currency = Musí to být třípísmenný kód ISO 4217, například JPY nebo USD.
visuals-check-currency-unused = Měna se nepoužije, protože style není currency.
visuals-check-digits = Musí to být celé číslo 0–6.
visuals-check-sorted = Seřazeno podle data.
visuals-check-same-date = { $count ->
    [one] Opakovalo se { $count } datum, takže zůstal pozdější záznam.
    [few] Opakovala se { $count } data, takže zůstaly pozdější záznamy.
   *[other] Opakovalo se { $count } dat, takže zůstaly pozdější záznamy.
}
visuals-check-trend-short = Malá čára se nevykreslí, protože čísel je méně než { $count }.
visuals-check-trend-labels = Musí mít stejný počet položek jako trend.
visuals-check-trend-missing = Je vyžadováno pole čísel pro vývoj.
visuals-check-bad-metric = „{ $name }“ vypadá jako metrika, u které je růst špatný. Pokud to tak je, nastavte "goodWhen": "down".
visuals-check-bad-amount = „{ $name }“ vypadá jako množství, u kterého je růst špatný. Pokud to tak je, nastavte "goodWhen": "down".
visuals-check-bad-money = „{ $name }“ vypadá jako částka, u které je růst špatný. Pokud to tak je, nastavte "goodWhen": "down".
visuals-check-too-many = Může jich být nejvýše 8, aby se žádná barva neopakovala. Malé položky slučte do jedné s názvem „Ostatní“.
visuals-check-many-stats = Je jich { $count }. 5 a více se lépe čte v tabulce.
visuals-check-many-series = Více než 5 řad se podle barvy těžko rozlišuje.
visuals-check-many-channels = Více než 5 zdrojů se podle barvy těžko rozlišuje.
visuals-check-many-bars = Počet položek: { $count }. Při více než 24 se některé popisky pod grafem vynechají.
visuals-check-many-slices = Počet položek: { $count }. Úhly 6 a více položek se těžko rozlišují, takže je vhodnější bar-chart.
visuals-check-many-ranges = Tlačítka pro 5 a více období se na úzkou obrazovku nevejdou.
visuals-check-many-points = Počet bodů: { $count }. Maximum je { $most }.
visuals-check-key-twice = Klíč „{ $key }“ je použitý dvakrát.
visuals-check-no-value = Vykreslí se jako 0, protože chybí hodnota.
visuals-check-no-series = Tento klíč není v series, takže se nevykreslí.
visuals-check-negative-bars = { $count ->
    [one] Je tu { $count } záporná hodnota.
    [few] Jsou tu { $count } záporné hodnoty.
   *[other] Je tu { $count } záporných hodnot.
} Sloupcový graf je vykreslí jako 0, takže přírůstky a úbytky ukažte v textu nebo v tabulce.
visuals-check-negative-as-zero = Záporné hodnoty se vykreslí jako 0.
visuals-check-one-slice = Je tu jen 1 položka. Chcete-li ukázat podíl, přidejte jako položku i zbytek.
visuals-check-total-zero = Nelze vykreslit, protože součet je 0.
visuals-check-more-than-before = Je to více než v předchozí fázi ({ $stage }), takže ztracený podíl je záporný. Pokud hodnoty neklesají v každé fázi, je vhodnější bar-chart.
visuals-check-ranges = Musí mít tvar { "{" } "<období>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = „{ $range }“ není v ranges, takže se zobrazí první období.
visuals-check-point = Musí mít tvar { "{" } "label", "values": { "{" } "<id>": číslo { "}" } { "}" }.
visuals-check-heatmap-unit = Popisky po najetí myší se čtou lépe, když unit říká, co se počítá, například „commity“ nebo „relace“.
visuals-check-heatmap-long = Vykreslí se jen posledních 53 týdnů.
visuals-check-heatmap-short = V období kratším než 2 týdny není vidět žádný vzorec. Vhodnější je bar-chart.
visuals-check-candle = Nejvyšší cena je nižší než otevírací nebo zavírací, nebo je nejnižší cena vyšší než některá z nich.
visuals-check-more-candles = { $count ->
    [one] Nesedí ani ceny { $count } další svíčky.
    [few] Nesedí ani ceny { $count } dalších svíček.
   *[other] Nesedí ani ceny { $count } dalších svíček.
}
visuals-check-many-columns = Sloupců může být nejvýše { $count }.
visuals-check-many-rows = Řádků může být nejvýše { $count }.
visuals-check-many-cells = Počet buněk: { $count }. Maximum je { $most }.
visuals-check-format-unused = Hodnota format se nepoužije, protože toto není sloupec number ani sparkline.
visuals-check-good-when-unused = Hodnota goodWhen se nepoužije, protože toto není sloupec delta.
visuals-check-no-column = Tento klíč není v columns, takže se nezobrazí.
visuals-check-no-sort-column = „{ $key }“ není v columns, takže se řádky neseřadí.
visuals-check-sort-sparkline = Podle sloupce sparkline nelze řadit.
visuals-check-json-too-large = JSON má více než { $size } KB. Použijte méně bodů nebo je seskupte.
visuals-check-json = Nelze přečíst jako JSON: { $error }
visuals-check-json-trailing-comma = Nelze přečíst jako JSON. Odstraňte „,“ za poslední položkou.
visuals-check-json-comment = Nelze přečíst jako JSON. JSON nesmí obsahovat komentáře.
visuals-check-json-object = Musí to být objekt JSON ({ "{" } … { "}" }).
visuals-check-no-component = Je vyžadován název komponenty ({ $names }).
visuals-check-unknown-component = Komponenta „{ $component }“ neexistuje ({ $names }).
visuals-check-live-line-chart = { $component }: v odpovědi ji nelze použít, protože potřebuje zdroj, který nepřetržitě posílá data (navrhne se samostatně ve fázi 3). Pro minulá data použijte interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: slouží k obnovení potažením dolů, ne k zobrazení dat.
visuals-check-version = Verze formátu je 1.
visuals-check-title = S názvem je jasné, co graf ukazuje, i bez čtení textu.
visuals-check-source = Když uvedete zdroj čísel, čtenáři si je mohou ověřit.
visuals-check-key-unused = Tato komponenta tuto položku nepoužívá, takže se ignoruje.
