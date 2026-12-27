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

visuals-show-table = Afișează tabelul
visuals-hide-table = Ascunde tabelul
visuals-copy-json = Copiază JSON
visuals-json-copied = Copiat
visuals-source = Sursă:{ " " }
visuals-being-made = Se pregătește un grafic…
visuals-being-made-named = Se pregătește un grafic… ({ $name })
visuals-not-drawn = Nu s-a putut desena graficul
visuals-not-drawn-named = Nu s-a putut desena graficul ({ $name })
visuals-more-reasons = încă { $count }
visuals-show-block = Afișează blocul original

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Nu există date
visuals-too-little-data = Date insuficiente
visuals-total = Total
visuals-unit = elemente
visuals-trend = Tendință
visuals-traffic = Trafic
visuals-earnings = Câștiguri
visuals-last-range = ultimele{ " " }
visuals-share-of-total = { $share } din total
visuals-point = Punctul { $number }
visuals-nth = Punctul { $number }
visuals-since-previous-period = față de perioada anterioară
visuals-item = Element
visuals-value = Valoare
visuals-previous-value = Valoare anterioară
visuals-period = Perioadă
visuals-share = Pondere
visuals-date = Dată
visuals-interval = Interval
visuals-stage = Etapă
visuals-count = Număr
visuals-of-previous-stage = Din etapa anterioară
visuals-of-first-stage = Din prima etapă
visuals-revenue-source = Sursă
visuals-amount = Sumă
visuals-since-previous = Variație
visuals-open = Desch.
visuals-high = Max.
visuals-low = Min.
visuals-close = Înch.
visuals-volume = Volum
visuals-conversion = conversie totală
visuals-biggest-drop = Cea mai mare scădere:{ " " }
visuals-to-next-stage = Spre etapa următoare

## A chart of the prices of a stock

