# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Completato
turns-state-ask = Domanda
turns-state-wait = In attesa
turns-state-working = Al lavoro
turns-state-progress = In corso
turns-state-post = Post

## What the message box says while it is empty

turns-placeholder-reaction = Scrivi cosa deve fare e quando
turns-placeholder-next = Invia un altro prompt
turns-placeholder-next-number = L’invio avvia il turno { $turn } e ti porta all’ultimo
turns-placeholder-interrupt = Invia un prompt mentre è al lavoro
turns-placeholder-interrupt-number = L’invio si aggiunge al lavoro del turno { $turn }
turns-placeholder-after-work = Prompt da inviare al termine di questo lavoro
turns-placeholder-after-work-number = L’invio avvia il turno { $turn } al termine di questo lavoro

## The button to the latest turn, over the message box

turns-latest = Torna all’ultimo (turno { $turn })
turns-latest-working = Al lavoro sul turno { $turn } · Vedi
turns-latest-waiting = Il turno { $turn } è in attesa di te · Vedi
turns-latest-ask = Il turno { $turn } ha una domanda per te · Vedi
turns-latest-done = Turno { $turn } completato · Vedi

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count ->
    [one] { $count } precedente
   *[other] { $count } precedenti
}
turns-preview = Turno { $turn } · { $from } → { $to }
turns-preview-state = Turno { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Tu: { $prompt }

## The list of the turns

turns-list = Elenco
turns-list-all = { $count ->
    [one] { $count } turno, dal più recente
   *[other] { $count } turni, dal più recente
}
turns-list-found = { $count ->
    [one] { $count } turno
   *[other] { $count } turni
}
turns-list-none = Nessun turno corrispondente
turns-list-gap = — Nessuna attività: { $from } → { $to }

## A turn's page

turns-heading = Turno { $turn } · Tu
turns-heading-at = Turno { $turn } · Tu · { $time }
turns-heading-post = Turno { $turn } · { $name } eseguita · { $time }
turns-post-event = Evento: { $event }
turns-post-ran = { $name } eseguita
turns-answers-ask = Risponde alla domanda del turno { $turn }
turns-answered-by = La tua risposta: “{ $prompt }” (turno { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Aggiunto
turns-added-at = Aggiunto · ricevuto: { $time }
turns-stop-hook = Proseguito tramite l’hook Stop
turns-steps-hidden = Non mostrati: { $said ->
    [one] { $said } messaggio intermedio
   *[other] { $said } messaggi intermedi
} e { $tools ->
    [one] { $tools } chiamata a strumento
   *[other] { $tools } chiamate a strumenti
}
turns-steps-show = Mostra
turns-steps-hide = Nascondi

## A turn just sent, or under way

turns-sent-sending = Invio in corso…
turns-sent-starting = Inizio del lavoro…
turns-working-tool = Al lavoro · chiamata a strumento n. { $call }
turns-answer-comes = La risposta comparirà qui al termine del lavoro.
turns-waiting = In attesa di te
turns-waiting-tip = Rispondi nella casella del messaggio

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Consentito: { $what }
turns-answer-always = Consentito sempre: { $what }
turns-answer-deny = Negato: { $what }
turns-answer-question = Risposta a una domanda: { $what }
turns-answer-approve = Piano approvato
turns-answer-revise = Richieste modifiche al piano: { $what }

## Skills

turns-skill = Skill
turns-skill-started = { $skill } avviata
turns-skills-used = Skill usate
turns-skill-by-person = Digitata da te
turns-skill-by-claude = Usata da Claude
turns-skill-args = Argomenti
turns-skill-tools = { $count ->
    [one] { $count } chiamata a strumento durante l’esecuzione
   *[other] { $count } chiamate a strumenti durante l’esecuzione
}
turns-skill-using = In uso: { $skill }
turns-skill-using-since = In uso: { $skill } · inizio: { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Generazione in corso
turns-reply-complete = Completata
turns-reply-error = Errore
turns-reply-cancelled = Interrotta
turns-working-since = Al lavoro · inizio: { $time }
turns-reply-haiku = Titolo scritto da Haiku
turns-reply-regenerate = Rigenera
turns-reply-not-regenerated = Impossibile rigenerare la risposta: { $error }
turns-reply-not-sent = Impossibile inviare il prompt.
turns-reply-maybe-sent = Il prompt potrebbe non essere stato inviato. Se non è nella conversazione, riprova.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP è attivo nelle impostazioni dell’account
turns-cvp-on = CVP è attivo

## What the agent does while it works

turns-now = In questo momento
turns-awaiting-what = In attesa di
turns-awaiting-then = Al termine
turns-told = Cosa ha scritto
turns-activity-empty = Ancora nessuna attività
turns-activity-waiting = In standby
turns-activity-more = { $count ->
    [one] { $count } altro passaggio
   *[other] Altri { $count } passaggi
}
turns-activity-less = Mostra meno

## Its steps, and the tool calls in them

turns-steps = Passaggi
turns-steps-done = Completati: { $done } di { $count }
turns-waiting-steps = Passaggi
turns-waiting-steps-at = Passaggio { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } chiamata a strumento
   *[other] { $count } chiamate a strumenti
}
turns-step-errors = { $count ->
    [one] { $count } errore
   *[other] { $count } errori
}
turns-step-running = In esecuzione
turns-step-success = Riuscito
turns-step-error = Errore
turns-step-stopped = Interrotto
turns-step-no-result = Nessun risultato
turns-step-said = Messaggio intermedio
turns-step-args = Argomenti
turns-step-no-args = (Nessuno)

## What runs in the background

turns-background = In esecuzione in background
turns-background-still = Ancora in esecuzione
turns-task-monitor = Monitoraggio
turns-task-agent = Subagente
turns-task-workflow = Workflow
turns-task-shell = Shell
turns-task-since = da { $time }
turns-task-stop = Interrompi
turns-task-stopping = Interruzione in corso…
turns-task-stop-tip = Interrompe l’attività nell’elenco delle attività di Claude Code e ne informa Claude
