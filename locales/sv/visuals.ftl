# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } sek
visuals-minutes-seconds = { $minutes } min { $seconds } sek
visuals-minutes = { $minutes } min
visuals-hours-minutes = { $hours } tim { $minutes } min
visuals-hours = { $hours } tim

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Visa tabell
visuals-hide-table = Dölj tabell
visuals-copy-json = Kopiera JSON
visuals-json-copied = Kopierat
visuals-source = Källa:{ " " }
visuals-being-made = Förbereder ett diagram…
visuals-being-made-named = Förbereder ett diagram… ({ $name })
visuals-not-drawn = Kunde inte rita diagrammet
visuals-not-drawn-named = Kunde inte rita diagrammet ({ $name })
visuals-more-reasons = { $count } till
visuals-show-block = Visa det ursprungliga blocket

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Inga data
visuals-too-little-data = För lite data
visuals-total = Totalt
visuals-unit = st
visuals-trend = Trend
visuals-traffic = Trafik
visuals-earnings = Intäkter
visuals-last-range = senaste{ " " }
visuals-share-of-total = { $share } av totalen
visuals-point = Punkt { $number }
visuals-nth = Punkt { $number }
visuals-since-previous-period = mot föregående period
visuals-item = Post
visuals-value = Värde
visuals-previous-value = Föregående
visuals-period = Period
visuals-share = Andel
visuals-date = Datum
visuals-interval = Intervall
visuals-stage = Steg
visuals-count = Antal
visuals-of-previous-stage = Av föregående
visuals-of-first-stage = Av första
visuals-revenue-source = Källa
visuals-amount = Belopp
visuals-since-previous = Mot föregående
visuals-open = Start
visuals-high = Högst
visuals-low = Lägst
visuals-close = Slut
visuals-volume = Volym
visuals-conversion = total konvertering
visuals-biggest-drop = Största tappet:{ " " }
visuals-to-next-stage = Till nästa steg

## A chart of the prices of a stock

