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

visuals-show-table = Pokaż tabelę
visuals-hide-table = Ukryj tabelę
visuals-copy-json = Kopiuj JSON
visuals-json-copied = Skopiowano
visuals-source = Źródło:{ " " }
visuals-being-made = Przygotowywanie wykresu…
visuals-being-made-named = Przygotowywanie wykresu… ({ $name })
visuals-not-drawn = Nie udało się narysować wykresu
visuals-not-drawn-named = Nie udało się narysować wykresu ({ $name })
visuals-more-reasons = Jeszcze { $count }
visuals-show-block = Pokaż oryginalny blok

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Brak danych
visuals-too-little-data = Za mało danych
visuals-total = Suma
visuals-unit = szt.
visuals-trend = Trend
visuals-traffic = Ruch
visuals-earnings = Przychody
visuals-last-range = ostatnie{ " " }
visuals-share-of-total = { $share } całości
visuals-point = Punkt { $number }
visuals-nth = Punkt { $number }
visuals-since-previous-period = wobec poprzedniego okresu
visuals-item = Pozycja
visuals-value = Wartość
visuals-previous-value = Poprzednio
visuals-period = Okres
visuals-share = Udział
visuals-date = Data
visuals-interval = Przedział
visuals-stage = Etap
visuals-count = Liczba
visuals-of-previous-stage = Z poprzedniego
visuals-of-first-stage = Z pierwszego
visuals-revenue-source = Źródło
visuals-amount = Kwota
visuals-since-previous = Wobec poprzedniego
visuals-open = Otw.
visuals-high = Maks.
visuals-low = Min.
visuals-close = Zamk.
visuals-volume = Wolumen
visuals-conversion = konwersji ogółem
visuals-biggest-drop = Największy spadek:{ " " }
visuals-to-next-stage = Do następnego etapu

## A chart of the prices of a stock

