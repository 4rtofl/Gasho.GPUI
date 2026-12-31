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

visuals-show-table = Mostrar tabla
visuals-hide-table = Ocultar tabla
visuals-copy-json = Copiar JSON
visuals-json-copied = Copiado
visuals-source = Fuente:{ " " }
visuals-being-made = Preparando un gráfico…
visuals-being-made-named = Preparando un gráfico… ({ $name })
visuals-not-drawn = No se pudo dibujar el gráfico
visuals-not-drawn-named = No se pudo dibujar el gráfico ({ $name })
visuals-more-reasons = { $count } más
visuals-show-block = Mostrar el bloque original

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Sin datos
visuals-too-little-data = No hay suficientes datos
visuals-total = Total
visuals-unit = elementos
visuals-trend = Tendencia
visuals-traffic = Tráfico
visuals-earnings = Ingresos
visuals-last-range = últimos{ " " }
visuals-share-of-total = { $share } del total
visuals-point = Punto { $number }
visuals-nth = Punto { $number }
visuals-since-previous-period = vs. período anterior
visuals-item = Elemento
visuals-value = Valor
visuals-previous-value = Anterior
visuals-period = Período
visuals-share = Proporción
visuals-date = Fecha
visuals-interval = Intervalo
visuals-stage = Etapa
visuals-count = Cantidad
visuals-of-previous-stage = De la anterior
visuals-of-first-stage = De la primera
visuals-revenue-source = Fuente
visuals-amount = Importe
visuals-since-previous = Vs. anterior
visuals-open = Apert.
visuals-high = Máx.
visuals-low = Mín.
visuals-close = Cierre
visuals-volume = Volumen
visuals-conversion = de conversión total
visuals-biggest-drop = Mayor caída:{ " " }
visuals-to-next-stage = A la siguiente etapa

## A chart of the prices of a stock

