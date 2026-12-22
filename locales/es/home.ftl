# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Inicio
home-server-count = { $count ->
    [one] { $count } servidor de trabajo
   *[other] { $count } servidores de trabajo
}
home-session-count = { $count ->
    [one] { $count } sesión
   *[other] { $count } sesiones
}
home-new-session = Nueva sesión
home-reset-order = Restablecer orden
home-reset-order-tip = Devuelve los paneles a su orden original
home-order-not-saved = No se pudo guardar el orden de los paneles. { $error }
home-tile-move = Arrastra para mover (también con las teclas de flecha)

## The numbers at the top

home-busy = Trabajando
home-waiting = Te esperan
home-idle = Inactivas
home-sent = Prompts enviados
home-tokens = Tokens
home-names-more = { $names } y { $count } más
home-names-none = Ninguna
home-last-day = Últimas 24 horas
home-last-day-both = Últimas 24 h (Claude Code y Codex)
home-last-day-subagents = Últimas 24 h (con subagentes)
home-day-before = En comparación con las 24 horas anteriores
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sesiones
home-sessions-none = Aún no hay sesiones creadas desde Gasho.
home-sessions-loading = Esperando la lista…
home-start-session = Crear una sesión
home-show-less = Mostrar menos
home-show-all = Mostrar todo ({ $count })
home-queued = { $count } en cola
home-session-tokens = { $total } tokens
home-session-tokens-with = Tokens que ha usado esta sesión hasta ahora (incluidos los subagentes)
home-session-tokens-without = Tokens que ha usado esta sesión hasta ahora (sin los subagentes)
home-cost = ${ $cost }
home-needs-permission = Solicitud de permiso
home-needs-answer = Espera una respuesta
home-waits-for-answer = Espera a que respondas a una pregunta
home-waits-for-plan = Espera a que apruebes el plan
home-waits = Espera tu respuesta

## The notifications

home-notifications = Notificaciones
home-notifications-count = { " " }({ $count })
home-notifications-spread = Ver todas
home-notifications-stack = Apilar
home-notifications-read = Marcar leídas
home-notifications-none = No hay notificaciones nuevas

## The tokens

home-breakdown = Desglose de tokens (últimas 24 horas)
home-breakdown-none = No se han usado tokens en las últimas 24 horas.
home-tokens-input = Entrada
home-tokens-output = Salida
home-tokens-cache-write = Escrituras en caché
home-tokens-cache-read = Lecturas de caché
home-tokens-cache-read-note = Las lecturas de caché son la conversación hasta ese momento, que se vuelve a leer cada vez.
home-heatmap = Mapa de calor de tokens
home-heatmap-loading = Cargando…
home-heatmap-none = Aún no se han usado tokens. Cuando los use una sesión creada desde Gasho, aquí aparecerá la cantidad de cada día.
home-heatmap-outdated = Ningún gasho-daemon envía los tokens por día. Actualiza gasho-daemon para verlos aquí.
home-heatmap-note = Los días siguen la hora de Japón. Se incluyen los subagentes.
home-heatmap-note-both = Los días siguen la hora de Japón. Se incluyen los subagentes de Claude Code, pero no los de Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokens
home-heatmap-less = Menos
home-heatmap-more = Más
home-heatmap-best = Máximo: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } en el último año
home-heatmap-months = { $count ->
    [one] { $total } { $unit } en { $count } mes
   *[other] { $total } { $unit } en los últimos { $count } meses
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } en { $count } semana
   *[other] { $total } { $unit } en las últimas { $count } semanas
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] { $count } archivo enviado
   *[other] { $count } archivos enviados
}
home-did-send-prompt = Prompt enviado
home-did-what = { $did }: { $what }
home-did-allow = Permitido
home-did-allow-always = Permitido siempre
home-did-deny = Denegado
home-did-answer = Pregunta respondida
home-did-approve = Plan aprobado
home-did-revise = Cambios pedidos en el plan
home-did-answer-permission = Solicitud de permiso respondida
home-did-stop-at-question = Detenido sin responder a la pregunta
home-did-stop-at-plan = Detenido sin aprobar el plan
home-did-screen = Acción en pantalla
home-did-screen-times = { $count ->
    [one] { $count } acción en pantalla
   *[other] { $count } acciones en pantalla
}
home-did-screen-times-on = { $count ->
    [one] { $count } acción en pantalla · { $device }
   *[other] { $count } acciones en pantalla · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } acción en pantalla · { $device } y otros
   *[other] { $count } acciones en pantalla · { $device } y otros
}
home-did-enable-plugin = Plugin activado
home-did-disable-plugin = Plugin desactivado
home-did-move-plugin = Servidores de trabajo de un plugin cambiados
home-did-set-plugin = Ajuste de un plugin cambiado
home-did-add-plugin = Plugin añadido
home-did-update-plugin = Plugin actualizado
home-did-remove-plugin = Plugin quitado
home-did-update-daemon = gasho-daemon actualizado
home-did-open-terminal = Terminal abierta
home-did-close-terminal = Terminal cerrada
home-did-end-terminal = Terminal finalizada
home-did-create-folder = Carpeta creada
home-did-start = Sesión creada
home-did-trust-and-start = Sesión creada confiando en la carpeta
home-did-clone = Repositorio clonado
home-did-add-repo = Repositorio añadido
home-did-remove-repo = Repositorio quitado
home-did-create-file = Archivo creado
home-did-save-file = Archivo guardado
home-did-interrupt = Trabajo detenido
home-did-stop-task = Tarea en segundo plano detenida
home-did-stop-tasks = Tareas en segundo plano detenidas (todas)
home-did-rename = Nombre cambiado
home-did-rename-unnamed = Nombre de una sesión cambiado
home-did-fork = Sesión bifurcada
home-did-fork-unnamed = Sesión bifurcada
home-did-delete = Sesión eliminada
home-did-delete-unnamed = Sesión eliminada
home-did-pin = Pestaña anclada
home-did-unpin = Pestaña desanclada
home-did-end-outside = Conversación fuera de Gasho finalizada
home-did-delete-worktree = Worktree eliminado
home-did-delete-worktree-force = Worktree eliminado (y cambios descartados)
home-operations = Acciones recientes
home-operations-none = Aún no hay acciones.
home-operation-of-plugin = Plugin
home-operation-of-ended = Sesión finalizada

## The working servers

home-machines = Servidores de trabajo
home-machines-none = No hay servidores de trabajo registrados.
home-machine-sessions = { $count ->
    [one] { $count } sesión
   *[other] { $count } sesiones
}
home-machine-can-update = { $facts } (actualización disponible)
home-machine-offline = Sin conexión · Última conexión: { $when }

## The memory

home-memory = Memoria
home-memory-caution = Precaución
home-memory-warning = Alerta
home-memory-unsupported = No compatible
