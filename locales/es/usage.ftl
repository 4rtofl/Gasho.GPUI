# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 h
usage-week = Semana
usage-model-week = { $model } semanal
usage-limit = Límite
usage-span-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
usage-span-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
usage-span-days = { $count ->
    [one] { $count } día
   *[other] { $count } días
}

## The limits' names where there is room

usage-five-hour-limit = Límite de 5 horas
usage-week-limit = Límite semanal
usage-week-limit-all = Límite semanal (todos los modelos)
usage-week-limit-of = Límite semanal ({ $name })
usage-five-hour-limit-of = Límite de 5 horas ({ $name })
usage-plan-limit = Límite de uso
usage-span-limit = Límite de { $span }
usage-span-limit-of = Límite de { $span } ({ $name })

## When a limit starts again

usage-reset-done = Restablecido
usage-reset-at = Se restablece: { $time }
usage-reset-on = Se restablece: { $weekday } { $date }, { $time }
usage-reset-in = en { $time } h
usage-reset-until = hasta { $time }
usage-week-day = Ahora: día { $day } de 7

## The footer

usage-reconnecting = Reconectando…
usage-connected-tip = Conectado al servidor de Gasho
usage-reconnecting-tip = Reconectando con el servidor de Gasho
usage-context = Contexto
usage-machine-memory = Memoria de { $machine }
usage-memory-unsupported = No compatible

## The details the footer opens on

usage-memory-of = Memoria de { $machine }
usage-context-tokens = { $used } / { $size } tokens
usage-from-reply = En la última respuesta ({ $when })
usage-from-claude = Leído de Claude.ai ({ $when })
usage-from-agy = Leído de agy usage ({ $when })
usage-from-codex = Recibido de Codex ({ $when })
usage-from-codex-plan = Recibido de Codex, plan { $plan } ({ $when })
usage-offline = El servidor de trabajo está sin conexión. Se muestran los últimos valores recibidos.
usage-reading = Leyendo los límites de uso…
usage-reading-models = Leyendo el límite semanal de cada modelo…
usage-none-yet = Con un plan de Claude.ai, los límites de uso aparecen después de la primera respuesta.
usage-no-plan = Claude Code no usa un plan de Claude.ai en este servidor de trabajo, así que no hay límites de uso.
usage-models-by-login = El límite semanal de cada modelo no se puede leer con el inicio de sesión de Claude Code de este servidor de trabajo.
usage-models-outdated = Este gasho-daemon es demasiado antiguo para leer el límite semanal de cada modelo.
usage-models-not-shown = { $problem } No se puede mostrar el límite semanal de cada modelo.
usage-read-again = Reintentar

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = No se puede escribir en la base de datos (hub.db) desde hace { $since } (último fallo: { $last }). Las pantallas se siguen actualizando y puedes seguir trabajando, pero mientras tanto no se registran eventos, notificaciones ni acciones. Comprueba el espacio libre en disco del equipo del servidor de Gasho y si se puede escribir en hub.db. { $error }
