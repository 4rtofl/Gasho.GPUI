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

visuals-show-table = Mostra tabella
visuals-hide-table = Nascondi tabella
visuals-copy-json = Copia JSON
visuals-json-copied = Copiato
visuals-source = Fonte:{ " " }
visuals-being-made = Preparazione del grafico in corso…
visuals-being-made-named = Preparazione del grafico in corso… ({ $name })
visuals-not-drawn = Impossibile disegnare il grafico
visuals-not-drawn-named = Impossibile disegnare il grafico ({ $name })
visuals-more-reasons = { $count ->
    [one] { $count } altro
   *[other] Altri { $count }
}
visuals-show-block = Mostra il blocco originale

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Nessun dato
visuals-too-little-data = Dati insufficienti
visuals-total = Totale
visuals-unit = elementi
visuals-trend = Andamento
visuals-traffic = Traffico
visuals-earnings = Ricavi
visuals-last-range = ultimi{ " " }
visuals-share-of-total = { $share } del totale
visuals-point = Punto { $number }
visuals-nth = Punto { $number }
visuals-since-previous-period = rispetto al periodo precedente
visuals-item = Elemento
visuals-value = Valore
visuals-previous-value = Precedente
visuals-period = Periodo
visuals-share = Quota
visuals-date = Data
visuals-interval = Intervallo
visuals-stage = Fase
visuals-count = Numero
visuals-of-previous-stage = % sulla precedente
visuals-of-first-stage = % sulla prima
visuals-revenue-source = Fonte
visuals-amount = Importo
visuals-since-previous = Vs. precedente
visuals-open = Apert.
visuals-high = Max
visuals-low = Min
visuals-close = Chius.
visuals-volume = Volume
visuals-conversion = conversione totale
visuals-biggest-drop = Calo maggiore:{ " " }
visuals-to-next-stage = Alla fase successiva

## A chart of the prices of a stock

