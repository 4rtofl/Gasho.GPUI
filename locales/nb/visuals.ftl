# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } sek
visuals-minutes-seconds = { $minutes } min { $seconds } sek
visuals-minutes = { $minutes } min
visuals-hours-minutes = { $hours } t { $minutes } min
visuals-hours = { $hours } t

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Vis tabell
visuals-hide-table = Skjul tabell
visuals-copy-json = Kopier JSON
visuals-json-copied = Kopiert
visuals-source = Kilde:{ " " }
visuals-being-made = Forbereder et diagram …
visuals-being-made-named = Forbereder et diagram … ({ $name })
visuals-not-drawn = Kunne ikke tegne diagrammet
visuals-not-drawn-named = Kunne ikke tegne diagrammet ({ $name })
visuals-more-reasons = { $count } til
visuals-show-block = Vis den opprinnelige blokken

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Ingen data
visuals-too-little-data = Ikke nok data
visuals-total = Totalt
visuals-unit = stk.
visuals-trend = Trend
visuals-traffic = Trafikk
visuals-earnings = Inntekter
visuals-last-range = siste{ " " }
visuals-share-of-total = { $share } av totalen
visuals-point = Punkt { $number }
visuals-nth = Punkt { $number }
visuals-since-previous-period = mot forrige periode
visuals-item = Element
visuals-value = Verdi
visuals-previous-value = Forrige
visuals-period = Periode
visuals-share = Andel
visuals-date = Dato
visuals-interval = Intervall
visuals-stage = Trinn
visuals-count = Antall
visuals-of-previous-stage = Av forrige
visuals-of-first-stage = Av første
visuals-revenue-source = Kilde
visuals-amount = Beløp
visuals-since-previous = Mot forrige
visuals-open = Åpning
visuals-high = Høy
visuals-low = Lav
visuals-close = Slutt
visuals-volume = Volum
visuals-conversion = total konvertering
visuals-biggest-drop = Største frafall:{ " " }
visuals-to-next-stage = Til neste trinn

## A chart of the prices of a stock