visuals-candles-no-price = Inga data
visuals-candles-as-of = Per { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = Väntar på data
visuals-candles-no-readout = Inga OHLCV-data
visuals-candles-loading = Laddar data…
visuals-candles-error = Kan inte rita diagrammet
visuals-candles-all = Allt
visuals-candles-zoom = Rulla för att zooma
visuals-candles-pan = Dra för att panorera
visuals-candles-reset = Dubbelklicka för att återställa
visuals-candles-reset-zoom = Återställ zoomen

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Totalt { $total }
visuals-table-range = Tabellen visar perioden ”{ $range }” (andra: { $others })
visuals-table-latest = Bara de senaste { $shown } av { $count } punkter
visuals-table-range-latest = Tabellen visar perioden ”{ $range }” (andra: { $others }), bara de senaste { $shown } av { $count } punkter
visuals-table-days = { $from } – { $to }: totalt { $total }, aktivitet under { $count ->
    [one] { $count } dag
   *[other] { $count } dagar
} (tabellen visar de { $top } mest aktiva dagarna)
visuals-table-tab = Tabellen visar ”{ $range }”
visuals-table-earnings = { $period }: totalt { $total }
visuals-table-earnings-previous = { $period }: totalt { $total } (föregående period: { $previous })
visuals-table-bars = Tabellen visar de senaste { $shown } av { $count } staplar

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Sök rader…
visuals-rows-count = { $count ->
    [one] { $count } rad
   *[other] { $count } rader
}
visuals-rows-selected = { $count ->
    [one] { $count } vald
   *[other] { $count } valda
}
visuals-rows-clear-selection = Rensa
visuals-rows-default-order = Sortering: standardordning
visuals-rows-sort-by = Sortering: { $column }
visuals-rows-no-results = Inga resultat
visuals-rows-empty = Det finns inget här än.
visuals-rows-no-matches = Inga rader matchar ”{ $query }”.
visuals-rows-clear-search = Rensa sökningen
visuals-rows-showing = Visar { $shown } av { $total }
visuals-rows-show-more = Visa { $count } till

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = En sträng krävs.
visuals-check-text = Måste vara en sträng som inte är tom.
visuals-check-number-missing = Ett tal krävs.
visuals-check-number = Måste vara ett tal.
visuals-check-number-quoted = Talet är skrivet som en sträng. Ta bort citattecknen.
visuals-check-number-from-zero = Måste vara ett tal som är 0 eller större.
visuals-check-amount = Måste vara 0 eller större.
visuals-check-negative = Negativa värden är inte tillåtna.
visuals-check-text-or-number = Måste vara en sträng eller ett tal.
visuals-check-flag = Måste vara true eller false.
visuals-check-list-missing = En array krävs.
visuals-check-list = Måste vara en array.
visuals-check-list-short = Minst { $count } element krävs.
visuals-check-numbers = Måste vara en array med tal.
visuals-check-texts = Måste vara en array med strängar.
visuals-check-object = Måste vara ett objekt.
visuals-check-shape = Måste skrivas som { $shape }.
visuals-check-one-of = Måste vara något av följande: { $values }.
visuals-check-unit = Måste vara en sträng på högst 8 tecken.
visuals-check-currency = Måste vara en ISO 4217-kod med tre bokstäver, till exempel JPY eller USD.
visuals-check-currency-unused = Valutan används inte, eftersom style inte är currency.
visuals-check-digits = Måste vara ett heltal, 0–6.
visuals-check-sorted = Sorterades efter datum.
visuals-check-same-date = { $count ->
    [one] { $count } datum förekom flera gånger, så det senare behölls.
   *[other] { $count } datum förekom flera gånger, så de senare behölls.
}
visuals-check-trend-short = Den lilla linjen ritas inte, eftersom det finns färre än { $count } tal.
visuals-check-trend-labels = Måste ha lika många element som trend.
visuals-check-trend-missing = En array med tal för trenden krävs.
visuals-check-bad-metric = ”{ $name }” ser ut som ett mått som blir sämre när det ökar. Ange i så fall "goodWhen": "down".
visuals-check-bad-amount = ”{ $name }” ser ut som en mängd som blir sämre när den ökar. Ange i så fall "goodWhen": "down".
visuals-check-bad-money = ”{ $name }” ser ut som ett belopp som blir sämre när det ökar. Ange i så fall "goodWhen": "down".
visuals-check-too-many = Det får finnas högst 8, så att ingen färg används två gånger. Slå ihop de små till ”Övrigt”.
visuals-check-many-stats = Det finns { $count }. 5 eller fler är lättare att läsa i en tabell.
visuals-check-many-series = Fler än 5 serier är svåra att skilja åt med färg.
visuals-check-many-channels = Fler än 5 källor är svåra att skilja åt med färg.
visuals-check-many-bars = Det finns { $count } poster. Med fler än 24 utelämnas en del etiketter under diagrammet.
visuals-check-many-slices = Det finns { $count } poster. Vinklarna för 6 eller fler är svåra att skilja åt, så bar-chart passar bättre.
visuals-check-many-ranges = Knapparna för 5 eller fler perioder får inte plats på en smal skärm.
visuals-check-many-points = Det finns { $count } punkter. Högst { $most } är tillåtna.
visuals-check-key-twice = Nyckeln ”{ $key }” används två gånger.
visuals-check-no-value = Ritas som 0, eftersom värdet saknas.
visuals-check-no-series = Nyckeln finns inte i series, så den ritas inte.
visuals-check-negative-bars = { $count ->
    [one] Det finns { $count } negativt värde.
   *[other] Det finns { $count } negativa värden.
} Ett stapeldiagram ritar negativa värden som 0, så visa ökningar och minskningar i text eller en tabell.
visuals-check-negative-as-zero = Negativa värden ritas som 0.
visuals-check-one-slice = Det finns bara 1 post. Gör även resten till en post för att visa en andel.
visuals-check-total-zero = Kan inte ritas, eftersom totalen är 0.
visuals-check-more-than-before = Det här är mer än föregående steg ({ $stage }), så andelen som faller bort blir negativ. Om det inte minskar i varje steg passar bar-chart bättre.
visuals-check-ranges = Måste skrivas som { "{" } "<period>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = ”{ $range }” finns inte i ranges, så den första perioden visas.
visuals-check-point = Måste skrivas som { "{" } "label", "values": { "{" } "<id>": tal { "}" } { "}" }.
visuals-check-heatmap-unit = Verktygstipsen blir lättare att läsa om unit anger vad som räknas, till exempel ”commits” eller ”sessioner”.
visuals-check-heatmap-long = Bara de senaste 53 veckorna ritas.
visuals-check-heatmap-short = På kortare tid än 2 veckor syns inget mönster. bar-chart passar bättre.
visuals-check-candle = Högsta kursen är lägre än start- eller slutkursen, eller så är lägsta kursen högre än någon av dem.
visuals-check-more-candles = { $count ->
    [one] Kurserna för { $count } stapel till stämmer inte heller.
   *[other] Kurserna för { $count } staplar till stämmer inte heller.
}
visuals-check-many-columns = Det får finnas högst { $count } kolumner.
visuals-check-many-rows = Det får finnas högst { $count } rader.
visuals-check-many-cells = Det finns { $count } celler. Högst { $most } är tillåtna.
visuals-check-format-unused = format används inte, eftersom det här inte är en number- eller sparkline-kolumn.
visuals-check-good-when-unused = goodWhen används inte, eftersom det här inte är en delta-kolumn.
visuals-check-no-column = Nyckeln finns inte i columns, så den visas inte.
visuals-check-no-sort-column = ”{ $key }” finns inte i columns, så raderna sorteras inte.
visuals-check-sort-sparkline = Det går inte att sortera efter en sparkline-kolumn.
visuals-check-json-too-large = JSON-koden är större än { $size } kB. Använd färre punkter eller gruppera dem.
visuals-check-json = Kan inte läsas som JSON: { $error }
visuals-check-json-trailing-comma = Kan inte läsas som JSON. Ta bort ”,” efter det sista elementet.
visuals-check-json-comment = Kan inte läsas som JSON. JSON kan inte innehålla kommentarer.
visuals-check-json-object = Måste vara ett JSON-objekt ({ "{" } … { "}" }).
visuals-check-no-component = Namnet på en komponent krävs ({ $names }).
visuals-check-unknown-component = Komponenten ”{ $component }” finns inte ({ $names }).
visuals-check-live-line-chart = { $component }: kan inte användas i ett svar, eftersom den kräver en källa som skickar data löpande (utformas separat, i steg 3). Använd interactive-area-chart för historiska data.
visuals-check-pull-to-refresh = { $component }: används för att dra nedåt och uppdatera, inte för att visa data.
visuals-check-version = Formatets version är 1.
visuals-check-title = Med en titel framgår det vad diagrammet visar utan att man läser texten.
visuals-check-source = Om källan till talen anges kan läsaren kontrollera dem.
visuals-check-key-unused = Den här komponenten använder inte detta, så det ignoreras.
