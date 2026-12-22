# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Voltooid
turns-state-ask = Vraag
turns-state-wait = Wacht op jou
turns-state-working = Bezig
turns-state-progress = Loopt nog
turns-state-post = Bericht

## What the message box says while it is empty

turns-placeholder-reaction = Schrijf wat er moet gebeuren en wanneer
turns-placeholder-next = Stuur een vervolgprompt
turns-placeholder-next-number = Versturen start beurt { $turn } en brengt je naar de nieuwste
turns-placeholder-interrupt = Stuur een prompt terwijl het werk loopt
turns-placeholder-interrupt-number = Versturen vult het werk in beurt { $turn } aan
turns-placeholder-after-work = Prompt om na dit werk te versturen
turns-placeholder-after-work-number = Versturen start beurt { $turn } na dit werk

## The button to the latest turn, over the message box

turns-latest = Terug naar de nieuwste (beurt { $turn })
turns-latest-working = Bezig met beurt { $turn } · Bekijken
turns-latest-waiting = Beurt { $turn } wacht op jou · Bekijken
turns-latest-ask = Beurt { $turn } heeft een vraag voor je · Bekijken
turns-latest-done = Beurt { $turn } is voltooid · Bekijken

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } eerdere
turns-preview = Beurt { $turn } · { $from } → { $to }
turns-preview-state = Beurt { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Jij: { $prompt }

## The list of the turns

turns-list = Lijst
turns-list-all = { $count ->
    [one] { $count } beurt, nieuwste eerst
   *[other] { $count } beurten, nieuwste eerst
}
turns-list-found = { $count ->
    [one] { $count } beurt
   *[other] { $count } beurten
}
turns-list-none = Geen beurten gevonden
turns-list-gap = — Niets van { $from } tot { $to }

## A turn's page

turns-heading = Beurt { $turn } · Jij
turns-heading-at = Beurt { $turn } · Jij · { $time }
turns-heading-post = Beurt { $turn } · { $name } uitgevoerd · { $time }
turns-post-event = Gebeurtenis: { $event }
turns-post-ran = { $name } uitgevoerd
turns-answers-ask = Beantwoordt de vraag in beurt { $turn }
turns-answered-by = Je antwoord: “{ $prompt }” (beurt { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Toegevoegd
turns-added-at = Toegevoegd · ontvangen om { $time }
turns-stop-hook = Voortgezet door de Stop-hook
turns-steps-hidden = Niet getoond: { $said ->
    [one] { $said } tussentijds bericht
   *[other] { $said } tussentijdse berichten
} en { $tools ->
    [one] { $tools } toolaanroep
   *[other] { $tools } toolaanroepen
}
turns-steps-show = Tonen
turns-steps-hide = Verbergen

## A turn just sent, or under way

turns-sent-sending = Versturen…
turns-sent-starting = Het werk begint…
turns-working-tool = Bezig · toolaanroep { $call }
turns-answer-comes = Het antwoord verschijnt hier zodra het werk voltooid is.
turns-waiting = Wacht op jou
turns-waiting-tip = Antwoord in het berichtveld

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = { $what } toegestaan
turns-answer-always = { $what } voortaan toegestaan
turns-answer-deny = { $what } geweigerd
turns-answer-question = Vraag beantwoord: { $what }
turns-answer-approve = Plan goedgekeurd
turns-answer-revise = Aanpassing van het plan gevraagd: { $what }

## Skills

turns-skill = Skill
turns-skill-started = { $skill } gestart
turns-skills-used = Gebruikte skills
turns-skill-by-person = Door jou getypt
turns-skill-by-claude = Door Claude gebruikt
turns-skill-args = Argumenten
turns-skill-tools = { $count ->
    [one] { $count } toolaanroep tijdens de skill
   *[other] { $count } toolaanroepen tijdens de skill
}
turns-skill-using = Bezig met { $skill }
turns-skill-using-since = Bezig met { $skill } · sinds { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Wordt gegenereerd
turns-reply-complete = Voltooid
turns-reply-error = Fout
turns-reply-cancelled = Onderbroken
turns-working-since = Bezig · sinds { $time }
turns-reply-haiku = Kop geschreven door Haiku
turns-reply-regenerate = Opnieuw genereren
turns-reply-not-regenerated = Kon het antwoord niet opnieuw genereren: { $error }
turns-reply-not-sent = Kon de prompt niet versturen.
turns-reply-maybe-sent = De prompt is misschien niet verstuurd. Probeer het opnieuw als die niet in het gesprek staat.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP is ingeschakeld in de instellingen van het account
turns-cvp-on = CVP is ingeschakeld

## What the agent does while it works

turns-now = Op dit moment
turns-awaiting-what = Wacht op
turns-awaiting-then = Daarna
turns-told = Geschreven tekst
turns-activity-empty = Nog niets gedaan
turns-activity-waiting = Stand-by
turns-activity-more = { $count ->
    [one] Nog { $count } stap
   *[other] Nog { $count } stappen
}
turns-activity-less = Minder tonen

## Its steps, and the tool calls in them

turns-steps = Stappen
turns-steps-done = { $done } van { $count } voltooid
turns-waiting-steps = Stappen
turns-waiting-steps-at = Stap { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } toolaanroep
   *[other] { $count } toolaanroepen
}
turns-step-errors = { $count ->
    [one] { $count } fout
   *[other] { $count } fouten
}
turns-step-running = Actief
turns-step-success = Geslaagd
turns-step-error = Fout
turns-step-stopped = Gestopt
turns-step-no-result = Geen resultaat
turns-step-said = Tussentijds bericht
turns-step-args = Argumenten
turns-step-no-args = (Geen)

## What runs in the background

turns-background = Actief op de achtergrond
turns-background-still = Nog actief
turns-task-monitor = Monitor
turns-task-agent = Subagent
turns-task-workflow = Workflow
turns-task-shell = Shell
turns-task-since = al { $time }
turns-task-stop = Stoppen
turns-task-stopping = Stoppen…
turns-task-stop-tip = Stopt het in de takenlijst van Claude Code en laat Claude dat weten