visuals-candles-no-price = Nu există date
visuals-candles-as-of = La { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = Se așteaptă datele
visuals-candles-no-readout = Nu există date OHLCV
visuals-candles-loading = Se încarcă datele…
visuals-candles-error = Graficul nu poate fi desenat
visuals-candles-all = Tot
visuals-candles-zoom = Derulați pentru zoom
visuals-candles-pan = Trageți pentru a deplasa
visuals-candles-reset = Dublu clic pentru a reveni
visuals-candles-reset-zoom = Resetează zoomul

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Total { $total }
visuals-table-range = Tabelul arată intervalul „{ $range }” (altele: { $others })
visuals-table-latest = Doar cele mai recente puncte: { $shown } din { $count }
visuals-table-range-latest = Tabelul arată intervalul „{ $range }” (altele: { $others }), doar cele mai recente puncte: { $shown } din { $count }
visuals-table-days = { $from } – { $to }: total { $total }, activitate în { $count ->
    [one] { $count } zi
    [few] { $count } zile
   *[other] { $count } de zile
} (tabelul arată cele mai active { $top } zile)
visuals-table-tab = Tabelul arată „{ $range }”
visuals-table-earnings = { $period }: total { $total }
visuals-table-earnings-previous = { $period }: total { $total } (perioada anterioară: { $previous })
visuals-table-bars = Tabelul arată cele mai recente bare: { $shown } din { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Caută rânduri…
visuals-rows-count = { $count ->
    [one] { $count } rând
    [few] { $count } rânduri
   *[other] { $count } de rânduri
}
visuals-rows-selected = Selectate: { $count }
visuals-rows-clear-selection = Deselectează
visuals-rows-default-order = Sortare: ordinea implicită
visuals-rows-sort-by = Sortare: { $column }
visuals-rows-no-results = Niciun rezultat
visuals-rows-empty = Nu există nimic aici deocamdată.
visuals-rows-no-matches = Niciun rând nu conține „{ $query }”.
visuals-rows-clear-search = Șterge căutarea
visuals-rows-showing = Se afișează { $shown } din { $total }
visuals-rows-show-more = Afișează încă { $count }

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Este necesar un șir de caractere.
visuals-check-text = Trebuie să fie un șir de caractere nevid.
visuals-check-number-missing = Este necesar un număr.
visuals-check-number = Trebuie să fie un număr.
visuals-check-number-quoted = Acest număr este scris ca șir de caractere. Eliminați ghilimelele.
visuals-check-number-from-zero = Trebuie să fie un număr mai mare sau egal cu 0.
visuals-check-amount = Trebuie să fie mai mare sau egal cu 0.
visuals-check-negative = Nu poate avea valori negative.
visuals-check-text-or-number = Trebuie să fie un șir de caractere sau un număr.
visuals-check-flag = Trebuie să fie true sau false.
visuals-check-list-missing = Este necesară o matrice.
visuals-check-list = Trebuie să fie o matrice.
visuals-check-list-short = { $count ->
    [one] Este necesar cel puțin { $count } element.
    [few] Sunt necesare cel puțin { $count } elemente.
   *[other] Sunt necesare cel puțin { $count } de elemente.
}
visuals-check-numbers = Trebuie să fie o matrice de numere.
visuals-check-texts = Trebuie să fie o matrice de șiruri de caractere.
visuals-check-object = Trebuie să fie un obiect.
visuals-check-shape = Trebuie scris ca { $shape }.
visuals-check-one-of = Trebuie să fie una dintre valorile: { $values }.
visuals-check-unit = Trebuie să fie un șir de cel mult 8 caractere.
visuals-check-currency = Trebuie să fie un cod ISO 4217 din trei litere, de exemplu JPY sau USD.
visuals-check-currency-unused = Moneda nu este folosită, pentru că style nu este currency.
visuals-check-digits = Trebuie să fie un număr întreg, 0–6.
visuals-check-sorted = Sortat după dată.
visuals-check-same-date = { $count ->
    [one] { $count } dată se repeta, așa că s-a păstrat ultima apariție.
    [few] { $count } date se repetau, așa că s-au păstrat ultimele apariții.
   *[other] { $count } de date se repetau, așa că s-au păstrat ultimele apariții.
}
visuals-check-trend-short = Linia mică nu este desenată, pentru că sunt mai puțin de { $count } numere.
visuals-check-trend-labels = Trebuie să aibă tot atâtea elemente ca trend.
visuals-check-trend-missing = Este necesară o matrice de numere pentru tendință.
visuals-check-bad-metric = „{ $name }” pare un indicator care se înrăutățește când crește. Dacă este așa, setați "goodWhen": "down".
visuals-check-bad-amount = „{ $name }” pare o cantitate care se înrăutățește când crește. Dacă este așa, setați "goodWhen": "down".
visuals-check-bad-money = „{ $name }” pare o sumă de bani care se înrăutățește când crește. Dacă este așa, setați "goodWhen": "down".
visuals-check-too-many = Pot fi cel mult 8, pentru ca nicio culoare să nu se repete. Grupați-le pe cele mici în „Altele”.
visuals-check-many-stats = Numărul de elemente este { $count }. De la 5 în sus, sunt mai ușor de citit într-un tabel.
visuals-check-many-series = Mai mult de 5 serii sunt greu de deosebit după culoare.
visuals-check-many-channels = Mai mult de 5 surse sunt greu de deosebit după culoare.
visuals-check-many-bars = Numărul de elemente este { $count }. Peste 24, unele etichete de sub grafic sunt omise.
visuals-check-many-slices = Numărul de elemente este { $count }. De la 6 în sus, unghiurile sunt greu de deosebit, așa că bar-chart este o alegere mai bună.
visuals-check-many-ranges = Butoanele pentru 5 sau mai multe intervale nu încap pe un ecran îngust.
visuals-check-many-points = Numărul de puncte este { $count }. Maximul este { $most }.
visuals-check-key-twice = Cheia „{ $key }” este folosită de două ori.
visuals-check-no-value = Se desenează ca 0, pentru că nu există o valoare.
visuals-check-no-series = Această cheie nu este în series, așa că nu este desenată.
visuals-check-negative-bars = { $count ->
    [one] Există { $count } valoare negativă.
    [few] Există { $count } valori negative.
   *[other] Există { $count } de valori negative.
} Un grafic cu bare le desenează ca 0, așa că prezentați creșterile și scăderile în text sau într-un tabel.
visuals-check-negative-as-zero = Valorile negative sunt desenate ca 0.
visuals-check-one-slice = Există un singur element. Pentru a arăta o pondere, adăugați și restul ca element.
visuals-check-total-zero = Nu se poate desena, pentru că totalul este 0.
visuals-check-more-than-before = Este mai mult decât în etapa anterioară ({ $stage }), așa că ponderea pierdută este negativă. Dacă valorile nu scad la fiecare etapă, bar-chart este o alegere mai bună.
visuals-check-ranges = Trebuie scris ca { "{" } "<interval>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = „{ $range }” nu este în ranges, așa că se afișează primul interval.
visuals-check-point = Trebuie scris ca { "{" } "label", "values": { "{" } "<id>": număr { "}" } { "}" }.
visuals-check-heatmap-unit = Tooltipurile sunt mai ușor de citit când unit spune ce se numără, de exemplu „commituri” sau „sesiuni”.
visuals-check-heatmap-long = Se desenează doar cele mai recente 53 de săptămâni.
visuals-check-heatmap-short = În mai puțin de 2 săptămâni nu se vede niciun tipar. bar-chart este o alegere mai bună.
visuals-check-candle = Maximul este sub valoarea de deschidere sau de închidere ori minimul este peste una dintre ele.
visuals-check-more-candles = { $count ->
    [one] Nici prețurile din încă { $count } bară nu se potrivesc.
    [few] Nici prețurile din încă { $count } bare nu se potrivesc.
   *[other] Nici prețurile din încă { $count } de bare nu se potrivesc.
}
visuals-check-many-columns = Pot fi cel mult { $count } coloane.
visuals-check-many-rows = Pot fi cel mult { $count } de rânduri.
visuals-check-many-cells = Numărul de celule este { $count }. Maximul este { $most }.
visuals-check-format-unused = format nu este folosit, pentru că aceasta nu este o coloană number sau sparkline.
visuals-check-good-when-unused = goodWhen nu este folosit, pentru că aceasta nu este o coloană delta.
visuals-check-no-column = Această cheie nu este în columns, așa că nu este afișată.
visuals-check-no-sort-column = „{ $key }” nu este în columns, așa că rândurile nu sunt sortate.
visuals-check-sort-sparkline = Nu se poate sorta după o coloană sparkline.
visuals-check-json-too-large = JSON-ul depășește { $size } KB. Folosiți mai puține puncte sau grupați-le.
visuals-check-json = Nu se poate citi ca JSON: { $error }
visuals-check-json-trailing-comma = Nu se poate citi ca JSON. Eliminați „,” de după ultimul element.
visuals-check-json-comment = Nu se poate citi ca JSON. Un JSON nu poate conține comentarii.
visuals-check-json-object = Trebuie să fie un obiect JSON ({ "{" } … { "}" }).
visuals-check-no-component = Este necesar numele unei componente ({ $names }).
visuals-check-unknown-component = Nu există componenta „{ $component }” ({ $names }).
visuals-check-live-line-chart = { $component }: nu poate fi folosită într-un răspuns, pentru că are nevoie de o sursă care trimite date continuu (va fi proiectată separat, în etapa 3). Pentru date din trecut, folosiți interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: servește la reîmprospătare prin tragere în jos, nu la afișarea datelor.
visuals-check-version = Versiunea formatului este 1.
visuals-check-title = Cu un titlu, se înțelege ce arată graficul fără a citi textul.
visuals-check-source = Cu sursa numerelor, cititorii le pot verifica.
visuals-check-key-unused = Această componentă nu folosește acest câmp, așa că este ignorat.
