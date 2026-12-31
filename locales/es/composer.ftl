# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Por defecto ({ $model })
composer-model-default-note = Modelo por defecto (recomendado) de Claude Code
composer-model-opus-note = Para trabajos complejos y tareas cotidianas
composer-model-fable-note = Para los problemas más difíciles
composer-model-sonnet-note = Eficiente en tareas sencillas
composer-model-haiku-note = Las respuestas más rápidas a preguntas cortas
composer-model-now = Modelo actual
composer-model-api-note = El modelo de la conexión de API (no se puede cambiar)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Otros modelos
composer-switches-on-send = Cambia al enviar
composer-switches-on-send-simplify = Cambia al enviar (Simplificar respuestas: sí)
composer-switches-on-send-to = Cambia a { $names } al enviar
composer-effort-low = Prioriza la velocidad
composer-effort-medium = Estándar
composer-effort-high = Piensa con detenimiento
composer-effort-xhigh = Piensa con más detenimiento
composer-effort-max = Piensa con el máximo detenimiento
composer-effort-and-ultracode = Effort y Ultracode
composer-tools-heading = Herramientas
composer-tools-both = Ultracode y Fast
composer-tools-simplify = Simplificar respuestas
composer-tools-simplify-on = Simplificar respuestas (sí)
composer-tools-goal = Objetivo
composer-tools-goal-about = Convierte el próximo mensaje en el objetivo

## The message box

composer-placeholder = Escribe un prompt para el agente…
composer-chat-placeholder = Escribe un mensaje…
composer-read-only = No se puede escribir en esta sesión desde Gasho
composer-shell = Shell
composer-shell-tip = Lo que empieza por “!” se ejecuta tal cual como comando de shell, en el modo shell de Claude Code
composer-send = Enviar
composer-send-run = Ejecutar
composer-send-schedule = Programar
composer-send-stop = Detener (Esc)
composer-session-starting = Esperando a que la sesión esté en marcha…
composer-session-ended = Esta sesión ha finalizado

## The line under the message box

composer-hint-send = { $keys } para enviar
composer-hint-run = { $keys } para ejecutar el comando de shell
composer-hint-break = { $keys } para una línea nueva
composer-hint-not-started-here = Esta sesión no se creó desde Gasho, así que no puedes enviarle nada
composer-too-long = Tu mensaje es demasiado largo. El máximo es de 20.000 caracteres.
composer-waiting-to-send = { $count ->
    [one] { $count } mensaje en cola. Se enviará cuando termine el trabajo.
   *[other] { $count } mensajes en cola. Se enviarán en orden cuando termine el trabajo.
}
composer-waiting-elsewhere = Esta solicitud no se puede responder desde Gasho. Respóndela en la terminal o en la app oficial.
composer-unsent = Se perdió la conexión, así que puede que tu último prompt no haya llegado.
composer-unsent-put-back = Devolver al campo de mensaje
composer-unsent-put-back-of = { $count ->
    [one] Devolver al campo de mensaje (queda { $count })
   *[other] Devolver al campo de mensaje (quedan { $count })
}
composer-session-no-model = No se puede cambiar de modelo en esta sesión.
composer-session-no-effort = No se puede cambiar el Effort en esta sesión.
composer-session-no-ultracode = No se puede usar Ultracode en esta sesión.
composer-session-no-fast = No se puede usar Fast en esta sesión.
composer-model-no-model = No se puede cambiar de modelo con el modelo actual.
composer-model-no-effort = No se puede cambiar el Effort con el modelo actual.
composer-model-no-ultracode = No se puede usar Ultracode con el modelo actual.
composer-model-no-fast = No se puede usar Fast con el modelo actual.

## Attachments (src/attachment.rs)

