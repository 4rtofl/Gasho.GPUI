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
visuals-being-made = Preparando um gráfico…
visuals-being-made-named = Preparando um gráfico… ({ $name })
visuals-not-drawn = Não foi possível desenhar o gráfico
visuals-not-drawn-named = Não foi possível desenhar o gráfico ({ $name })
visuals-more-reasons = Mais { $count }
visuals-show-block = Mostrar o bloco original

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = Sem dados
visuals-too-little-data = Dados insuficientes
visuals-total = Total
visuals-unit = itens
visuals-trend = Tendência
visuals-traffic = Tráfego
visuals-earnings = Receita
visuals-last-range = últimos{ " " }
visuals-share-of-total = { $share } do total
visuals-point = Ponto { $number }
visuals-nth = Ponto { $number }
visuals-since-previous-period = vs. período anterior
visuals-item = Item
visuals-value = Valor
visuals-previous-value = Anterior
visuals-period = Período
visuals-share = Proporção
visuals-date = Data
visuals-interval = Intervalo
visuals-stage = Etapa
visuals-count = Quantidade
visuals-of-previous-stage = Da etapa anterior
visuals-of-first-stage = Da primeira etapa
visuals-revenue-source = Fonte
visuals-amount = Valor
visuals-since-previous = Vs. anterior
visuals-open = Abert.
visuals-high = Máx.
visuals-low = Mín.
visuals-close = Fech.
visuals-volume = Volume
visuals-conversion = de conversão total
visuals-biggest-drop = Maior queda:{ " " }
visuals-to-next-stage = Até a próxima etapa

## A chart of the prices of a stock

