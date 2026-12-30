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

visuals-show-table = Tabelle anzeigen
visuals-hide-table = Tabelle ausblenden
visuals-copy-json = JSON kopieren
visuals-json-copied = Kopiert
visuals-source = Quelle:{ " " }
visuals-being-made = Diagramm wird vorbereitet …
visuals-being-made-named = Diagramm wird vorbereitet … ({ $name })
visuals-not-drawn = Das Diagramm konnte nicht gezeichnet werden
visuals-not-drawn-named = Das Diagramm konnte nicht gezeichnet werden ({ $name })
visuals-more-reasons = { $count } weitere
visuals-show-block = Originalblock anzeigen

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Keine Daten
visuals-too-little-data = Zu wenig Daten
visuals-total = Summe
visuals-unit = Elemente
visuals-trend = Verlauf
visuals-traffic = Zugriffe
visuals-earnings = Einnahmen
visuals-last-range = letzte{ " " }
visuals-share-of-total = { $share } der Summe
visuals-point = Punkt { $number }
visuals-nth = Punkt { $number }
visuals-since-previous-period = ggü. vorherigem Zeitraum
visuals-item = Element
visuals-value = Wert
visuals-previous-value = Vorher
visuals-period = Zeitraum
visuals-share = Anteil
visuals-date = Datum
visuals-interval = Intervall
visuals-stage = Stufe
visuals-count = Anzahl
visuals-of-previous-stage = % der vorherigen
visuals-of-first-stage = % der ersten
visuals-revenue-source = Quelle
visuals-amount = Betrag
visuals-since-previous = Veränderung
visuals-open = Erster
visuals-high = Hoch
visuals-low = Tief
visuals-close = Letzter
visuals-volume = Volumen
visuals-conversion = Gesamtkonversion
visuals-biggest-drop = Größter Verlust:{ " " }
visuals-to-next-stage = Zur nächsten Stufe

## A chart of the prices of a stock