composer-attach = Adjuntar archivos
composer-plus-tip = Adjuntar archivos y más
composer-drop = Suelta para adjuntar
composer-attach-not-to-shell = No se pueden adjuntar archivos a un comando de shell
composer-attach-shell = No se pueden adjuntar archivos a un comando de shell.
composer-attach-shell-remove = No se pueden adjuntar archivos a un comando de shell. Quita los adjuntos.
composer-attach-too-many = { $count ->
    [one] Solo puedes adjuntar { $count } archivo
   *[other] Puedes adjuntar hasta { $count } archivos
}
composer-attach-too-large = { $name } supera los { $size } MB
composer-attach-too-large-together = Los adjuntos pueden sumar hasta { $size } MB en total
composer-attach-too-large-to-send = Los adjuntos pueden sumar hasta { $size } MB en total.
composer-attach-unreadable = No se pudo leer { $name }: { $error }
composer-attach-folder = No se puede adjuntar { $name } porque es una carpeta
composer-attach-not-a-file = No se puede adjuntar { $name } porque no es un archivo normal
composer-attach-problems = { $first } (y { $count } más)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } prompt enviado
   *[other] { $count } prompts enviados
}
composer-waiting-cancel = Cancelar
composer-waiting-sending = Enviando…
composer-waiting-until-done = Se enviará cuando termine el trabajo
composer-waiting-until-done-turn = Se enviará cuando termine el trabajo · será el turno { $turn }
composer-waiting-for-step = Llegará después del paso actual · no se puede cancelar
composer-waiting-until-step = Llegará después del paso actual
composer-waiting-for-answer = Llegará cuando respondas a la solicitud
composer-waiting-to-join = Se sumará al trabajo del prompt anterior

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Programar un mensaje
composer-schedule-at = { $date }, { $hour }:{ $minute }
composer-schedule-sending = Se envía el { $time } ({ $left })
composer-schedule-soon = en unos instantes
composer-schedule-in-minutes = en { $count } min
composer-schedule-in-hours = en { $count } h
composer-schedule-in-hours-minutes = en { $hours } h { $minutes } min
composer-schedule-in-days = { $count ->
    [one] en { $count } día
   *[other] en { $count } días
}
composer-schedule-in-days-hours = { $days ->
    [one] en { $days } día y { $hours } h
   *[other] en { $days } días y { $hours } h
}
composer-schedule-sends-note = { $sending }, aunque cierres esta pantalla.
composer-schedule-failed = Falló el mensaje programado para el { $time }
composer-schedule-change = Cambiar
composer-schedule-cancel = Cancelar
composer-schedule-dismiss = Descartar
composer-schedule-no-files = No se puede programar un mensaje con adjuntos. Quítalos o no programes el mensaje.
composer-schedule-no-goal = No se puede programar un objetivo. Desactiva Objetivo o no programes el mensaje.
composer-schedule-past = Ya pasó la hora de envío. Elige otra.
composer-schedule-not-kept = No se pudo programar.
composer-schedule-not-canceled = No se pudo cancelar.
composer-schedule-heading = Programar un mensaje
composer-schedule-edit-heading = Cambiar la hora de envío
composer-schedule-time = Hora
composer-schedule-pick-later = No se puede elegir una hora pasada.
composer-schedule-confirm = Confirmar
composer-schedule-not-changed = No se pudo cambiar la hora.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Turno { $turn } · { $heading }
composer-next-if-stopped = Si lo detienes sin responder, el siguiente será el primer prompt que enviaste
composer-next-if-denied = Si la deniegas, el siguiente será el primer prompt que enviaste

## A permission request

composer-permission-heading = Solicitud de permiso
composer-permission-input = Entrada
composer-permission-allow = Permitir
composer-permission-always = Permitir siempre ({ $what })
composer-permission-always-tip = Permite esto a partir de ahora sin preguntar: { $what }
composer-permission-deny = Denegar
composer-permission-deny-claude = Claude deja de trabajar y espera tu siguiente prompt
composer-permission-deny-agent = Informa a { $agent } de que lo denegaste, y { $agent } responde a eso
composer-permission-old-daemon = No se puede responder desde Gasho porque el gasho-daemon de este servidor de trabajo es demasiado antiguo. Responde en la terminal o en la app oficial.

## A question

composer-question-from = Pregunta de { $agent }
composer-question-many = Elige todas las que quieras
composer-question-as-message = Esta pregunta no se puede responder directamente desde Gasho. Al responder, se cierra la pregunta de la terminal y tu respuesta se envía a Claude como el siguiente mensaje.
composer-question-answered = { $answered } de { $total } respondidas
composer-question-sent = Enviado
composer-question-answer = Responder
composer-question-answer-all = Responde a todas las preguntas
composer-question-stop = Detener sin responder
composer-question-stop-claude = Detiene a Claude sin responder. Claude espera tu siguiente prompt.
composer-question-stop-agent = Devuelve la pregunta a { $agent } sin responderla
composer-question-bubble = ✋ Pregunta

## A question to answer in the terminal

composer-terminal-badge = Responde en la terminal
composer-terminal-expired = La pregunta caducó, así que ya no se puede responder desde Gasho. Respóndela en la terminal.
composer-terminal-undelivered = Esta pregunta no llegó a Gasho, así que no se puede responder desde aquí. Respóndela en la terminal.
composer-terminal-unanswerable = Esta pregunta ya no se puede responder desde Gasho. Respóndela en la terminal.
composer-terminal-attach = Ejecuta este comando en el servidor de trabajo para abrir la terminal de esta sesión (Ctrl+] para salir).
composer-terminal-list = Ejecuta este comando en el servidor de trabajo para ver la lista de terminales de las sesiones.
composer-terminal-pick = Busca en la lista el nombre que corresponde a la carpeta de esta sesión ({ $folder }) y abre su terminal con { $command } (Ctrl+] para salir).
composer-terminal-pick-command = gasho-daemon attach <nombre>
composer-open-official-app = Abrir en la app oficial

## A plan to approve

composer-plan-heading = Aprobación del plan
composer-plan-question = { $agent } ha hecho un plan. ¿Seguir adelante con él?
composer-plan-auto = Sí, en modo auto
composer-plan-edits = Sí, y aprobar cada edición
composer-plan-edits-tip = Pide permiso cada vez que se edita un archivo
composer-plan-revise = Decir qué cambiar
composer-plan-send = Enviar
composer-plan-stop = Detener
composer-plan-stop-tip = Detiene a Claude sin aprobar el plan. Claude espera tu siguiente prompt.

## The work running in the background

composer-background-heading = En segundo plano
composer-background-show = Mostrar lo que se ejecuta en segundo plano
composer-background-hide = Ocultar lo que se ejecuta en segundo plano
composer-background-stop = Detener
composer-background-stop-tip = Lo detiene en la lista de tareas de Claude Code. Claude recibe el aviso.
composer-background-stop-all = Detener todo
composer-background-stop-all-tip = Detiene todo lo que se ejecuta en segundo plano
composer-background-stopping = Deteniendo…

## A paused session coming back

composer-resuming = Reanudando { $agent }.
composer-not-resumed = No se pudo reanudar: { $error }
composer-resume-again = Reintentar