visuals-candles-no-price = Sem dados
visuals-candles-as-of = Em { $date }
visuals-candles-volume = { " " }· Vol. { $volume }
visuals-candles-waiting = Aguardando dados
visuals-candles-no-readout = Sem dados OHLCV
visuals-candles-loading = Carregando dados…
visuals-candles-error = Não é possível desenhar o gráfico
visuals-candles-all = Tudo
visuals-candles-zoom = Role para ampliar
visuals-candles-pan = Arraste para mover
visuals-candles-reset = Clique duas vezes para restaurar
visuals-candles-reset-zoom = Restaurar zoom

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = Total { $total }
visuals-table-range = A tabela mostra o período “{ $range }” (outros: { $others })
visuals-table-latest = Só os { $shown } pontos mais recentes de { $count }
visuals-table-range-latest = A tabela mostra o período “{ $range }” (outros: { $others }), só os { $shown } pontos mais recentes de { $count }
visuals-table-days = { $from } – { $to }: total { $total }, com atividade em { $count ->
    [one] { $count } dia
   *[other] { $count } dias
} (a tabela mostra os { $top } dias com mais atividade)
visuals-table-tab = A tabela mostra “{ $range }”
visuals-table-earnings = { $period }: total { $total }
visuals-table-earnings-previous = { $period }: total { $total } (período anterior: { $previous })
visuals-table-bars = A tabela mostra as { $shown } barras mais recentes de { $count }

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = Buscar linhas…
visuals-rows-count = { $count ->
    [one] { $count } linha
   *[other] { $count } linhas
}
visuals-rows-selected = { $count ->
    [one] { $count } selecionada
   *[other] { $count } selecionadas
}
visuals-rows-clear-selection = Limpar
visuals-rows-default-order = Ordenar: ordem padrão
visuals-rows-sort-by = Ordenar: { $column }
visuals-rows-no-results = Nenhum resultado
visuals-rows-empty = Ainda não há nada aqui.
visuals-rows-no-matches = Nenhuma linha corresponde a “{ $query }”.
visuals-rows-clear-search = Limpar busca
visuals-rows-showing = Mostrando { $shown } de { $total }
visuals-rows-show-more = Mostrar mais { $count }

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = É necessária uma string.
visuals-check-text = Precisa ser uma string não vazia.
visuals-check-number-missing = É necessário um número.
visuals-check-number = Precisa ser um número.
visuals-check-number-quoted = Este número está escrito como string. Remova as aspas.
visuals-check-number-from-zero = Precisa ser um número maior ou igual a 0.
visuals-check-amount = Precisa ser maior ou igual a 0.
visuals-check-negative = Não pode ter valores negativos.
visuals-check-text-or-number = Precisa ser uma string ou um número.
visuals-check-flag = Precisa ser true ou false.
visuals-check-list-missing = É necessário um array.
visuals-check-list = Precisa ser um array.
visuals-check-list-short = { $count ->
    [one] Precisa de pelo menos { $count } item.
   *[other] Precisa de pelo menos { $count } itens.
}
visuals-check-numbers = Precisa ser um array de números.
visuals-check-texts = Precisa ser um array de strings.
visuals-check-object = Precisa ser um objeto.
visuals-check-shape = Precisa ser escrito como { $shape }.
visuals-check-one-of = Precisa ser um destes: { $values }.
visuals-check-unit = Precisa ser uma string de até 8 caracteres.
visuals-check-currency = Precisa ser um código ISO 4217 de três letras, como JPY ou USD.
visuals-check-currency-unused = A moeda não é usada, porque style não é currency.
visuals-check-digits = Precisa ser um número inteiro de 0 a 6.
visuals-check-sorted = Ordenado por data.
visuals-check-same-date = { $count ->
    [one] { $count } data estava repetida, então foi mantida a última ocorrência.
   *[other] { $count } datas estavam repetidas, então foram mantidas as últimas ocorrências.
}
visuals-check-trend-short = A linha pequena não é desenhada, porque há menos de { $count } números.
visuals-check-trend-labels = Precisa ter a mesma quantidade de itens que trend.
visuals-check-trend-missing = É necessário um array de números para a tendência.
visuals-check-bad-metric = “{ $name }” parece ser uma métrica que piora quando aumenta. Se for, defina "goodWhen": "down".
visuals-check-bad-amount = “{ $name }” parece ser uma quantidade que piora quando aumenta. Se for, defina "goodWhen": "down".
visuals-check-bad-money = “{ $name }” parece ser um valor em dinheiro que piora quando aumenta. Se for, defina "goodWhen": "down".
visuals-check-too-many = O máximo é 8, para que nenhuma cor se repita. Agrupe os menores em “Outros”.
visuals-check-many-stats = Há { $count }. A partir de 5, uma tabela é mais fácil de ler.
visuals-check-many-series = Com mais de 5 séries, fica difícil distingui-las pela cor.
visuals-check-many-channels = Com mais de 5 fontes, fica difícil distingui-las pela cor.
visuals-check-many-bars = Há { $count } itens. Com mais de 24, alguns rótulos abaixo do gráfico são omitidos.
visuals-check-many-slices = Há { $count } itens. A partir de 6, fica difícil distinguir os ângulos, então bar-chart é uma opção melhor.
visuals-check-many-ranges = Com 5 ou mais períodos, os botões não cabem em uma tela estreita.
visuals-check-many-points = Há { $count } pontos. O máximo é { $most }.
visuals-check-key-twice = A key “{ $key }” está repetida.
visuals-check-no-value = Desenhado como 0, porque não há valor.
visuals-check-no-series = Esta key não está em series, então não é desenhada.
visuals-check-negative-bars = { $count ->
    [one] Há { $count } valor negativo.
   *[other] Há { $count } valores negativos.
} Um gráfico de barras os desenha como 0, então mostre aumentos e quedas em texto ou em uma tabela.
visuals-check-negative-as-zero = Os valores negativos são desenhados como 0.
visuals-check-one-slice = Há só 1 item. Para mostrar uma proporção, inclua o restante como outro item.
visuals-check-total-zero = Não é possível desenhar, porque o total é 0.
visuals-check-more-than-before = É mais do que na etapa anterior ({ $stage }), então a proporção perdida fica negativa. Se o valor não diminui a cada etapa, bar-chart é uma opção melhor.
visuals-check-ranges = Precisa ser escrito como { "{" } "<período>": [{ "{" } "date", "value" { "}" }] { "}" }.
visuals-check-no-range = “{ $range }” não está em ranges, então é mostrado o primeiro período.
visuals-check-point = Precisa ser escrito como { "{" } "label", "values": { "{" } "<id>": número { "}" } { "}" }.
visuals-check-heatmap-unit = As dicas ficam mais fáceis de ler quando unit diz o que é contado, como “commits” ou “sessões”.
visuals-check-heatmap-long = Só as 53 semanas mais recentes são desenhadas.
visuals-check-heatmap-short = Em menos de 2 semanas, não aparece nenhum padrão. bar-chart é uma opção melhor.
visuals-check-candle = A máxima está abaixo da abertura ou do fechamento, ou a mínima está acima de um deles.
visuals-check-more-candles = { $count ->
    [one] Os preços de mais { $count } barra também não são coerentes.
   *[other] Os preços de mais { $count } barras também não são coerentes.
}
visuals-check-many-columns = O máximo é de { $count } colunas.
visuals-check-many-rows = O máximo é de { $count } linhas.
visuals-check-many-cells = Há { $count } células. O máximo é { $most }.
visuals-check-format-unused = O format não é usado, porque esta não é uma coluna number nem sparkline.
visuals-check-good-when-unused = goodWhen não é usado, porque esta não é uma coluna delta.
visuals-check-no-column = Esta key não está em columns, então não é mostrada.
visuals-check-no-sort-column = “{ $key }” não está em columns, então as linhas não são ordenadas.
visuals-check-sort-sparkline = Não é possível ordenar por uma coluna sparkline.
visuals-check-json-too-large = O JSON tem mais de { $size } KB. Use menos pontos ou agrupe-os.
visuals-check-json = Não é possível ler como JSON: { $error }
visuals-check-json-trailing-comma = Não é possível ler como JSON. Remova a “,” depois do último item.
visuals-check-json-comment = Não é possível ler como JSON. JSON não aceita comentários.
visuals-check-json-object = Precisa ser um objeto JSON ({ "{" } … { "}" }).
visuals-check-no-component = É necessário o nome de um componente ({ $names }).
visuals-check-unknown-component = Não existe o componente “{ $component }” ({ $names }).
visuals-check-live-line-chart = { $component }: não pode ser usado em uma resposta, porque precisa de uma fonte que envie dados continuamente (será projetado à parte, na etapa 3). Para dados do passado, use interactive-area-chart.
visuals-check-pull-to-refresh = { $component }: serve para puxar e atualizar, não para mostrar dados.
visuals-check-version = A versão do formato é 1.
visuals-check-title = Com um título (title), dá para entender o que o gráfico mostra sem ler o texto.
visuals-check-source = Com a fonte dos números (source), quem lê pode conferi-los.
visuals-check-key-unused = Este componente não usa este campo, então ele é ignorado.