visuals-candles-no-price = Keine Daten
visuals-candles-as-of = Stand: { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = Warten auf Daten
visuals-candles-no-readout = Keine OHLCV-Daten
visuals-candles-loading = Daten werden geladen …
visuals-candles-error = Das Diagramm kann nicht gezeichnet werden
visuals-candles-all = Alles
visuals-candles-zoom = Scrollen zum Zoomen
visuals-candles-pan = Ziehen zum Verschieben
visuals-candles-reset = Doppelklick setzt zurück
visuals-candles-reset-zoom = Zoom zurücksetzen

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Summe { $total }
visuals-table-range = Die Tabelle zeigt den Zeitraum „{ $range }“ (weitere: { $others })
visuals-table-latest = Nur die neuesten { $shown } von { $count } Punkten
visuals-table-range-latest = Die Tabelle zeigt den Zeitraum „{ $range }“ (weitere: { $others }), nur die neuesten { $shown } von { $count } Punkten
visuals-table-days = { $from } – { $to }: Summe { $total }, aktiv an { $count ->
    [one] { $count } Tag
   *[other] { $count } Tagen
} (die Tabelle zeigt die { $top } stärksten Tage)
visuals-table-tab = Die Tabelle zeigt „{ $range }“
visuals-table-earnings = { $period }: Summe { $total }
visuals-table-earnings-previous = { $period }: Summe { $total } (vorheriger Zeitraum: { $previous })
visuals-table-bars = Die Tabelle zeigt die neuesten { $shown } von { $count } Kerzen

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Zeilen durchsuchen …
visuals-rows-count = { $count ->
    [one] { $count } Zeile
   *[other] { $count } Zeilen
}
visuals-rows-selected = { $count } ausgewählt
visuals-rows-clear-selection = Aufheben
visuals-rows-default-order = Sortierung: Standard
visuals-rows-sort-by = Sortierung: { $column }
visuals-rows-no-results = Keine Ergebnisse
visuals-rows-empty = Hier ist noch nichts.
visuals-rows-no-matches = Keine Zeilen passen zu „{ $query }“.
visuals-rows-clear-search = Suche löschen
visuals-rows-showing = { $shown } von { $total } angezeigt
visuals-rows-show-more = { $count } weitere anzeigen

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Ein String ist erforderlich.
visuals-check-text = Muss ein nicht leerer String sein.
visuals-check-number-missing = Eine Zahl ist erforderlich.
visuals-check-number = Muss eine Zahl sein.
visuals-check-number-quoted = Diese Zahl ist als String geschrieben. Bitte die Anführungszeichen entfernen.
visuals-check-number-from-zero = Muss eine Zahl größer oder gleich 0 sein.
visuals-check-amount = Muss größer oder gleich 0 sein.
visuals-check-negative = Negative Werte sind nicht erlaubt.
visuals-check-text-or-number = Muss ein String oder eine Zahl sein.
visuals-check-flag = Muss true oder false sein.
visuals-check-list-missing = Ein Array ist erforderlich.
visuals-check-list = Muss ein Array sein.
visuals-check-list-short = { $count ->
    [one] Mindestens { $count } Element ist erforderlich.
   *[other] Mindestens { $count } Elemente sind erforderlich.
}
visuals-check-numbers = Muss ein Array aus Zahlen sein.
visuals-check-texts = Muss ein Array aus Strings sein.
visuals-check-object = Muss ein Objekt sein.
visuals-check-shape = Muss in der Form { $shape } geschrieben sein.
visuals-check-one-of = Muss einer dieser Werte sein: { $values }.
visuals-check-unit = Muss ein String mit höchstens 8 Zeichen sein.
visuals-check-currency = Muss ein ISO-4217-Code aus drei Buchstaben sein, z. B. JPY oder USD.
visuals-check-currency-unused = Die Währung wird nicht verwendet, weil style nicht currency ist.
visuals-check-digits = Muss eine ganze Zahl von 0 bis 6 sein.
visuals-check-sorted = Nach Datum sortiert.
visuals-check-same-date = { $count ->
    [one] { $count } Datum kam mehrfach vor. Der spätere Eintrag wurde behalten.
   *[other] { $count } Daten kamen mehrfach vor. Die späteren Einträge wurden behalten.
}
visuals-check-trend-short = Die kleine Linie wird nicht gezeichnet, weil es weniger als { $count } Zahlen gibt.
visuals-check-trend-labels = Muss so viele Elemente haben wie trend.
visuals-check-trend-missing = Für den Verlauf ist ein Array aus Zahlen erforderlich.
visuals-check-bad-metric = „{ $name }“ sieht nach einer Kennzahl aus, bei der ein Anstieg schlecht ist. Falls das stimmt, bitte "goodWhen": "down" setzen.
visuals-check-bad-amount = „{ $name }“ sieht nach einer Menge aus, bei der ein Anstieg schlecht ist. Falls das stimmt, bitte "goodWhen": "down" setzen.
visuals-check-bad-money = „{ $name }“ sieht nach einem Geldbetrag aus, bei dem ein Anstieg schlecht ist. Falls das stimmt, bitte "goodWhen": "down" setzen.
visuals-check-too-many = Höchstens 8 sind möglich, damit sich keine Farbe wiederholt. Bitte die kleinen als „Andere“ zusammenfassen.
visuals-check-many-stats = Es sind { $count }. Ab 5 sind sie in einer Tabelle leichter zu lesen.
visuals-check-many-series = Mehr als 5 Reihen sind farblich schwer zu unterscheiden.
visuals-check-many-channels = Mehr als 5 Quellen sind farblich schwer zu unterscheiden.
visuals-check-many-bars = Es gibt { $count } Elemente. Bei mehr als 24 werden einige Beschriftungen der x-Achse weggelassen.
visuals-check-many-slices = Es gibt { $count } Elemente. Ab 6 sind die Winkel schwer zu unterscheiden, bar-chart ist dann besser geeignet.
visuals-check-many-ranges = Die Schaltflächen für 5 oder mehr Zeiträume passen nicht auf einen schmalen Bildschirm.
visuals-check-many-points = Es gibt { $count } Punkte. Erlaubt sind höchstens { $most }.
visuals-check-key-twice = Der key „{ $key }“ wird mehrfach verwendet.
visuals-check-no-value = Wird als 0 gezeichnet, weil es keinen Wert gibt.
visuals-check-no-series = Dieser key ist nicht in series und wird nicht gezeichnet.
visuals-check-negative-bars = { $count ->
    [one] Es gibt { $count } negativen Wert.
   *[other] Es gibt { $count } negative Werte.
} Ein Balkendiagramm zeichnet negative Werte als 0. Zu- und Abnahmen daher bitte im Text oder in einer Tabelle zeigen.
visuals-check-negative-as-zero = Negative Werte werden als 0 gezeichnet.
visuals-check-one-slice = Es gibt nur 1 Element. Um einen Anteil zu zeigen, bitte auch den Rest als Element angeben.
visuals-check-total-zero = Kann nicht gezeichnet werden, weil die Summe 0 ist.
visuals-check-more-than-before = Das ist mehr als in der vorherigen Stufe ({ $stage }), deshalb ist der Verlustanteil negativ. Wenn die Werte nicht mit jeder Stufe sinken, ist bar-chart besser geeignet.
visuals-check-ranges = Muss in der Form { "{" } "<Zeitraum>": [{ "{" } "date", "value" { "}" }] { "}" } geschrieben sein.
visuals-check-no-range = „{ $range }“ ist nicht in ranges, daher wird der erste Zeitraum angezeigt.
visuals-check-point = Muss in der Form { "{" } "label", "values": { "{" } "<id>": Zahl { "}" } { "}" } geschrieben sein.
visuals-check-heatmap-unit = Tooltips sind leichter zu lesen, wenn unit angibt, was gezählt wird, z. B. „Commits“ oder „Sitzungen“.
visuals-check-heatmap-long = Nur die letzten 53 Wochen werden gezeichnet.
visuals-check-heatmap-short = Bei weniger als 2 Wochen ist kein Muster zu erkennen. bar-chart ist besser geeignet.
visuals-check-candle = Das Hoch liegt unter dem Eröffnungs- oder Schlusskurs, oder das Tief liegt über einem der beiden.
visuals-check-more-candles = { $count ->
    [one] Auch bei { $count } weiteren Kerze passen die Kurse nicht zusammen.
   *[other] Auch bei { $count } weiteren Kerzen passen die Kurse nicht zusammen.
}
visuals-check-many-columns = Höchstens { $count } Spalten sind möglich.
visuals-check-many-rows = Höchstens { $count } Zeilen sind möglich.
visuals-check-many-cells = Es gibt { $count } Zellen. Erlaubt sind höchstens { $most }.
visuals-check-format-unused = format wird nicht verwendet, weil dies keine Spalte vom Typ number oder sparkline ist.
visuals-check-good-when-unused = goodWhen wird nicht verwendet, weil dies keine Spalte vom Typ delta ist.
visuals-check-no-column = Dieser key ist nicht in columns und wird nicht angezeigt.
visuals-check-no-sort-column = „{ $key }“ ist nicht in columns, daher werden die Zeilen nicht sortiert.
visuals-check-sort-sparkline = Nach einer Spalte vom Typ sparkline kann nicht sortiert werden.
visuals-check-json-too-large = Das JSON ist größer als { $size } KB. Bitte weniger Punkte verwenden oder sie zusammenfassen.
visuals-check-json = Kann nicht als JSON gelesen werden: { $error }
visuals-check-json-trailing-comma = Kann nicht als JSON gelesen werden. Bitte das „,“ nach dem letzten Element entfernen.
visuals-check-json-comment = Kann nicht als JSON gelesen werden. JSON darf keine Kommentare enthalten.
visuals-check-json-object = Muss ein JSON-Objekt sein ({ "{" } … { "}" }).
visuals-check-no-component = Der Name einer Komponente ist erforderlich ({ $names }).
visuals-check-unknown-component = Die Komponente „{ $component }“ gibt es nicht ({ $names }).
visuals-check-live-line-chart = { $component }: In einer Antwort nicht möglich, weil eine Quelle nötig ist, die laufend Daten sendet (wird separat in Phase 3 entworfen). Für vergangene Daten bitte interactive-area-chart verwenden.
visuals-check-pull-to-refresh = { $component }: Dient zum Aktualisieren durch Herunterziehen, nicht zum Anzeigen von Daten.
visuals-check-version = Die Version des Formats ist 1.
visuals-check-title = Mit einem Titel (title) ist auch ohne den Text klar, was das Diagramm zeigt.
visuals-check-source = Mit der Quelle der Zahlen (source) können Leser sie prüfen.
visuals-check-key-unused = Diese Komponente verwendet diese Angabe nicht. Sie wird ignoriert.
