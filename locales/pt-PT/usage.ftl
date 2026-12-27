# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 horas
usage-week = Semana
usage-model-week = Semana { $model }
usage-limit = Limite
usage-span-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
usage-span-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
usage-span-days = { $count ->
    [one] { $count } dia
   *[other] { $count } dias
}

## The limits' names where there is room

usage-five-hour-limit = Limite de 5 horas
usage-week-limit = Limite semanal
usage-week-limit-all = Limite semanal (todos os modelos)
usage-week-limit-of = Limite semanal ({ $name })
usage-five-hour-limit-of = Limite de 5 horas ({ $name })
usage-plan-limit = Limite de utilização
usage-span-limit = Limite de { $span }
usage-span-limit-of = Limite de { $span } ({ $name })

## When a limit starts again

usage-reset-done = Renovado
usage-reset-at = Renova-se às { $time }
usage-reset-on = Renova-se a { $date } ({ $weekday }) às { $time }
usage-reset-in = daqui a { $time }
usage-reset-until = até { $time }
usage-week-day = Agora: dia { $day } de 7

## The footer

usage-reconnecting = A restabelecer a ligação…
usage-connected-tip = Ligado ao servidor Gasho
usage-reconnecting-tip = A restabelecer a ligação ao servidor Gasho
usage-context = Contexto
usage-machine-memory = Memória de { $machine }
usage-memory-unsupported = Não suportado

## The details the footer opens on

usage-memory-of = Memória de { $machine }
usage-context-tokens = { $used } / { $size } tokens
usage-from-reply = Na última resposta ({ $when })
usage-from-claude = Lido do Claude.ai ({ $when })
usage-from-agy = Lido do agy usage ({ $when })
usage-from-codex = Recebido do Codex ({ $when })
usage-from-codex-plan = Recebido do Codex, plano { $plan } ({ $when })
usage-offline = O servidor de trabalho está offline. São mostrados os últimos valores recebidos.
usage-reading = A ler os limites de utilização…
usage-reading-models = A ler o limite semanal de cada modelo…
usage-none-yet = Num plano Claude.ai, os limites de utilização aparecem depois da primeira resposta.
usage-no-plan = O Claude Code deste servidor de trabalho não usa um plano Claude.ai, por isso não há limites de utilização.
usage-models-by-login = Não é possível ler o limite semanal de cada modelo com o login do Claude Code deste servidor de trabalho.
usage-models-outdated = O gasho-daemon deste servidor de trabalho é demasiado antigo para ler o limite semanal de cada modelo.
usage-models-not-shown = { $problem } Não é possível mostrar o limite semanal de cada modelo.
usage-read-again = Repetir

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Não é possível escrever na base de dados (hub.db) há { $since } (última falha: { $last }). Os ecrãs continuam a atualizar-se e pode continuar a trabalhar, mas, entretanto, os eventos, as notificações e as ações não são registados. Verifique o espaço livre no disco da máquina do servidor Gasho e se é possível escrever em hub.db. { $error }
