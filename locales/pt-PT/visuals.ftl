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

visuals-show-table = Mostrar tabela
visuals-hide-table = Ocultar tabela
visuals-copy-json = Copiar JSON
visuals-json-copied = Copiado
visuals-source = Fonte:{ " " }
visuals-being-made = A preparar um gráfico…
visuals-being-made-named = A preparar um gráfico… ({ $name })
visuals-not-drawn = Não foi possível desenhar o gráfico
visuals-not-drawn-named = Não foi possível desenhar o gráfico ({ $name })
visuals-more-reasons = e mais { $count }
visuals-show-block = Mostrar o bloco original

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Sem dados
visuals-too-little-data = Dados insuficientes
visuals-total = Total
visuals-unit = itens
visuals-trend = Tendência
visuals-traffic = Tráfego
visuals-earnings = Receitas
visuals-last-range = últimos{ " " }
visuals-share-of-total = { $share } do total
visuals-point = Ponto { $number }
visuals-nth = Ponto { $number }
visuals-since-previous-period = vs. período anterior
visuals-item = Item
visuals-value = Valor
visuals-previous-value = Anterior
visuals-period = Período
visuals-share = Percentagem
visuals-date = Data
visuals-interval = Intervalo
visuals-stage = Fase
visuals-count = Quantidade
visuals-of-previous-stage = Da fase anterior
visuals-of-first-stage = Da primeira fase
visuals-revenue-source = Origem
visuals-amount = Montante
visuals-since-previous = Vs. anterior
visuals-open = Abert.
visuals-high = Máx.
visuals-low = Mín.
visuals-close = Fecho
visuals-volume = Volume
visuals-conversion = de conversão total
visuals-biggest-drop = Maior quebra:{ " " }
visuals-to-next-stage = Para a fase seguinte

## A chart of the prices of a stock

