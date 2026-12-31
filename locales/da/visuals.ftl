# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } sek.
visuals-minutes-seconds = { $minutes } min. { $seconds } sek.
visuals-minutes = { $minutes } min.
visuals-hours-minutes = { $hours } t. { $minutes } min.
visuals-hours = { $hours } t.

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Vis tabel
visuals-hide-table = Skjul tabel
visuals-copy-json = Kopiér JSON
visuals-json-copied = Kopieret
visuals-source = Kilde:{ " " }
visuals-being-made = Forbereder et diagram…
visuals-being-made-named = Forbereder et diagram… ({ $name })
visuals-not-drawn = Kunne ikke tegne diagrammet
visuals-not-drawn-named = Kunne ikke tegne diagrammet ({ $name })
visuals-more-reasons = { $count } til
visuals-show-block = Vis den oprindelige blok

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Ingen data
visuals-too-little-data = Ikke nok data
visuals-total = I alt
visuals-unit = elementer
visuals-trend = Udvikling
visuals-traffic = Trafik
visuals-earnings = Indtjening
visuals-last-range = seneste{ " " }
visuals-share-of-total = { $share } af totalen
visuals-point = Punkt { $number }
visuals-nth = Punkt { $number }
visuals-since-previous-period = ift. forrige periode
visuals-item = Element
visuals-value = Værdi
visuals-previous-value = Forrige
visuals-period = Periode
visuals-share = Andel
visuals-date = Dato
visuals-interval = Interval
visuals-stage = Trin
visuals-count = Antal
visuals-of-previous-stage = Af forrige
visuals-of-first-stage = Af første
visuals-revenue-source = Kilde
visuals-amount = Beløb
visuals-since-previous = Ift. forrige
visuals-open = Åbning
visuals-high = Høj
visuals-low = Lav
visuals-close = Luk
visuals-volume = Volumen
visuals-conversion = samlet konvertering
visuals-biggest-drop = Største frafald:{ " " }
visuals-to-next-stage = Til næste trin

## A chart of the prices of a stock

