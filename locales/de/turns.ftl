# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Fertig
turns-state-ask = Frage
turns-state-wait = Wartet
turns-state-working = Arbeitet
turns-state-progress = Läuft noch
turns-state-post = Beitrag

## What the message box says while it is empty

turns-placeholder-reaction = Schreiben Sie, was sie wann tun soll
turns-placeholder-next = Weiteren Prompt senden
turns-placeholder-next-number = Senden startet Runde { $turn } und wechselt zur neuesten
turns-placeholder-interrupt = Prompt während der Arbeit senden
turns-placeholder-interrupt-number = Senden ergänzt die Arbeit in Runde { $turn }
turns-placeholder-after-work = Prompt, der nach dieser Arbeit gesendet wird
turns-placeholder-after-work-number = Senden startet Runde { $turn } nach dieser Arbeit

## The button to the latest turn, over the message box

turns-latest = Zurück zur neuesten (Runde { $turn })
turns-latest-working = Runde { $turn } läuft · Ansehen
turns-latest-waiting = Runde { $turn } wartet auf Sie · Ansehen
turns-latest-ask = Runde { $turn } hat eine Frage an Sie · Ansehen
turns-latest-done = Runde { $turn } ist fertig · Ansehen

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } frühere
turns-preview = Runde { $turn } · { $from } → { $to }
turns-preview-state = Runde { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Sie: { $prompt }

## The list of the turns

turns-list = Liste
turns-list-all = { $count ->
    [one] { $count } Runde, neueste zuerst
   *[other] { $count } Runden, neueste zuerst
}
turns-list-found = { $count ->
    [one] { $count } Runde
   *[other] { $count } Runden
}
turns-list-none = Keine passenden Runden
turns-list-gap = – Nichts von { $from } bis { $to }

## A turn's page

turns-heading = Runde { $turn } · Sie
turns-heading-at = Runde { $turn } · Sie · { $time }
turns-heading-post = Runde { $turn } · { $name } ausgeführt · { $time }
turns-post-event = Ereignis: { $event }
turns-post-ran = { $name } ausgeführt
turns-answers-ask = Antwort auf die Frage in Runde { $turn }
turns-answered-by = Ihre Antwort: „{ $prompt }“ (Runde { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Ergänzt
turns-added-at = Ergänzt · eingegangen um { $time }
turns-stop-hook = Durch den Stop-Hook fortgesetzt
turns-steps-hidden = Ausgeblendet: { $said ->
    [one] { $said } Zwischennachricht
   *[other] { $said } Zwischennachrichten
} und { $tools ->
    [one] { $tools } Tool-Aufruf
   *[other] { $tools } Tool-Aufrufe
}
turns-steps-show = Einblenden
turns-steps-hide = Ausblenden

## A turn just sent, or under way

turns-sent-sending = Wird gesendet …
turns-sent-starting = Arbeit beginnt …
turns-working-tool = Arbeitet · Tool-Aufruf { $call }
turns-answer-comes = Die Antwort erscheint hier, sobald die Arbeit fertig ist.
turns-waiting = Wartet auf Sie
turns-waiting-tip = Bitte im Eingabefeld antworten

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Erlaubt: { $what }
turns-answer-always = Immer erlaubt: { $what }
turns-answer-deny = Abgelehnt: { $what }
turns-answer-question = Frage beantwortet: { $what }
turns-answer-approve = Plan genehmigt
turns-answer-revise = Änderungen am Plan angefordert: { $what }

## Skills

turns-skill = Skill
turns-skill-started = { $skill } gestartet
turns-skills-used = Verwendete Skills
turns-skill-by-person = Von Ihnen eingegeben
turns-skill-by-claude = Von Claude verwendet
turns-skill-args = Argumente
turns-skill-tools = { $count ->
    [one] { $count } Tool-Aufruf währenddessen
   *[other] { $count } Tool-Aufrufe währenddessen
}
turns-skill-using = Verwendet { $skill }
turns-skill-using-since = Verwendet { $skill } · seit { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Wird erstellt
turns-reply-complete = Fertig
turns-reply-error = Fehler
turns-reply-cancelled = Unterbrochen
turns-working-since = Arbeitet · seit { $time }
turns-reply-haiku = Überschrift von Haiku verfasst
turns-reply-regenerate = Neu erstellen
turns-reply-not-regenerated = Die Antwort konnte nicht neu erstellt werden: { $error }
turns-reply-not-sent = Der Prompt konnte nicht gesendet werden.
turns-reply-maybe-sent = Der Prompt wurde möglicherweise nicht gesendet. Falls er nicht in der Unterhaltung steht, bitte erneut versuchen.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP ist in den Kontoeinstellungen aktiviert
turns-cvp-on = CVP aktiviert

## What the agent does while it works

turns-now = Aktuell
turns-awaiting-what = Wartet auf
turns-awaiting-then = Danach
turns-told = Text des Agenten
turns-activity-empty = Noch nichts getan
turns-activity-waiting = Wartet ab
turns-activity-more = { $count ->
    [one] { $count } weiterer Schritt
   *[other] { $count } weitere Schritte
}
turns-activity-less = Weniger anzeigen

## Its steps, and the tool calls in them

turns-steps = Schritte
turns-steps-done = { $done } von { $count } fertig
turns-waiting-steps = Schritte
turns-waiting-steps-at = Schritt { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } Tool-Aufruf
   *[other] { $count } Tool-Aufrufe
}
turns-step-errors = { $count } Fehler
turns-step-running = Läuft
turns-step-success = Erfolgreich
turns-step-error = Fehler
turns-step-stopped = Gestoppt
turns-step-no-result = Kein Ergebnis
turns-step-said = Zwischennachricht
turns-step-args = Argumente
turns-step-no-args = (Keine)

## What runs in the background

turns-background = Läuft im Hintergrund
turns-background-still = Läuft noch
turns-task-monitor = Überwachung
turns-task-agent = Subagent
turns-task-workflow = Workflow
turns-task-shell = Shell
turns-task-since = läuft schon { $time }
turns-task-stop = Stoppen
turns-task-stopping = Wird gestoppt …
turns-task-stop-tip = Stoppt die Aufgabe in der Aufgabenliste von Claude Code und informiert Claude
