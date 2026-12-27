# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } mp
visuals-minutes-seconds = { $minutes } perc { $seconds } mp
visuals-minutes = { $minutes } perc
visuals-hours-minutes = { $hours } óra { $minutes } perc
visuals-hours = { $hours } óra

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = Táblázat megjelenítése
visuals-hide-table = Táblázat elrejtése
visuals-copy-json = JSON másolása
visuals-json-copied = Másolva
visuals-source = Forrás:{ " " }
visuals-being-made = Diagram készítése…
visuals-being-made-named = Diagram készítése… ({ $name })
visuals-not-drawn = Nem sikerült megrajzolni a diagramot
visuals-not-drawn-named = Nem sikerült megrajzolni a diagramot ({ $name })
visuals-more-reasons = Még { $count }
visuals-show-block = Az eredeti blokk megjelenítése

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Nincs adat
visuals-too-little-data = Nincs elég adat
visuals-total = Összesen
visuals-unit = db
visuals-trend = Trend
visuals-traffic = Forgalom
visuals-earnings = Bevétel
visuals-last-range = utolsó{ " " }
visuals-share-of-total = { $share } az összesből
visuals-point = { $number }. pont
visuals-nth = { $number }. pont
visuals-since-previous-period = az előző időszakhoz képest
visuals-item = Elem
visuals-value = Érték
visuals-previous-value = Előző érték
visuals-period = Időszak
visuals-share = Arány
visuals-date = Dátum
visuals-interval = Intervallum
visuals-stage = Szakasz
visuals-count = Darabszám
visuals-of-previous-stage = Az előzőhöz képest
visuals-of-first-stage = Az elsőhöz képest
visuals-revenue-source = Forrás
visuals-amount = Összeg
visuals-since-previous = Előző időszakhoz képest
visuals-open = Nyitó
visuals-high = Max.
visuals-low = Min.
visuals-close = Záró
visuals-volume = Forgalom
visuals-conversion = teljes konverzió
visuals-biggest-drop = Legnagyobb lemorzsolódás:{ " " }
visuals-to-next-stage = A következő szakaszig

## A chart of the prices of a stock