visuals-candles-no-price = Ingen data
visuals-candles-as-of = Pr. { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = Venter på data
visuals-candles-no-readout = Ingen OHLCV-data
visuals-candles-loading = Indlæser data…
visuals-candles-error = Kan ikke tegne diagrammet
visuals-candles-all = Alt
visuals-candles-zoom = Rul for at zoome
visuals-candles-pan = Træk for at panorere
visuals-candles-reset = Dobbeltklik for at nulstille
visuals-candles-reset-zoom = Nulstil zoom

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = I alt { $total }
visuals-table-range = Tabellen viser perioden “{ $range }” (andre: { $others })
visuals-table-latest = Kun de seneste { $shown } af { $count } punkter
visuals-table-range-latest = Tabellen viser perioden “{ $range }” (andre: { $others }), kun de seneste { $shown } af { $count } punkter
visuals-table-days = { $from } – { $to }: i alt { $total }, aktiv på { $count ->
    [one] { $count } dag
   *[other] { $count } dage
} (tabellen viser de { $top } dage med mest)
visuals-table-tab = Tabellen viser “{ $range }”
visuals-table-earnings = { $period }: i alt { $total }
visuals-table-earnings-previous = { $period }: i alt { $total } (forrige periode: { $previous })
visuals-table-bars = Tabellen viser de seneste { $shown } af { $count } søjler

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Søg i rækker…
visuals-rows-count = { $count ->
    [one] { $count } række
   *[other] { $count } rækker
}
visuals-rows-selected = { $count } valgt
visuals-rows-clear-selection = Ryd
visuals-rows-default-order = Sortering: Standard
visuals-rows-sort-by = Sortering: { $column }
visuals-rows-no-results = Ingen resultater
visuals-rows-empty = Her er ikke noget endnu.
visuals-rows-no-matches = Ingen rækker matcher “{ $query }”.
visuals-rows-clear-search = Ryd søgning
visuals-rows-showing = Viser { $shown } af { $total }
visuals-rows-show-more = Vis { $count } til

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Der kræves en streng.
visuals-check-text = Skal være en streng, der ikke er tom.
visuals-check-number-missing = Der kræves et tal.
visuals-check-number = Skal være et tal.
visuals-check-number-quoted = Tallet er skrevet som en streng. Fjern anførselstegnene.
visuals-check-number-from-zero = Skal være et tal, der er 0 eller derover.
visuals-check-amount = Skal være 0 eller derover.
visuals-check-negative = Må ikke have negative værdier.
visuals-check-text-or-number = Skal være en streng eller et tal.
visuals-check-flag = Skal være true eller false.
visuals-check-list-missing = Der kræves et array.
visuals-check-list = Skal være et array.
visuals-check-list-short = { $count ->
    [one] Kræver mindst { $count } element.
   *[other] Kræver mindst { $count } elementer.
}
visuals-check-numbers = Skal være et array af tal.
visuals-check-texts = Skal være et array af strenge.
visuals-check-object = Skal være et objekt.
visuals-check-shape = Skal skrives som { $shape }.
visuals-check-one-of = Skal være en af disse: { $values }.
visuals-check-unit = Skal være en streng på højst 8 tegn.
visuals-check-currency = Skal være en ISO 4217-kode på tre bogstaver, f.eks. JPY eller USD.
visuals-check-currency-unused = Valutaen bruges ikke, fordi style ikke er currency.
visuals-check-digits = Skal være et heltal, 0–6.
visuals-check-sorted = Sorteret efter dato.
visuals-check-same-date = { $count ->
    [one] { $count } dato var gentaget, så den sidste er beholdt.
   *[other] { $count } datoer var gentaget, så de sidste er beholdt.
}
visuals-check-trend-short = Den lille linje tegnes ikke, fordi der er færre end { $count } tal.
visuals-check-trend-labels = Skal have lige så mange elementer som trend.
visuals-check-trend-missing = Der kræves et array af tal til udviklingen.
visuals-check-bad-metric = “{ $name }” ligner en metrik, hvor en stigning er dårlig. Hvis det er rigtigt, så angiv "goodWhen": "down".
visuals-check-bad-amount = “{ $name }” ligner en mængde, hvor en stigning er dårlig. Hvis det er rigtigt, så angiv "goodWhen": "down".
visuals-check-bad-money = “{ $name }” ligner et beløb, hvor en stigning er dårlig. Hvis det er rigtigt, så angiv "goodWhen": "down".
visuals-check-too-many = Der kan højst være 8, så ingen farve bruges to gange. Saml de små under “Andet”.
visuals-check-many-stats = Der er { $count }. 5 eller flere er nemmere at læse i en tabel.
visuals-check-many-series = Mere end 5 serier er svære at skelne på farven.
visuals-check-many-channels = Mere end 5 kilder er svære at skelne på farven.
visuals-check-many-bars = Der er { $count } elementer. Ved mere end 24 udelades nogle af etiketterne under diagrammet.
visuals-check-many-slices = Der er { $count } elementer. Vinklerne på 6 eller flere er svære at skelne, så bar-chart er et bedre valg.
visuals-check-many-ranges = Knapperne til 5 eller flere perioder kan ikke være på en smal skærm.
visuals-check-many-points = Der er { $count } punkter. Der må højst være { $most }.
visuals-check-key-twice = Nøglen “{ $key }” er brugt to gange.
visuals-check-no-value = Tegnes som 0, fordi der ikke er nogen værdi.
visuals-check-no-series = Nøglen er ikke i series, så den tegnes ikke.
visuals-check-negative-bars = { $count ->
    [one] Der er { $count } negativ værdi.
   *[other] Der er { $count } negative værdier.
} Et søjlediagram tegner dem som 0, så vis stigninger og fald i tekst eller en tabel.
visuals-check-negative-as-zero = Negative værdier tegnes som 0.
visuals-check-one-slice = Der er kun 1 element. Hvis du vil vise en andel, skal resten også være et element.
visuals-check-total-zero = Kan ikke tegnes, fordi summen er 0.
visuals-check-more-than-before = Dette er mere end trinnet før ({ $stage }), så andelen af frafald bliver negativ. Hvis tallene ikke falder for hvert trin, er bar-chart et bedre valg.
visuals-check-ranges = Skal skrives som { "{" } "<periode>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” er ikke i ranges, så den første periode vises.
visuals-check-point = Skal skrives som { "{" } "label", "values": { "{" } "<id>": tal { "}" } { "}" }.
visuals-check-heatmap-unit = Værktøjstip er nemmere at læse, når unit angiver, hvad der tælles, f.eks. “commits” eller “sessioner”.
visuals-check-heatmap-long = Kun de seneste 53 uger tegnes.
visuals-check-heatmap-short = På mindre end 2 uger ses der intet mønster. bar-chart er et bedre valg.
visuals-check-candle = Højeste kurs er lavere end åbnings- eller lukkekursen, eller laveste kurs er højere end en af dem.
visuals-check-more-candles = { $count ->
    [one] Kurserne for { $count } søjle til passer heller ikke sammen.
   *[other] Kurserne for { $count } søjler til passer heller ikke sammen.
}
visuals-check-many-columns = Der kan højst være { $count } kolonner.
visuals-check-many-rows = Der kan højst være { $count } rækker.
visuals-check-many-cells = Der er { $count } celler. Der må højst være { $most }.
visuals-check-format-unused = format bruges ikke, fordi dette ikke er en number- eller sparkline-kolonne.
visuals-check-good-when-unused = goodWhen bruges ikke, fordi dette ikke er en delta-kolonne.
visuals-check-no-column = Nøglen er ikke i columns, så den vises ikke.
visuals-check-no-sort-column = “{ $key }” er ikke i columns, så rækkerne sorteres ikke.
visuals-check-sort-sparkline = Der kan ikke sorteres efter en sparkline-kolonne.
visuals-check-json-too-large = JSON’en fylder mere end { $size } KB. Brug færre punkter, eller saml dem.
visuals-check-json = Kan ikke læses som JSON: { $error }
visuals-check-json-trailing-comma = Kan ikke læses som JSON. Fjern “,” efter det sidste element.
visuals-check-json-comment = Kan ikke læses som JSON. JSON må ikke indeholde kommentarer.
visuals-check-json-object = Skal være et JSON-objekt ({ "{" } … { "}" }).
visuals-check-no-component = Der kræves navnet på en komponent ({ $names }).
visuals-check-unknown-component = Der er ingen komponent med navnet “{ $component }” ({ $names }).
visuals-check-live-line-chart = { $component }: kan ikke bruges i et svar, fordi den kræver en kilde, der hele tiden sender data (designes separat i fase 3). Brug interactive-area-chart til tidligere data.
visuals-check-pull-to-refresh = { $component }: bruges til at trække ned for at opdatere, ikke til at vise data.
visuals-check-version = Formatets version er 1.
visuals-check-title = Med en titel kan læserne se, hvad diagrammet viser, uden at læse teksten.
visuals-check-source = Når kilden til tallene er angivet, kan læserne tjekke dem.
visuals-check-key-unused = Komponenten bruger ikke dette, så det ignoreres.
