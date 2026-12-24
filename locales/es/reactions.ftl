# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatizaciones
reactions-automations-list = Todas las automatizaciones
reactions-automations-none = No hay automatizaciones. Para crear una, pídela en una sesión; por ejemplo: “Cuando se revise un PR, ejecuta /auto-review-triage”.
reactions-with-chrome = Con Chrome
reactions-with-chrome-tip = Las sesiones que crea incluyen Claude in Chrome
reactions-draft = Borrador (aún no se ha decidido qué hace ni cuándo)
reactions-conditions = Condiciones: { $conditions }
reactions-folder-undecided = Aún sin decidir
reactions-prompt = Prompt
reactions-working-server = Se ejecuta en
reactions-last-run = Última vez
reactions-never-ran = Nunca

## The list of the Reactions

reactions-new = Nueva Reaction
reactions-group-draft = Borradores
reactions-group-enabled = En activo
reactions-group-paused = En pausa
reactions-enabled = En activo
reactions-paused = En pausa
reactions-none-yet = Aún no hay Reactions
reactions-none-yet-how = Elige un emoji y un nombre para crear una y luego decide en su conversación qué hace y cuándo.
reactions-older-daemon = gasho-daemon está desactualizado en { $names }, así que sus automatizaciones no se muestran aquí. Actualízalo para verlas como Reactions.

## A Reaction and its conversation

reactions-not-found = No se encuentra esta Reaction. Se eliminó o su servidor de trabajo está sin conexión.
reactions-chat-preparing = Preparando la conversación…
reactions-chat-failed = No se pudo preparar la conversación.
reactions-offline = { $server } está sin conexión. Cuando vuelva, podrás continuar la conversación.
reactions-intro-draft = Decide en esta conversación qué hace y cuándo. Por ejemplo, escribe: “Cuando una revisión pida cambios en un PR de 4rtofl/Gasho.Epic, ejecuta /auto-review-triage en su worktree”.
reactions-intro = En esta conversación puedes cambiar su evento, sus condiciones y su prompt, o pausarla. Cada vez que se ejecuta, aquí se publica lo que hizo.
reactions-pause = Pausar
reactions-resume = Reanudar
reactions-resume-undecided = Podrás activarla cuando se haya decidido qué hace y cuándo
reactions-run-now = Ejecutar ahora
reactions-run-undecided = Podrás ejecutarla cuando se haya decidido qué hace y cuándo
reactions-run-needs-pr = Esta Reaction se ejecuta en el worktree de la rama de un PR, así que no se puede ejecutar ahora sin un PR
reactions-run-needs-session = Esta Reaction se ejecuta en la carpeta de una sesión que se detuvo, así que no se puede ejecutar ahora sin una sesión detenida
reactions-edit = Cambiar nombre y emoji
reactions-delete-note = También elimina su conversación.

## Its dialog

reactions-new-note = Elige el emoji y el nombre que se muestran en la barra lateral y en la lista. Cuando la crees, decidirás en su conversación qué hace y cuándo.
reactions-edit-note = Cambia el emoji y el nombre que se muestran en la barra lateral y en la lista.
reactions-emoji = Emoji del icono
reactions-no-emoji = Sin emoji (las iniciales del nombre)
reactions-create = Crear
reactions-creating = Creando…
reactions-name-empty = Escribe un nombre.
reactions-name-long = Los nombres pueden tener hasta { $max } caracteres.
reactions-name-taken = Este servidor de trabajo ya tiene una Reaction con ese nombre.
reactions-not-created = No se pudo crear.
reactions-not-run = No se pudo ejecutar.

## What starts it (src/automation.rs)

reactions-when-review = Cuando se revisa un PR de { $repo }
reactions-when-checks = Cuando termina la CI de un PR de { $repo }
reactions-when-comment-issue = Cuando un issue de { $repo } recibe un comentario
reactions-when-comment-pr = Cuando un PR de { $repo } recibe un comentario
reactions-when-comment = Cuando un issue o un PR de { $repo } recibe un comentario
reactions-when-review-request = Cuando se pide una revisión en un PR de { $repo }
reactions-when-days = Cada { $days } a las { $time }
reactions-when-every-day = Todos los días a las { $time }
reactions-when-stopped-question = Cuando una sesión se detiene para hacer una pregunta
reactions-when-stopped-ended = Cuando una sesión termina su turno
reactions-when-stopped-either = Cuando una sesión se detiene para hacer una pregunta o termina su turno
reactions-when-stopped = Cuando una sesión se detiene
reactions-when-unknown = Un activador que esta versión de Gasho no puede leer
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = El worktree de la rama del PR
reactions-folder-of-stopped = La carpeta de la sesión que se detuvo

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = revisado por { $author }
reactions-if-approved = aprobado
reactions-if-changes-requested = cambios solicitados
reactions-if-commented = comentado
reactions-if-verdict = el veredicto es { $state }
reactions-if-body = el texto contiene “{ $body }”
reactions-if-success = comprobaciones correctas
reactions-if-failure = comprobaciones fallidas
reactions-if-result = el resultado es { $state }
reactions-if-comment-by = comentario de { $author }
reactions-requested-of = solicitada a { $reviewer }
reactions-requested-of-me = solicitada a ti
reactions-pr-of = PR de { $author }
reactions-if-session-in = sesión en { $folder }
reactions-if-question = la pregunta contiene “{ $body }”
reactions-if-last-reply = la última respuesta contiene “{ $body }”
reactions-if-question-or-reply = la pregunta o la última respuesta contiene “{ $body }”

## The event that ran it

reactions-event-review = Revisión
reactions-event-checks = CI terminada
reactions-event-comment = Comentario
reactions-event-review-request = Solicitud de revisión
reactions-event-question = Pregunta de una sesión
reactions-event-turn-ended = Turno terminado
reactions-event-stopped = Sesión detenida
reactions-event-schedule = Programada: { $time }
reactions-event-manual = Ejecución manual
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = aprobado
reactions-verdict-changes-requested = cambios solicitados
reactions-verdict-commented = comentado
reactions-result-success = correcto
reactions-result-failure = fallido

## What came of a run

reactions-skipped-no-worktree = Omitida porque no hay worktree
reactions-skipped-daily-limit = Omitida porque se alcanzó el límite diario
reactions-not-started = No se pudo iniciar
reactions-running = En ejecución
reactions-no-reply = Sin texto de respuesta
reactions-open-session = Abrir la sesión
reactions-session-ended = Sesión finalizada

## The records of the runs

reactions-history = Historial
reactions-history-note = Lo que hicieron las Reactions cada vez que se ejecutaron
reactions-filter-automations = Filtrar por nombre o evento
reactions-filter = Filtrar Reactions por nombre o evento
reactions-runs = { $count ->
    [one] { $count } ejecución
   *[other] { $count } ejecuciones
}
reactions-no-runs = Aún no hay ejecuciones.
reactions-runs-shown = Se muestran { $shown } de { $total }
reactions-runs-more = Mostrar { $count } más
reactions-column-time = Hora
reactions-column-automation = Nombre
reactions-column-event = Evento
reactions-column-result = Resultado
reactions-sort-none = Ordenar: Por defecto
reactions-sort-time = Ordenar: Hora
reactions-sort-automation = Ordenar: Nombre
reactions-sort-reaction = Ordenar: Reaction
reactions-name-deleted = { $name } (eliminada)
reactions-history-not-loaded = No se pudo cargar el historial.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Evento:{ " " }
reactions-post-skipped = Omitida
reactions-post-done = Completada
reactions-post-working = Trabajando…
reactions-post-no-reply = No hay texto de respuesta.