visuals-candles-no-price = Sin datos
visuals-candles-as-of = Al { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = Esperando datos
visuals-candles-no-readout = Sin datos OHLCV
visuals-candles-loading = Cargando datos…
visuals-candles-error = No se puede dibujar el gráfico
visuals-candles-all = Todo
visuals-candles-zoom = Rueda para ampliar
visuals-candles-pan = Arrastra para mover
visuals-candles-reset = Doble clic para restablecer
visuals-candles-reset-zoom = Restablecer el zoom

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Total { $total }
visuals-table-range = La tabla muestra el período “{ $range }” (otros: { $others })
visuals-table-latest = Solo los últimos { $shown } de { $count } puntos
visuals-table-range-latest = La tabla muestra el período “{ $range }” (otros: { $others }), solo los últimos { $shown } de { $count } puntos
visuals-table-days = { $from } – { $to }: total { $total }, con actividad en { $count ->
    [one] { $count } día
   *[other] { $count } días
} (la tabla muestra los { $top } días con más)
visuals-table-tab = La tabla muestra “{ $range }”
visuals-table-earnings = { $period }: total { $total }
visuals-table-earnings-previous = { $period }: total { $total } (período anterior: { $previous })
visuals-table-bars = La tabla muestra las últimas { $shown } de { $count } velas

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Buscar filas…
visuals-rows-count = { $count ->
    [one] { $count } fila
   *[other] { $count } filas
}
visuals-rows-selected = { $count ->
    [one] { $count } seleccionada
   *[other] { $count } seleccionadas
}
visuals-rows-clear-selection = Deseleccionar
visuals-rows-default-order = Ordenar: por defecto
visuals-rows-sort-by = Ordenar: { $column }
visuals-rows-no-results = Sin resultados
visuals-rows-empty = Aún no hay nada aquí.
visuals-rows-no-matches = Ninguna fila coincide con “{ $query }”.
visuals-rows-clear-search = Borrar búsqueda
visuals-rows-showing = Se muestran { $shown } de { $total }
visuals-rows-show-more = Mostrar { $count } más

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = Se requiere una cadena.
visuals-check-text = Debe ser una cadena no vacía.
visuals-check-number-missing = Se requiere un número.
visuals-check-number = Debe ser un número.
visuals-check-number-quoted = Este número está escrito como cadena. Quita las comillas.
visuals-check-number-from-zero = Debe ser un número mayor o igual que 0.
visuals-check-amount = Debe ser mayor o igual que 0.
visuals-check-negative = No puede tener valores negativos.
visuals-check-text-or-number = Debe ser una cadena o un número.
visuals-check-flag = Debe ser true o false.
visuals-check-list-missing = Se requiere un array.
visuals-check-list = Debe ser un array.
visuals-check-list-short = { $count ->
    [one] Necesita al menos { $count } elemento.
   *[other] Necesita al menos { $count } elementos.
}
visuals-check-numbers = Debe ser un array de números.
visuals-check-texts = Debe ser un array de cadenas.
visuals-check-object = Debe ser un objeto.
visuals-check-shape = Debe escribirse como { $shape }.
visuals-check-one-of = Debe ser uno de estos: { $values }.
visuals-check-unit = Debe ser una cadena de hasta 8 caracteres.
visuals-check-currency = Debe ser un código ISO 4217 de tres letras, como JPY o USD.
visuals-check-currency-unused = La moneda no se usa, porque style no es currency.
visuals-check-digits = Debe ser un número entero entre 0 y 6.
visuals-check-sorted = Se ordenó por fecha.
visuals-check-same-date = { $count ->
    [one] { $count } fecha estaba repetida, así que se conservó la última.
   *[other] { $count } fechas estaban repetidas, así que se conservaron las últimas.
}
visuals-check-trend-short = La línea pequeña no se dibuja, porque hay menos de { $count } números.
visuals-check-trend-labels = Debe tener tantos elementos como trend.
visuals-check-trend-missing = Se requiere un array de números para la tendencia.
visuals-check-bad-metric = “{ $name }” parece una métrica que empeora cuando sube. Si es así, usa "goodWhen": "down".
visuals-check-bad-amount = “{ $name }” parece una cantidad que empeora cuando sube. Si es así, usa "goodWhen": "down".
visuals-check-bad-money = “{ $name }” parece un importe que empeora cuando sube. Si es así, usa "goodWhen": "down".
visuals-check-too-many = Puede haber hasta 8, para no repetir colores. Agrupa los pequeños como “Otros”.
visuals-check-many-stats = Hay { $count }. Si son 5 o más, se leen mejor en una tabla.
visuals-check-many-series = Con más de 5 series, cuesta distinguirlas por color.
visuals-check-many-channels = Con más de 5 fuentes, cuesta distinguirlas por color.
visuals-check-many-bars = Hay { $count } elementos. Con más de 24, se omiten algunas etiquetas debajo del gráfico.
visuals-check-many-slices = Hay { $count } elementos. Con 6 o más cuesta distinguir los ángulos, así que es mejor bar-chart.
visuals-check-many-ranges = Los botones de 5 períodos o más no caben en una pantalla estrecha.
visuals-check-many-points = Hay { $count } puntos. El máximo es { $most }.
visuals-check-key-twice = La clave “{ $key }” se usa dos veces.
visuals-check-no-value = Se dibuja como 0, porque no hay valor.
visuals-check-no-series = Esta clave no está en series, así que no se dibuja.
visuals-check-negative-bars = { $count ->
    [one] Hay { $count } valor negativo.
   *[other] Hay { $count } valores negativos.
} Un gráfico de barras los dibuja como 0, así que muestra las subidas y bajadas en texto o en una tabla.
visuals-check-negative-as-zero = Los valores negativos se dibujan como 0.
visuals-check-one-slice = Solo hay 1 elemento. Para mostrar una proporción, añade el resto como otro elemento.
visuals-check-total-zero = No se puede dibujar, porque el total es 0.
visuals-check-more-than-before = Es mayor que la etapa anterior ({ $stage }), así que la proporción perdida es negativa. Si no baja en cada etapa, es mejor bar-chart.
visuals-check-ranges = Debe escribirse como { "{" } "<período>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” no está en ranges, así que se muestra el primer período.
visuals-check-point = Debe escribirse como { "{" } "label", "values": { "{" } "<id>": número { "}" } { "}" }.
visuals-check-heatmap-unit = Las descripciones emergentes se leen mejor si unit indica qué se cuenta, como “commits” o “sesiones”.
visuals-check-heatmap-long = Solo se dibujan las últimas 53 semanas.
visuals-check-heatmap-short = En menos de 2 semanas no se ve ningún patrón. Es mejor bar-chart.
visuals-check-candle = El máximo está por debajo de la apertura o del cierre, o el mínimo está por encima de uno de ellos.
visuals-check-more-candles = { $count ->
    [one] Los precios de { $count } vela más tampoco concuerdan.
   *[other] Los precios de { $count } velas más tampoco concuerdan.
}
visuals-check-many-columns = Puede haber hasta { $count } columnas.
visuals-check-many-rows = Puede haber hasta { $count } filas.
visuals-check-many-cells = Hay { $count } celdas. El máximo es { $most }.
visuals-check-format-unused = format no se usa, porque esta columna no es number ni sparkline.
visuals-check-good-when-unused = goodWhen no se usa, porque esta columna no es delta.
visuals-check-no-column = Esta clave no está en columns, así que no se muestra.
visuals-check-no-sort-column = “{ $key }” no está en columns, así que las filas no se ordenan.
visuals-check-sort-sparkline = No se puede ordenar por una columna sparkline.
visuals-check-json-too-large = El JSON supera los { $size } KB. Usa menos puntos o agrúpalos.
visuals-check-json = No se puede leer como JSON: { $error }
visuals-check-json-trailing-comma = No se puede leer como JSON. Quita la “,” después del último elemento.
visuals-check-json-comment = No se puede leer como JSON. JSON no admite comentarios.
visuals-check-json-object = Debe ser un objeto JSON ({ "{" } … { "}" }).
visuals-check-no-component = Se requiere el nombre de un componente ({ $names }).
visuals-check-unknown-component = No existe el componente “{ $component }” ({ $names }).
visuals-check-live-line-chart = { $component }: no se puede usar en una respuesta, porque necesita una fuente que envíe datos continuamente (se diseñará aparte, en la fase 3). Para datos pasados, usa interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: sirve para actualizar deslizando hacia abajo, no para mostrar datos.
visuals-check-version = La versión del formato es 1.
visuals-check-title = Con un título, se entiende qué muestra el gráfico sin leer el texto.
visuals-check-source = Si indicas la fuente de los números, quien los lea podrá comprobarlos.
visuals-check-key-unused = Este componente no usa esto, así que se ignora.