visuals-candles-no-price = Brak danych
visuals-candles-as-of = Stan na { $date }
visuals-candles-volume = { " " }· Wolumen { $volume }
visuals-candles-waiting = Oczekiwanie na dane
visuals-candles-no-readout = Brak danych OHLCV
visuals-candles-loading = Wczytywanie danych…
visuals-candles-error = Nie można narysować wykresu
visuals-candles-all = Całość
visuals-candles-zoom = Przewiń, aby powiększyć
visuals-candles-pan = Przeciągnij, aby przesunąć
visuals-candles-reset = Kliknij dwukrotnie, aby zresetować
visuals-candles-reset-zoom = Zresetuj powiększenie

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Suma { $total }
visuals-table-range = Tabela pokazuje zakres „{ $range }” (inne: { $others })
visuals-table-latest = Tylko najnowsze punkty: { $shown } z { $count }
visuals-table-range-latest = Tabela pokazuje zakres „{ $range }” (inne: { $others }), tylko najnowsze punkty: { $shown } z { $count }
visuals-table-days = { $from } – { $to }: suma { $total }, aktywność w { $count ->
    [one] { $count } dniu
    [few] { $count } dniach
    [many] { $count } dniach
   *[other] { $count } dniach
} (dni o najwyższych wartościach w tabeli: { $top })
visuals-table-tab = Tabela pokazuje „{ $range }”
visuals-table-earnings = { $period }: suma { $total }
visuals-table-earnings-previous = { $period }: suma { $total } (poprzedni okres: { $previous })
visuals-table-bars = Tabela pokazuje najnowsze świece: { $shown } z { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Szukaj wierszy…
visuals-rows-count = { $count ->
    [one] { $count } wiersz
    [few] { $count } wiersze
    [many] { $count } wierszy
   *[other] { $count } wierszy
}
visuals-rows-selected = Zaznaczono: { $count }
visuals-rows-clear-selection = Odznacz
visuals-rows-default-order = Sortowanie: domyślne
visuals-rows-sort-by = Sortowanie: { $column }
visuals-rows-no-results = Brak wyników
visuals-rows-empty = Jeszcze nic tu nie ma.
visuals-rows-no-matches = Żaden wiersz nie pasuje do „{ $query }”.
visuals-rows-clear-search = Wyczyść wyszukiwanie
visuals-rows-showing = Wyświetlono { $shown } z { $total }
visuals-rows-show-more = Pokaż jeszcze { $count }

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Wymagany jest ciąg znaków.
visuals-check-text = Musi to być niepusty ciąg znaków.
visuals-check-number-missing = Wymagana jest liczba.
visuals-check-number = Musi to być liczba.
visuals-check-number-quoted = Ta liczba jest zapisana jako ciąg znaków. Usuń cudzysłów.
visuals-check-number-from-zero = Musi to być liczba nie mniejsza niż 0.
visuals-check-amount = Musi wynosić co najmniej 0.
visuals-check-negative = Wartości ujemne są niedozwolone.
visuals-check-text-or-number = Musi to być ciąg znaków lub liczba.
visuals-check-flag = Musi to być true lub false.
visuals-check-list-missing = Wymagana jest tablica.
visuals-check-list = Musi to być tablica.
visuals-check-list-short = { $count ->
    [one] Potrzebny jest co najmniej { $count } element.
    [few] Potrzebne są co najmniej { $count } elementy.
    [many] Potrzeba co najmniej { $count } elementów.
   *[other] Potrzeba co najmniej { $count } elementów.
}
visuals-check-numbers = Musi to być tablica liczb.
visuals-check-texts = Musi to być tablica ciągów znaków.
visuals-check-object = Musi to być obiekt.
visuals-check-shape = Wymagana postać: { $shape }.
visuals-check-one-of = Dozwolone wartości: { $values }.
visuals-check-unit = Musi to być ciąg najwyżej 8 znaków.
visuals-check-currency = Musi to być trzyliterowy kod ISO 4217, na przykład JPY lub USD.
visuals-check-currency-unused = Waluta nie jest używana, ponieważ style nie ma wartości currency.
visuals-check-digits = Musi to być liczba całkowita od 0 do 6.
visuals-check-sorted = Posortowano według daty.
visuals-check-same-date = { $count ->
    [one] { $count } data się powtórzyła, więc zachowano późniejszy wpis.
    [few] { $count } daty się powtórzyły, więc zachowano późniejsze wpisy.
    [many] { $count } dat się powtórzyło, więc zachowano późniejsze wpisy.
   *[other] { $count } dat się powtórzyło, więc zachowano późniejsze wpisy.
}
visuals-check-trend-short = Mała linia nie jest rysowana, ponieważ liczb jest mniej niż { $count }.
visuals-check-trend-labels = Liczba elementów musi być taka sama jak w trend.
visuals-check-trend-missing = Wymagana jest tablica liczb dla trendu.
visuals-check-bad-metric = „{ $name }” wygląda na wskaźnik, którego wzrost jest niekorzystny. Jeśli tak jest, ustaw "goodWhen": "down".
visuals-check-bad-amount = „{ $name }” wygląda na ilość, której wzrost jest niekorzystny. Jeśli tak jest, ustaw "goodWhen": "down".
visuals-check-bad-money = „{ $name }” wygląda na kwotę, której wzrost jest niekorzystny. Jeśli tak jest, ustaw "goodWhen": "down".
visuals-check-too-many = Może ich być najwyżej 8, aby kolory się nie powtarzały. Małe połącz w jedną pozycję „Inne”.
visuals-check-many-stats = Jest ich { $count }. 5 lub więcej łatwiej odczytać w tabeli.
visuals-check-many-series = Ponad 5 serii trudno odróżnić po kolorze.
visuals-check-many-channels = Ponad 5 źródeł trudno odróżnić po kolorze.
visuals-check-many-bars = Liczba pozycji: { $count }. Gdy jest ich ponad 24, część etykiet pod wykresem jest pomijana.
visuals-check-many-slices = Liczba pozycji: { $count }. Gdy jest ich 6 lub więcej, trudno odróżnić kąty, więc lepszy będzie bar-chart.
visuals-check-many-ranges = Przyciski 5 lub więcej zakresów nie mieszczą się na wąskim ekranie.
visuals-check-many-points = Liczba punktów: { $count }. Maksimum to { $most }.
visuals-check-key-twice = Klucz „{ $key }” jest użyty dwa razy.
visuals-check-no-value = Rysowane jako 0, ponieważ nie ma wartości.
visuals-check-no-series = Tego klucza nie ma w series, więc nie jest rysowany.
visuals-check-negative-bars = { $count ->
    [one] Jest { $count } wartość ujemna.
    [few] Są { $count } wartości ujemne.
    [many] Jest { $count } wartości ujemnych.
   *[other] Jest { $count } wartości ujemnych.
} Wykres słupkowy rysuje wartości ujemne jako 0, więc wzrosty i spadki pokaż w tekście lub tabeli.
visuals-check-negative-as-zero = Wartości ujemne są rysowane jako 0.
visuals-check-one-slice = Jest tylko 1 pozycja. Aby pokazać udział, dodaj też resztę jako pozycję.
visuals-check-total-zero = Nie można narysować, ponieważ suma wynosi 0.
visuals-check-more-than-before = To więcej niż w poprzednim etapie ({ $stage }), więc utracony udział jest ujemny. Jeśli wartości nie maleją z każdym etapem, lepszy będzie bar-chart.
visuals-check-ranges = Wymagana postać: { "{" } "<zakres>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = W ranges nie ma „{ $range }”, więc pokazywany jest pierwszy zakres.
visuals-check-point = Wymagana postać: { "{" } "label", "values": { "{" } "<id>": liczba { "}" } { "}" }.
visuals-check-heatmap-unit = Podpowiedzi są czytelniejsze, gdy unit określa, co jest liczone, na przykład „commity” lub „sesje”.
visuals-check-heatmap-long = Rysowane są tylko ostatnie 53 tygodnie.
visuals-check-heatmap-short = W okresie krótszym niż 2 tygodnie nie widać prawidłowości. Lepszy będzie bar-chart.
visuals-check-candle = Cena maksymalna jest niższa od ceny otwarcia lub zamknięcia albo cena minimalna jest wyższa od jednej z nich.
visuals-check-more-candles = { $count ->
    [one] Ceny { $count } kolejnej świecy też się nie zgadzają.
    [few] Ceny { $count } kolejnych świec też się nie zgadzają.
    [many] Ceny { $count } kolejnych świec też się nie zgadzają.
   *[other] Ceny { $count } kolejnych świec też się nie zgadzają.
}
visuals-check-many-columns = Maksymalna liczba kolumn: { $count }.
visuals-check-many-rows = Maksymalna liczba wierszy: { $count }.
visuals-check-many-cells = Liczba komórek: { $count }. Maksimum to { $most }.
visuals-check-format-unused = format nie jest używany, ponieważ to nie jest kolumna number ani sparkline.
visuals-check-good-when-unused = goodWhen nie jest używane, ponieważ to nie jest kolumna delta.
visuals-check-no-column = Tego klucza nie ma w columns, więc nie jest pokazywany.
visuals-check-no-sort-column = W columns nie ma „{ $key }”, więc wiersze nie są sortowane.
visuals-check-sort-sparkline = Nie można sortować według kolumny sparkline.
visuals-check-json-too-large = JSON ma ponad { $size } KB. Użyj mniejszej liczby punktów lub je pogrupuj.
visuals-check-json = Nie można odczytać tego jako JSON: { $error }
visuals-check-json-trailing-comma = Nie można odczytać tego jako JSON. Usuń „,” po ostatnim elemencie.
visuals-check-json-comment = Nie można odczytać tego jako JSON. JSON nie może zawierać komentarzy.
visuals-check-json-object = Musi to być obiekt JSON ({ "{" } … { "}" }).
visuals-check-no-component = Wymagana jest nazwa komponentu ({ $names }).
visuals-check-unknown-component = Nie ma komponentu „{ $component }” ({ $names }).
visuals-check-live-line-chart = { $component }: nie można go użyć w odpowiedzi, bo wymaga źródła, które stale przesyła dane (zostanie zaprojektowany osobno, w etapie 3). Dla danych z przeszłości użyj interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: służy do odświeżania przez przeciągnięcie w dół, a nie do pokazywania danych.
visuals-check-version = Wersja formatu to 1.
visuals-check-title = Dzięki tytułowi wiadomo, co pokazuje wykres, bez czytania tekstu.
visuals-check-source = Gdy podane jest źródło liczb, czytelnicy mogą je sprawdzić.
visuals-check-key-unused = Ten komponent tego nie używa, więc jest to ignorowane.
