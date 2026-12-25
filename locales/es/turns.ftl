# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Completado
turns-state-ask = Pregunta
turns-state-wait = Te espera
turns-state-working = Trabajando
turns-state-progress = En curso
turns-state-post = Publicación

## What the message box says while it is empty

turns-placeholder-reaction = Escribe qué debe hacer y cuándo
turns-placeholder-next = Envía otro prompt
turns-placeholder-next-number = Al enviar, empieza el turno { $turn } y vas al más reciente
turns-placeholder-interrupt = Envía un prompt mientras trabaja
turns-placeholder-interrupt-number = Al enviar, se suma al trabajo del turno { $turn }
turns-placeholder-after-work = Prompt para enviar después de este trabajo
turns-placeholder-after-work-number = Al enviar, empieza el turno { $turn } después de este trabajo

## The button to the latest turn, over the message box

turns-latest = Volver al más reciente (turno { $turn })
turns-latest-working = Trabajando en el turno { $turn } · Ver
turns-latest-waiting = El turno { $turn } espera tu respuesta · Ver
turns-latest-ask = El turno { $turn } tiene una pregunta para ti · Ver
turns-latest-done = El turno { $turn } ha terminado · Ver

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count ->
    [one] { $count } anterior
   *[other] { $count } anteriores
}
turns-preview = Turno { $turn } · { $from } → { $to }
turns-preview-state = Turno { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Tú: { $prompt }

## The list of the turns

turns-list = Lista
turns-list-all = { $count ->
    [one] { $count } turno, más reciente primero
   *[other] { $count } turnos, más recientes primero
}
turns-list-found = { $count ->
    [one] { $count } turno
   *[other] { $count } turnos
}
turns-list-none = Ningún turno coincide
turns-list-gap = — Nada entre { $from } y { $to }

## A turn's page

turns-heading = Turno { $turn } · Tú
turns-heading-at = Turno { $turn } · Tú · { $time }
turns-heading-post = Turno { $turn } · Se ejecutó { $name } · { $time }
turns-post-event = Evento: { $event }
turns-post-ran = Se ejecutó { $name }
turns-answers-ask = Responde a la pregunta del turno { $turn }
turns-answered-by = Tu respuesta: “{ $prompt }” (turno { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Añadido
turns-added-at = Añadido · recibido: { $time }
turns-stop-hook = Continuado por el hook Stop
turns-steps-hidden = Sin mostrar: { $said ->
    [one] { $said } mensaje intermedio
   *[other] { $said } mensajes intermedios
} y { $tools ->
    [one] { $tools } llamada a herramienta
   *[other] { $tools } llamadas a herramientas
}
turns-steps-show = Mostrar
turns-steps-hide = Ocultar

## A turn just sent, or under way

turns-sent-sending = Enviando…
turns-sent-starting = Empezando a trabajar…
turns-working-tool = Trabajando · llamada a herramienta { $call }
turns-answer-comes = La respuesta aparecerá aquí cuando termine el trabajo.
turns-waiting = Espera tu respuesta
turns-waiting-tip = Responde en el campo de mensaje

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Permitido: { $what }
turns-answer-always = Permitido a partir de ahora: { $what }
turns-answer-deny = Denegado: { $what }
turns-answer-question = Pregunta respondida: { $what }
turns-answer-approve = Plan aprobado
turns-answer-revise = Cambios pedidos en el plan: { $what }

## Skills

turns-skill = Skill
turns-skill-started = Se inició { $skill }
turns-skills-used = Skills usadas
turns-skill-by-person = Escrita por ti
turns-skill-by-claude = Usada por Claude
turns-skill-args = Argumentos
turns-skill-tools = { $count ->
    [one] { $count } llamada a herramienta durante su ejecución
   *[other] { $count } llamadas a herramientas durante su ejecución
}
turns-skill-using = Usando { $skill }
turns-skill-using-since = Usando { $skill } · inicio: { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Generando
turns-reply-complete = Completado
turns-reply-error = Error
turns-reply-cancelled = Interrumpido
turns-working-since = Trabajando · inicio: { $time }
turns-reply-haiku = Título escrito por Haiku
turns-reply-regenerate = Regenerar
turns-reply-not-regenerated = No se pudo regenerar la respuesta: { $error }
turns-reply-not-sent = No se pudo enviar el prompt.
turns-reply-maybe-sent = Puede que el prompt no se haya enviado. Si no está en la conversación, inténtalo de nuevo.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP está activado en los ajustes de la cuenta
turns-cvp-on = CVP está activado

## What the agent does while it works

turns-now = En este momento
turns-awaiting-what = Esperando
turns-awaiting-then = Después
turns-told = Lo que escribió
turns-activity-empty = Aún no ha hecho nada
turns-activity-waiting = En espera
turns-activity-more = { $count ->
    [one] { $count } paso más
   *[other] { $count } pasos más
}
turns-activity-less = Mostrar menos

## Its steps, and the tool calls in them

turns-steps = Pasos
turns-steps-done = { $done } de { $count } completados
turns-waiting-steps = Pasos
turns-waiting-steps-at = Paso { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } llamada a herramienta
   *[other] { $count } llamadas a herramientas
}
turns-step-errors = { $count ->
    [one] { $count } error
   *[other] { $count } errores
}
turns-step-running = En curso
turns-step-success = Correcto
turns-step-error = Error
turns-step-stopped = Detenido
turns-step-no-result = Sin resultado
turns-step-said = Mensaje intermedio
turns-step-args = Argumentos
turns-step-no-args = (Ninguno)

## What runs in the background

turns-background = En segundo plano
turns-background-still = Aún en marcha
turns-task-monitor = Monitor
turns-task-agent = Subagente
turns-task-workflow = Flujo de trabajo
turns-task-shell = Shell
turns-task-since = desde hace { $time }
turns-task-stop = Detener
turns-task-stopping = Deteniendo…
turns-task-stop-tip = Lo detiene en la lista de tareas de Claude Code y se lo comunica a Claude