visuals-candles-no-price = Sem dados
visuals-candles-as-of = Dados de { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = À espera de dados
visuals-candles-no-readout = Sem dados OHLCV
visuals-candles-loading = A carregar os dados…
visuals-candles-error = Não é possível desenhar o gráfico
visuals-candles-all = Tudo
visuals-candles-zoom = Roda do rato para ampliar
visuals-candles-pan = Arrastar para mover
visuals-candles-reset = Duplo clique para repor
visuals-candles-reset-zoom = Repor zoom

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Total { $total }
visuals-table-range = A tabela mostra o período “{ $range }” (outros: { $others })
visuals-table-latest = Só os { $shown } pontos mais recentes de { $count }
visuals-table-range-latest = A tabela mostra o período “{ $range }” (outros: { $others }), só os { $shown } pontos mais recentes de { $count }
visuals-table-days = { $from } – { $to }: total { $total }, com atividade em { $count ->
    [one] { $count } dia
   *[other] { $count } dias
} (a tabela mostra os { $top } dias com valores mais altos)
visuals-table-tab = A tabela mostra “{ $range }”
visuals-table-earnings = { $period }: total { $total }
visuals-table-earnings-previous = { $period }: total { $total } (período anterior: { $previous })
visuals-table-bars = A tabela mostra as { $shown } barras mais recentes de { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Procurar linhas…
visuals-rows-count = { $count ->
    [one] { $count } linha
   *[other] { $count } linhas
}
visuals-rows-selected = { $count ->
    [one] { $count } selecionada
   *[other] { $count } selecionadas
}
visuals-rows-clear-selection = Limpar
visuals-rows-default-order = Ordenar: ordem predefinida
visuals-rows-sort-by = Ordenar: { $column }
visuals-rows-no-results = Sem resultados
visuals-rows-empty = Ainda não há nada aqui.
visuals-rows-no-matches = Nenhuma linha corresponde a “{ $query }”.
visuals-rows-clear-search = Limpar pesquisa
visuals-rows-showing = A mostrar { $shown } de { $total }
visuals-rows-show-more = Mostrar mais { $count }

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = É necessária uma cadeia de texto.
visuals-check-text = Tem de ser uma cadeia de texto não vazia.
visuals-check-number-missing = É necessário um número.
visuals-check-number = Tem de ser um número.
visuals-check-number-quoted = Este número está escrito como cadeia de texto. Remova as aspas.
visuals-check-number-from-zero = Tem de ser um número igual ou superior a 0.
visuals-check-amount = Tem de ser igual ou superior a 0.
visuals-check-negative = Não pode ter valores negativos.
visuals-check-text-or-number = Tem de ser uma cadeia de texto ou um número.
visuals-check-flag = Tem de ser true ou false.
visuals-check-list-missing = É necessária uma matriz (array).
visuals-check-list = Tem de ser uma matriz (array).
visuals-check-list-short = { $count ->
    [one] Precisa de, pelo menos, { $count } item.
   *[other] Precisa de, pelo menos, { $count } itens.
}
visuals-check-numbers = Tem de ser uma matriz (array) de números.
visuals-check-texts = Tem de ser uma matriz (array) de cadeias de texto.
visuals-check-object = Tem de ser um objeto.
visuals-check-shape = Tem de ser escrito como { $shape }.
visuals-check-one-of = Tem de ser um destes: { $values }.
visuals-check-unit = Tem de ser uma cadeia de texto com um máximo de 8 caracteres.
visuals-check-currency = Tem de ser um código ISO 4217 de três letras, como JPY ou USD.
visuals-check-currency-unused = A moeda não é usada porque o style não é currency.
visuals-check-digits = Tem de ser um número inteiro de 0 a 6.
visuals-check-sorted = Ordenado por data.
visuals-check-same-date = { $count ->
    [one] { $count } data estava repetida, por isso ficou a última ocorrência.
   *[other] { $count } datas estavam repetidas, por isso ficaram as últimas ocorrências.
}
visuals-check-trend-short = A linha pequena não é desenhada porque há menos de { $count } números.
visuals-check-trend-labels = Tem de ter tantos itens como trend.
visuals-check-trend-missing = É necessária uma matriz (array) de números para a tendência.
visuals-check-bad-metric = “{ $name }” parece ser uma métrica que piora quando sobe. Se for o caso, defina "goodWhen": "down".
visuals-check-bad-amount = “{ $name }” parece ser uma quantidade que é pior quando sobe. Se for o caso, defina "goodWhen": "down".
visuals-check-bad-money = “{ $name }” parece ser um montante que é pior quando sobe. Se for o caso, defina "goodWhen": "down".
visuals-check-too-many = Pode haver até 8, para não repetir cores. Junte os mais pequenos em “Outros”.
visuals-check-many-stats = Há { $count }. A partir de 5, uma tabela é mais fácil de ler.
visuals-check-many-series = Mais de 5 séries são difíceis de distinguir pela cor.
visuals-check-many-channels = Mais de 5 origens são difíceis de distinguir pela cor.
visuals-check-many-bars = Há { $count } itens. Com mais de 24, algumas etiquetas por baixo do gráfico são omitidas.
visuals-check-many-slices = Há { $count } itens. A partir de 6, os ângulos são difíceis de distinguir, por isso bar-chart é uma escolha melhor.
visuals-check-many-ranges = Os botões de 5 ou mais períodos não cabem num ecrã estreito.
visuals-check-many-points = Há { $count } pontos. O máximo é { $most }.
visuals-check-key-twice = A chave “{ $key }” está repetida.
visuals-check-no-value = Desenhado como 0 porque não há valor.
visuals-check-no-series = Esta chave não está em series, por isso não é desenhada.
visuals-check-negative-bars = { $count ->
    [one] Há { $count } valor negativo.
   *[other] Há { $count } valores negativos.
} Um gráfico de barras desenha os valores negativos como 0, por isso mostre os aumentos e as diminuições em texto ou numa tabela.
visuals-check-negative-as-zero = Os valores negativos são desenhados como 0.
visuals-check-one-slice = Só há 1 item. Para mostrar uma percentagem, faça do resto também um item.
visuals-check-total-zero = Não é possível desenhar porque o total é 0.
visuals-check-more-than-before = É mais do que a fase anterior ({ $stage }), por isso a percentagem perdida é negativa. Se não diminuir em todas as fases, bar-chart é uma escolha melhor.
visuals-check-ranges = Tem de ser escrito como { "{" } "<período>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” não está em ranges, por isso é mostrado o primeiro período.
visuals-check-point = Tem de ser escrito como { "{" } "label", "values": { "{" } "<id>": número { "}" } { "}" }.
visuals-check-heatmap-unit = As descrições ao passar o rato são mais fáceis de ler quando unit indica o que é contado, como “commits” ou “sessões”.
visuals-check-heatmap-long = Só são desenhadas as 53 semanas mais recentes.
visuals-check-heatmap-short = Em menos de 2 semanas, não se nota nenhum padrão. bar-chart é uma escolha melhor.
visuals-check-candle = O máximo é inferior à abertura ou ao fecho, ou o mínimo é superior a um deles.
visuals-check-more-candles = { $count ->
    [one] Os preços de mais { $count } barra também não são coerentes.
   *[other] Os preços de mais { $count } barras também não são coerentes.
}
visuals-check-many-columns = Pode haver até { $count } colunas.
visuals-check-many-rows = Pode haver até { $count } linhas.
visuals-check-many-cells = Há { $count } células. O máximo é { $most }.
visuals-check-format-unused = O format não é usado porque esta coluna não é number nem sparkline.
visuals-check-good-when-unused = goodWhen não é usado porque esta coluna não é delta.
visuals-check-no-column = Esta chave não está em columns, por isso não é mostrada.
visuals-check-no-sort-column = “{ $key }” não está em columns, por isso as linhas não são ordenadas.
visuals-check-sort-sparkline = Não é possível ordenar por uma coluna sparkline.
visuals-check-json-too-large = O JSON tem mais de { $size } KB. Use menos pontos ou agrupe-os.
visuals-check-json = Não é possível ler como JSON: { $error }
visuals-check-json-trailing-comma = Não é possível ler como JSON. Remova a “,” depois do último item.
visuals-check-json-comment = Não é possível ler como JSON. O JSON não pode ter comentários.
visuals-check-json-object = Tem de ser um objeto JSON ({ "{" } … { "}" }).
visuals-check-no-component = É necessário o nome de um componente ({ $names }).
visuals-check-unknown-component = Não existe nenhum componente “{ $component }” ({ $names }).
visuals-check-live-line-chart = { $component }: não pode ser usado numa resposta porque precisa de uma fonte que envie dados continuamente (a conceber em separado, na fase 3). Para dados passados, use interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: serve para puxar para atualizar, não para mostrar dados.
visuals-check-version = A versão do formato é 1.
visuals-check-title = Com um título, percebe-se o que o gráfico mostra sem ler o texto.
visuals-check-source = Com a fonte dos números, os leitores podem verificá-los.
visuals-check-key-unused = Este componente não usa isto, por isso é ignorado.
