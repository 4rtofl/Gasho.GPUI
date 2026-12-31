# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 horas
usage-week = Semana
usage-model-week = Semana: { $model }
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
usage-plan-limit = Limite de uso
usage-span-limit = Limite: { $span }
usage-span-limit-of = Limite: { $span } ({ $name })

## When a limit starts again

usage-reset-done = Reiniciado
usage-reset-at = Reinicia às { $time }
usage-reset-on = Reinicia { $weekday }, { $date } às { $time }
usage-reset-in = em { $time }
usage-reset-until = até { $time }
usage-week-day = Agora: dia { $day } de 7

## The footer

usage-reconnecting = Reconectando…
usage-connected-tip = Conectado ao servidor Gasho
usage-reconnecting-tip = Reconectando ao servidor Gasho
usage-context = Contexto
usage-machine-memory = Memória: { $machine }
usage-memory-unsupported = Sem suporte

## The details the footer opens on

usage-memory-of = Memória de { $machine }
usage-context-tokens = { $used } / { $size } tokens
usage-from-reply = Na última resposta ({ $when })
usage-from-claude = Lido do Claude.ai ({ $when })
usage-from-agy = Lido do agy usage ({ $when })
usage-from-codex = Recebido do Codex ({ $when })
usage-from-codex-plan = Recebido do Codex, plano { $plan } ({ $when })
usage-offline = O servidor de trabalho está offline. Mostrando os últimos valores recebidos.
usage-reading = Lendo os limites de uso…
usage-reading-models = Lendo o limite semanal de cada modelo…
usage-none-yet = Em um plano do Claude.ai, os limites de uso aparecem depois da primeira resposta.
usage-no-plan = O Claude Code deste servidor de trabalho não usa um plano do Claude.ai, então não há limites de uso.
usage-models-by-login = Não é possível ler o limite semanal de cada modelo com o login do Claude Code deste servidor de trabalho.
usage-models-outdated = O gasho-daemon deste servidor de trabalho é antigo demais para ler o limite semanal de cada modelo.
usage-models-not-shown = { $problem } Não é possível mostrar o limite semanal de cada modelo.
usage-read-again = Ler de novo

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Não é possível gravar no banco de dados (hub.db) há { $since } (última falha: { $last }). As telas continuam sendo atualizadas e você pode continuar trabalhando, mas, durante esse tempo, eventos, notificações e ações não são registrados. Confira o espaço livre em disco na máquina do servidor Gasho e se é possível gravar no hub.db. { $error }