visuals-candles-no-price = Ingen data
visuals-candles-as-of = Per { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = Venter på data
visuals-candles-no-readout = Ingen OHLCV-data
visuals-candles-loading = Laster inn data …
visuals-candles-error = Kan ikke tegne diagrammet
visuals-candles-all = Alt
visuals-candles-zoom = Rull for å zoome
visuals-candles-pan = Dra for å flytte
visuals-candles-reset = Dobbeltklikk for å tilbakestille
visuals-candles-reset-zoom = Tilbakestill zoom

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Totalt { $total }
visuals-table-range = Tabellen viser perioden «{ $range }» (andre: { $others })
visuals-table-latest = Bare de siste { $shown } av { $count } punkter
visuals-table-range-latest = Tabellen viser perioden «{ $range }» (andre: { $others }), bare de siste { $shown } av { $count } punkter
visuals-table-days = { $from } – { $to }: totalt { $total }, aktivitet på { $count ->
    [one] { $count } dag
   *[other] { $count } dager
} (tabellen viser de { $top } dagene med mest)
visuals-table-tab = Tabellen viser «{ $range }»
visuals-table-earnings = { $period }: totalt { $total }
visuals-table-earnings-previous = { $period }: totalt { $total } (forrige periode: { $previous })
visuals-table-bars = Tabellen viser de siste { $shown } av { $count } stolper

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Søk i rader …
visuals-rows-count = { $count ->
    [one] { $count } rad
   *[other] { $count } rader
}
visuals-rows-selected = { $count } valgt
visuals-rows-clear-selection = Fjern valg
visuals-rows-default-order = Sorter: standardrekkefølge
visuals-rows-sort-by = Sorter: { $column }
visuals-rows-no-results = Ingen resultater
visuals-rows-empty = Det er ingenting her ennå.
visuals-rows-no-matches = Ingen rader samsvarer med «{ $query }».
visuals-rows-clear-search = Tøm søket
visuals-rows-showing = Viser { $shown } av { $total }
visuals-rows-show-more = Vis { $count } til

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = En streng er påkrevd.
visuals-check-text = Må være en streng som ikke er tom.
visuals-check-number-missing = Et tall er påkrevd.
visuals-check-number = Må være et tall.
visuals-check-number-quoted = Dette tallet er skrevet som en streng. Fjern anførselstegnene.
visuals-check-number-from-zero = Må være et tall som er 0 eller mer.
visuals-check-amount = Må være 0 eller mer.
visuals-check-negative = Kan ikke ha negative verdier.
visuals-check-text-or-number = Må være en streng eller et tall.
visuals-check-flag = Må være true eller false.
visuals-check-list-missing = En array er påkrevd.
visuals-check-list = Må være en array.
visuals-check-list-short = { $count ->
    [one] Trenger minst { $count } element.
   *[other] Trenger minst { $count } elementer.
}
visuals-check-numbers = Må være en array med tall.
visuals-check-texts = Må være en array med strenger.
visuals-check-object = Må være et objekt.
visuals-check-shape = Må skrives som { $shape }.
visuals-check-one-of = Må være en av disse: { $values }.
visuals-check-unit = Må være en streng på opptil 8 tegn.
visuals-check-currency = Må være en ISO 4217-kode på tre bokstaver, for eksempel JPY eller USD.
visuals-check-currency-unused = Valutaen brukes ikke, fordi style ikke er currency.
visuals-check-digits = Må være et heltall, 0–6.
visuals-check-sorted = Sortert etter dato.
visuals-check-same-date = { $count ->
    [one] { $count } dato var gjentatt, så den siste ble beholdt.
   *[other] { $count } datoer var gjentatt, så de siste ble beholdt.
}
visuals-check-trend-short = Den lille linjen tegnes ikke, fordi det er færre enn { $count } tall.
visuals-check-trend-labels = Må ha like mange elementer som trend.
visuals-check-trend-missing = En array med tall for trenden er påkrevd.
visuals-check-bad-metric = «{ $name }» ser ut som en måleverdi som er verre jo høyere den er. Hvis det stemmer, bruker du "goodWhen": "down".
visuals-check-bad-amount = «{ $name }» ser ut som en mengde som er verre jo større den er. Hvis det stemmer, bruker du "goodWhen": "down".
visuals-check-bad-money = «{ $name }» ser ut som et beløp som er verre jo høyere det er. Hvis det stemmer, bruker du "goodWhen": "down".
visuals-check-too-many = Det kan være opptil 8, slik at ingen farge brukes to ganger. Slå sammen de små til «Annet».
visuals-check-many-stats = Det er { $count }. 5 eller flere er lettere å lese i en tabell.
visuals-check-many-series = Mer enn 5 serier er vanskelige å skille på fargen.
visuals-check-many-channels = Mer enn 5 kilder er vanskelige å skille på fargen.
visuals-check-many-bars = Det er { $count } elementer. Med mer enn 24 utelates noen av etikettene under diagrammet.
visuals-check-many-slices = Det er { $count } elementer. Vinklene er vanskelige å skille når det er 6 eller flere, så bar-chart er et bedre valg.
visuals-check-many-ranges = Knappene for 5 eller flere perioder får ikke plass på en smal skjerm.
visuals-check-many-points = Det er { $count } punkter. Grensen er { $most }.
visuals-check-key-twice = Nøkkelen «{ $key }» er brukt to ganger.
visuals-check-no-value = Tegnes som 0, fordi det ikke finnes noen verdi.
visuals-check-no-series = Denne nøkkelen finnes ikke i series, så den tegnes ikke.
visuals-check-negative-bars = { $count ->
    [one] Det er { $count } negativ verdi.
   *[other] Det er { $count } negative verdier.
} Et stolpediagram tegner dem som 0, så vis økninger og nedganger i tekst eller en tabell.
visuals-check-negative-as-zero = Negative verdier tegnes som 0.
visuals-check-one-slice = Det er bare 1 element. Hvis du vil vise en andel, gjør du resten til et element også.
visuals-check-total-zero = Kan ikke tegnes, fordi totalen er 0.
visuals-check-more-than-before = Dette er mer enn trinnet før ({ $stage }), så andelen som faller fra, blir negativ. Hvis tallene ikke går ned for hvert trinn, er bar-chart et bedre valg.
visuals-check-ranges = Må skrives som { "{" } "<periode>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = «{ $range }» finnes ikke i ranges, så den første perioden vises.
visuals-check-point = Må skrives som { "{" } "label", "values": { "{" } "<id>": tall { "}" } { "}" }.
visuals-check-heatmap-unit = Verktøytips er lettere å lese når unit sier hva som telles, for eksempel «commits» eller «økter».
visuals-check-heatmap-long = Bare de siste 53 ukene tegnes.
visuals-check-heatmap-short = På mindre enn 2 uker vises det ikke noe mønster. bar-chart er et bedre valg.
visuals-check-candle = Høy er lavere enn åpning eller slutt, eller lav er høyere enn en av dem.
visuals-check-more-candles = { $count ->
    [one] Kursene for { $count } stolpe til stemmer heller ikke.
   *[other] Kursene for { $count } stolper til stemmer heller ikke.
}
visuals-check-many-columns = Det kan være opptil { $count } kolonner.
visuals-check-many-rows = Det kan være opptil { $count } rader.
visuals-check-many-cells = Det er { $count } celler. Grensen er { $most }.
visuals-check-format-unused = format brukes ikke, fordi dette ikke er en number- eller sparkline-kolonne.
visuals-check-good-when-unused = goodWhen brukes ikke, fordi dette ikke er en delta-kolonne.
visuals-check-no-column = Denne nøkkelen finnes ikke i columns, så den vises ikke.
visuals-check-no-sort-column = «{ $key }» finnes ikke i columns, så radene sorteres ikke.
visuals-check-sort-sparkline = Kan ikke sortere etter en sparkline-kolonne.
visuals-check-json-too-large = JSON-dataene er over { $size } KB. Bruk færre punkter, eller slå dem sammen.
visuals-check-json = Kan ikke leses som JSON: { $error }
visuals-check-json-trailing-comma = Kan ikke leses som JSON. Fjern «,» etter det siste elementet.
visuals-check-json-comment = Kan ikke leses som JSON. JSON kan ikke ha kommentarer.
visuals-check-json-object = Må være et JSON-objekt ({ "{" } … { "}" }).
visuals-check-no-component = Navnet på en komponent er påkrevd ({ $names }).
visuals-check-unknown-component = Det finnes ingen komponent som heter «{ $component }» ({ $names }).
visuals-check-live-line-chart = { $component }: kan ikke brukes i et svar, fordi den trenger en kilde som sender data hele tiden (utformes for seg, i trinn 3). Bruk interactive-area-chart for historiske data.
visuals-check-pull-to-refresh = { $component }: denne er for å dra ned og oppdatere, ikke for å vise data.
visuals-check-version = Versjonen av formatet er 1.
visuals-check-title = Med en tittel er det tydelig hva diagrammet viser, uten at man må lese teksten.
visuals-check-source = Når kilden til tallene er oppgitt, kan leserne kontrollere dem.
visuals-check-key-unused = Denne komponenten bruker ikke dette, så det ignoreres.