visuals-candles-no-price = Nincs adat
visuals-candles-as-of = Állapot: { $date }
visuals-candles-volume = { " " }· Forgalom: { $volume }
visuals-candles-waiting = Várakozás az adatokra
visuals-candles-no-readout = Nincs OHLCV-adat
visuals-candles-loading = Adatok betöltése…
visuals-candles-error = A diagram nem rajzolható meg
visuals-candles-all = Teljes
visuals-candles-zoom = Nagyítás görgetéssel
visuals-candles-pan = Mozgatás húzással
visuals-candles-reset = Visszaállítás dupla kattintással
visuals-candles-reset-zoom = Nagyítás visszaállítása

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Összesen { $total }
visuals-table-range = A táblázat ezt az időszakot mutatja: „{ $range }” (továbbiak: { $others })
visuals-table-latest = Csak a legutóbbi { $shown } pont ({ $count } közül)
visuals-table-range-latest = A táblázat ezt az időszakot mutatja: „{ $range }” (továbbiak: { $others }), és csak a legutóbbi { $shown } pontot ({ $count } közül)
visuals-table-days = { $from } – { $to }: összesen { $total }, { $count } aktív nap (a táblázat a legaktívabb { $top } napot mutatja)
visuals-table-tab = A táblázat ezt mutatja: „{ $range }”
visuals-table-earnings = { $period }: összesen { $total }
visuals-table-earnings-previous = { $period }: összesen { $total } (előző időszak: { $previous })
visuals-table-bars = A táblázat a legutóbbi { $shown } gyertyát mutatja ({ $count } közül)

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Sorok keresése…
visuals-rows-count = { $count } sor
visuals-rows-selected = { $count } kijelölve
visuals-rows-clear-selection = Kijelölés törlése
visuals-rows-default-order = Rendezés: alapértelmezett sorrend
visuals-rows-sort-by = Rendezés: { $column }
visuals-rows-no-results = Nincs találat
visuals-rows-empty = Itt még nincs semmi.
visuals-rows-no-matches = Egy sor sem egyezik ezzel: „{ $query }”.
visuals-rows-clear-search = Keresés törlése
visuals-rows-showing = { $shown } / { $total } látható
visuals-rows-show-more = További { $count } megjelenítése

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Karakterlánc szükséges.
visuals-check-text = Nem üres karakterláncnak kell lennie.
visuals-check-number-missing = Szám szükséges.
visuals-check-number = Számnak kell lennie.
visuals-check-number-quoted = Ez a szám karakterláncként van megadva. Távolítsa el az idézőjeleket.
visuals-check-number-from-zero = 0-nak vagy annál nagyobb számnak kell lennie.
visuals-check-amount = Legalább 0-nak kell lennie.
visuals-check-negative = Nem lehetnek negatív értékek.
visuals-check-text-or-number = Karakterláncnak vagy számnak kell lennie.
visuals-check-flag = Az értéke csak true vagy false lehet.
visuals-check-list-missing = Tömb szükséges.
visuals-check-list = Tömbnek kell lennie.
visuals-check-list-short = Legalább { $count } elem szükséges.
visuals-check-numbers = Számokból álló tömbnek kell lennie.
visuals-check-texts = Karakterláncokból álló tömbnek kell lennie.
visuals-check-object = Objektumnak kell lennie.
visuals-check-shape = Ebben a formában kell megadni: { $shape }.
visuals-check-one-of = Ezek egyikének kell lennie: { $values }.
visuals-check-unit = Legfeljebb 8 karakteres karakterláncnak kell lennie.
visuals-check-currency = Hárombetűs ISO 4217-kódnak kell lennie, például JPY vagy USD.
visuals-check-currency-unused = A pénznem nincs használatban, mert a style értéke nem currency.
visuals-check-digits = 0 és 6 közötti egész számnak kell lennie.
visuals-check-sorted = Dátum szerint rendezve.
visuals-check-same-date = { $count } dátum ismétlődött, ezért a későbbi maradt meg.
visuals-check-trend-short = A kis vonal nem jelenik meg, mert kevesebb mint { $count } szám van.
visuals-check-trend-labels = Ugyanannyi elemnek kell lennie, mint a trend tömbben.
visuals-check-trend-missing = A trendhez számokból álló tömb szükséges.
visuals-check-bad-metric = „{ $name }” olyan mutatónak tűnik, amelynél a növekedés kedvezőtlen. Ha így van, adja meg ezt: "goodWhen": "down".
visuals-check-bad-amount = „{ $name }” olyan mennyiségnek tűnik, amelynél a növekedés kedvezőtlen. Ha így van, adja meg ezt: "goodWhen": "down".
visuals-check-bad-money = „{ $name }” olyan pénzösszegnek tűnik, amelynél a növekedés kedvezőtlen. Ha így van, adja meg ezt: "goodWhen": "down".
visuals-check-too-many = Legfeljebb 8 lehet, hogy egyik szín se ismétlődjön. A kicsiket vonja össze „Egyéb” néven.
visuals-check-many-stats = { $count } van belőlük. 5 vagy több esetén a táblázat olvashatóbb.
visuals-check-many-series = 5-nél több adatsor szín alapján nehezen különböztethető meg.
visuals-check-many-channels = 5-nél több forrás szín alapján nehezen különböztethető meg.
visuals-check-many-bars = { $count } elem van. 24-nél több esetén a diagram alatti címkék egy része kimarad.
visuals-check-many-slices = { $count } elem van. 6 vagy több elem szögei nehezen különböztethetők meg, ezért a bar-chart jobb választás.
visuals-check-many-ranges = 5 vagy több időszak gombjai nem férnek el keskeny képernyőn.
visuals-check-many-points = { $count } pont van. Legfeljebb { $most } lehet.
visuals-check-key-twice = Kétszer szerepel ez a kulcs: „{ $key }”.
visuals-check-no-value = 0-ként jelenik meg, mert nincs értéke.
visuals-check-no-series = Ez a kulcs nincs a series tömbben, ezért nem jelenik meg.
visuals-check-negative-bars = { $count } negatív érték van. Az oszlopdiagram ezeket 0-ként ábrázolja, ezért a növekedést és a csökkenést szövegben vagy táblázatban mutassa be.
visuals-check-negative-as-zero = A negatív értékek 0-ként jelennek meg.
visuals-check-one-slice = Csak 1 elem van. Az arány bemutatásához a maradékot is vegye fel elemként.
visuals-check-total-zero = Nem rajzolható meg, mert az összeg 0.
visuals-check-more-than-before = Ez több, mint az előző szakasz ({ $stage }), ezért a lemorzsolódás aránya negatív. Ha nem minden szakaszban csökken, a bar-chart jobb választás.
visuals-check-ranges = Ebben a formában kell megadni: { "{" } "<időszak>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = „{ $range }” nincs a ranges objektumban, ezért az első időszak látható.
visuals-check-point = Ebben a formában kell megadni: { "{" } "label", "values": { "{" } "<id>": szám { "}" } { "}" }.
visuals-check-heatmap-unit = Az elemleírások olvashatóbbak, ha a unit megadja, mit számol, például „commit” vagy „munkamenet”.
visuals-check-heatmap-long = Csak a legutóbbi 53 hét jelenik meg.
visuals-check-heatmap-short = 2 hétnél rövidebb időszakban nem látszik mintázat. A bar-chart jobb választás.
visuals-check-candle = A maximum a nyitó vagy a záró érték alatt van, vagy a minimum valamelyik fölött.
visuals-check-more-candles = További { $count } gyertya értékei is ellentmondásosak.
visuals-check-many-columns = Legfeljebb { $count } oszlop lehet.
visuals-check-many-rows = Legfeljebb { $count } sor lehet.
visuals-check-many-cells = { $count } cella van. Legfeljebb { $most } lehet.
visuals-check-format-unused = A format nincs használatban, mert ez nem number vagy sparkline oszlop.
visuals-check-good-when-unused = A goodWhen nincs használatban, mert ez nem delta oszlop.
visuals-check-no-column = Ez a kulcs nincs a columns tömbben, ezért nem jelenik meg.
visuals-check-no-sort-column = „{ $key }” nincs a columns tömbben, ezért a sorok nincsenek rendezve.
visuals-check-sort-sparkline = Sparkline oszlop szerint nem lehet rendezni.
visuals-check-json-too-large = A JSON nagyobb, mint { $size } KB. Használjon kevesebb pontot, vagy vonja össze őket.
visuals-check-json = Nem olvasható JSON-ként: { $error }
visuals-check-json-trailing-comma = Nem olvasható JSON-ként. Törölje az utolsó elem utáni „,” jelet.
visuals-check-json-comment = Nem olvasható JSON-ként. A JSON nem tartalmazhat megjegyzést.
visuals-check-json-object = JSON-objektumnak kell lennie ({ "{" } … { "}" }).
visuals-check-no-component = Meg kell adni egy összetevő nevét ({ $names }).
visuals-check-unknown-component = Nincs „{ $component }” nevű összetevő ({ $names }).
visuals-check-live-line-chart = { $component }: válaszban nem használható, mert folyamatosan adatot küldő forrás kell hozzá (a tervezése külön, a 3. szakaszban történik). Múltbeli adatokhoz használja ezt: interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: lehúzással való frissítésre szolgál, nem adatok megjelenítésére.
visuals-check-version = A formátum verziója 1.
visuals-check-title = Ha van címe, a szöveg elolvasása nélkül is egyértelmű, mit mutat a diagram.
visuals-check-source = Ha megadja a számok forrását, az olvasók ellenőrizhetik őket.
visuals-check-key-unused = Ez az összetevő nem használja ezt, ezért figyelmen kívül marad.