visuals-candles-no-price = Nessun dato
visuals-candles-as-of = Dati: { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = In attesa dei dati
visuals-candles-no-readout = Nessun dato OHLCV
visuals-candles-loading = Caricamento dei dati…
visuals-candles-error = Impossibile disegnare il grafico
visuals-candles-all = Tutto
visuals-candles-zoom = Rotellina per lo zoom
visuals-candles-pan = Trascina per spostare
visuals-candles-reset = Doppio clic per ripristinare
visuals-candles-reset-zoom = Ripristina zoom

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Totale { $total }
visuals-table-range = La tabella mostra il periodo “{ $range }” (altri: { $others })
visuals-table-latest = Solo gli ultimi { $shown } punti su { $count }
visuals-table-range-latest = La tabella mostra il periodo “{ $range }” (altri: { $others }), solo gli ultimi { $shown } punti su { $count }
visuals-table-days = { $from } – { $to }: totale { $total }, { $count ->
    [one] { $count } giorno di attività
   *[other] { $count } giorni di attività
} (la tabella mostra i primi { $top } giorni per valore)
visuals-table-tab = La tabella mostra “{ $range }”
visuals-table-earnings = { $period }: totale { $total }
visuals-table-earnings-previous = { $period }: totale { $total } (periodo precedente: { $previous })
visuals-table-bars = La tabella mostra le ultime { $shown } candele su { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Cerca righe…
visuals-rows-count = { $count ->
    [one] { $count } riga
   *[other] { $count } righe
}
visuals-rows-selected = { $count ->
    [one] { $count } selezionata
   *[other] { $count } selezionate
}
visuals-rows-clear-selection = Deseleziona
visuals-rows-default-order = Ordina: ordine predefinito
visuals-rows-sort-by = Ordina: { $column }
visuals-rows-no-results = Nessun risultato
visuals-rows-empty = Qui non c’è ancora nulla.
visuals-rows-no-matches = Nessuna riga corrisponde a “{ $query }”.
visuals-rows-clear-search = Cancella ricerca
visuals-rows-showing = Righe mostrate: { $shown } di { $total }
visuals-rows-show-more = { $count ->
    [one] Mostra { $count } altra
   *[other] Mostra altre { $count }
}

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Serve una stringa.
visuals-check-text = Deve essere una stringa non vuota.
visuals-check-number-missing = Serve un numero.
visuals-check-number = Deve essere un numero.
visuals-check-number-quoted = Questo numero è scritto come stringa. Togli le virgolette.
visuals-check-number-from-zero = Deve essere un numero maggiore o uguale a 0.
visuals-check-amount = Deve essere maggiore o uguale a 0.
visuals-check-negative = Non può avere valori negativi.
visuals-check-text-or-number = Deve essere una stringa o un numero.
visuals-check-flag = Deve essere true o false.
visuals-check-list-missing = Serve un array.
visuals-check-list = Deve essere un array.
visuals-check-list-short = { $count ->
    [one] Serve almeno { $count } elemento.
   *[other] Servono almeno { $count } elementi.
}
visuals-check-numbers = Deve essere un array di numeri.
visuals-check-texts = Deve essere un array di stringhe.
visuals-check-object = Deve essere un oggetto.
visuals-check-shape = Deve essere scritto così: { $shape }.
visuals-check-one-of = Deve essere uno di questi valori: { $values }.
visuals-check-unit = Deve essere una stringa di massimo 8 caratteri.
visuals-check-currency = Deve essere un codice ISO 4217 di tre lettere, come JPY o USD.
visuals-check-currency-unused = La valuta non viene usata, perché style non è currency.
visuals-check-digits = Deve essere un numero intero da 0 a 6.
visuals-check-sorted = Ordinato per data.
visuals-check-same-date = { $count ->
    [one] { $count } data era ripetuta, quindi è stata tenuta l’ultima.
   *[other] { $count } date erano ripetute, quindi sono state tenute le ultime.
}
visuals-check-trend-short = La linea piccola non viene disegnata, perché ci sono meno di { $count } numeri.
visuals-check-trend-labels = Deve avere tanti elementi quanti trend.
visuals-check-trend-missing = Serve un array di numeri per l’andamento.
visuals-check-bad-metric = “{ $name }” sembra una metrica che peggiora quando aumenta. Se è così, imposta "goodWhen": "down".
visuals-check-bad-amount = “{ $name }” sembra una quantità che peggiora quando aumenta. Se è così, imposta "goodWhen": "down".
visuals-check-bad-money = “{ $name }” sembra un importo che peggiora quando aumenta. Se è così, imposta "goodWhen": "down".
visuals-check-too-many = Possono essere al massimo 8, per non ripetere i colori. Riunisci i più piccoli in “Altro”.
visuals-check-many-stats = Ce ne sono { $count }. Da 5 in su si leggono meglio in una tabella.
visuals-check-many-series = Più di 5 serie sono difficili da distinguere in base al colore.
visuals-check-many-channels = Più di 5 fonti sono difficili da distinguere in base al colore.
visuals-check-many-bars = Elementi presenti: { $count }. Con più di 24, alcune etichette sotto il grafico vengono omesse.
visuals-check-many-slices = Elementi presenti: { $count }. Da 6 in su gli angoli sono difficili da distinguere, quindi è meglio bar-chart.
visuals-check-many-ranges = I pulsanti di 5 o più periodi non entrano in uno schermo stretto.
visuals-check-many-points = Punti presenti: { $count }. Il massimo è { $most }.
visuals-check-key-twice = La chiave “{ $key }” è usata due volte.
visuals-check-no-value = Disegnato come 0, perché manca il valore.
visuals-check-no-series = Questa chiave non è in series, quindi non viene disegnata.
visuals-check-negative-bars = { $count ->
    [one] C’è { $count } valore negativo.
   *[other] Ci sono { $count } valori negativi.
} Un grafico a barre li disegna come 0, quindi mostra aumenti e cali nel testo o in una tabella.
visuals-check-negative-as-zero = I valori negativi vengono disegnati come 0.
visuals-check-one-slice = C’è solo 1 elemento. Per mostrare una quota, aggiungi anche il resto come elemento.
visuals-check-total-zero = Impossibile disegnarlo, perché il totale è 0.
visuals-check-more-than-before = Supera la fase precedente ({ $stage }), quindi la quota persa è negativa. Se il valore non cala a ogni fase, è meglio bar-chart.
visuals-check-ranges = Deve essere scritto così: { "{" } "<periodo>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” non è in ranges, quindi viene mostrato il primo periodo.
visuals-check-point = Deve essere scritto così: { "{" } "label", "values": { "{" } "<id>": numero { "}" } { "}" }.
visuals-check-heatmap-unit = I tooltip si leggono meglio se unit indica cosa viene contato, ad esempio “commit” o “sessioni”.
visuals-check-heatmap-long = Vengono disegnate solo le ultime 53 settimane.
visuals-check-heatmap-short = Con meno di 2 settimane non si vede alcuna tendenza. È meglio bar-chart.
visuals-check-candle = Il massimo è inferiore all’apertura o alla chiusura, oppure il minimo è superiore a una delle due.
visuals-check-more-candles = { $count ->
    [one] Anche i prezzi di un’altra candela sono incoerenti ({ $count }).
   *[other] Anche i prezzi di altre { $count } candele sono incoerenti.
}
visuals-check-many-columns = Le colonne possono essere al massimo { $count }.
visuals-check-many-rows = Le righe possono essere al massimo { $count }.
visuals-check-many-cells = Celle presenti: { $count }. Il massimo è { $most }.
visuals-check-format-unused = format non viene usato, perché questa non è una colonna number o sparkline.
visuals-check-good-when-unused = goodWhen non viene usato, perché questa non è una colonna delta.
visuals-check-no-column = Questa chiave non è in columns, quindi non viene mostrata.
visuals-check-no-sort-column = “{ $key }” non è in columns, quindi le righe non vengono ordinate.
visuals-check-sort-sparkline = Non si può ordinare in base a una colonna sparkline.
visuals-check-json-too-large = Il JSON supera { $size } KB. Usa meno punti o raggruppali.
visuals-check-json = Impossibile leggerlo come JSON: { $error }
visuals-check-json-trailing-comma = Impossibile leggerlo come JSON. Togli la “,” dopo l’ultimo elemento.
visuals-check-json-comment = Impossibile leggerlo come JSON. Un JSON non può contenere commenti.
visuals-check-json-object = Deve essere un oggetto JSON ({ "{" } … { "}" }).
visuals-check-no-component = Serve il nome di un componente ({ $names }).
visuals-check-unknown-component = Il componente “{ $component }” non esiste ({ $names }).
visuals-check-live-line-chart = { $component }: non si può usare in una risposta, perché richiede una fonte che invii dati di continuo (da progettare a parte, nella fase 3). Per i dati passati usa interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: serve ad aggiornare trascinando verso il basso, non a mostrare dati.
visuals-check-version = La versione del formato è 1.
visuals-check-title = Con un titolo (title) si capisce cosa mostra il grafico senza leggere il testo.
visuals-check-source = Se indichi la fonte (source) dei numeri, chi legge può verificarli.
visuals-check-key-unused = Questo componente non lo usa, quindi viene ignorato.
