# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Ferdig
turns-state-ask = Spørsmål
turns-state-wait = Venter
turns-state-working = Jobber
turns-state-progress = Pågår
turns-state-post = Innlegg

## What the message box says while it is empty

turns-placeholder-reaction = Skriv hva den skal gjøre, og når
turns-placeholder-next = Følg opp med en ny prompt
turns-placeholder-next-number = Når du sender, starter runde { $turn }, og du flyttes til den nyeste
turns-placeholder-interrupt = Send en prompt mens agenten jobber
turns-placeholder-interrupt-number = Når du sender, legges prompten til arbeidet i runde { $turn }
turns-placeholder-after-work = Prompt som sendes etter dette arbeidet
turns-placeholder-after-work-number = Når du sender, starter runde { $turn } etter dette arbeidet

## The button to the latest turn, over the message box

turns-latest = Tilbake til nyeste (runde { $turn })
turns-latest-working = Jobber med runde { $turn } · Vis
turns-latest-waiting = Runde { $turn } venter på deg · Vis
turns-latest-ask = Runde { $turn } har et spørsmål til deg · Vis
turns-latest-done = Runde { $turn } er ferdig · Vis

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } tidligere
turns-preview = Runde { $turn } · { $from } → { $to }
turns-preview-state = Runde { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Du: { $prompt }

## The list of the turns

turns-list = Liste
turns-list-all = { $count ->
    [one] { $count } runde, nyeste først
   *[other] { $count } runder, nyeste først
}
turns-list-found = { $count ->
    [one] { $count } runde
   *[other] { $count } runder
}
turns-list-none = Ingen runder samsvarer
turns-list-gap = — Ingenting fra { $from } til { $to }

## A turn's page

turns-heading = Runde { $turn } · Du
turns-heading-at = Runde { $turn } · Du · { $time }
turns-heading-post = Runde { $turn } · { $name } kjørte · { $time }
turns-post-event = Hendelse: { $event }
turns-post-ran = { $name } kjørte
turns-answers-ask = Svarer på spørsmålet i runde { $turn }
turns-answered-by = Svaret ditt: «{ $prompt }» (runde { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Lagt til
turns-added-at = Lagt til · mottatt kl. { $time }
turns-stop-hook = Fortsatte på grunn av Stop-hooken
turns-steps-hidden = Ikke vist: { $said ->
    [one] { $said } melding underveis
   *[other] { $said } meldinger underveis
} og { $tools } verktøykall
turns-steps-show = Vis dem
turns-steps-hide = Skjul

## A turn just sent, or under way

turns-sent-sending = Sender …
turns-sent-starting = Starter arbeidet …
turns-working-tool = Jobber · verktøykall { $call }
turns-answer-comes = Svaret vises her når arbeidet er ferdig.
turns-waiting = Venter på deg
turns-waiting-tip = Svar i meldingsfeltet

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Tillot { $what }
turns-answer-always = Tillot { $what } fra nå av
turns-answer-deny = Avslo { $what }
turns-answer-question = Svarte på et spørsmål: { $what }
turns-answer-approve = Godkjente planen
turns-answer-revise = Ba om endringer i planen: { $what }

## Skills

turns-skill = Skill
turns-skill-started = Startet { $skill }
turns-skills-used = Skills som ble brukt
turns-skill-by-person = Skrevet av deg
turns-skill-by-claude = Brukt av Claude
turns-skill-args = Argumenter
turns-skill-tools = { $count } verktøykall mens den kjørte
turns-skill-using = Bruker { $skill }
turns-skill-using-since = Bruker { $skill } · siden { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Genererer
turns-reply-complete = Ferdig
turns-reply-error = Feil
turns-reply-cancelled = Avbrutt
turns-working-since = Jobber · siden { $time }
turns-reply-haiku = Overskrift skrevet av Haiku
turns-reply-regenerate = Generer på nytt
turns-reply-not-regenerated = Kunne ikke generere svaret på nytt: { $error }
turns-reply-not-sent = Kunne ikke sende prompten.
turns-reply-maybe-sent = Prompten ble kanskje ikke sendt. Prøv igjen hvis den ikke står i samtalen.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP er slått på i innstillingene for kontoen
turns-cvp-on = CVP er på

## What the agent does while it works

turns-now = Akkurat nå
turns-awaiting-what = Venter på
turns-awaiting-then = Etterpå
turns-told = Teksten den skrev
turns-activity-empty = Ingenting er gjort ennå
turns-activity-waiting = Avventer
turns-activity-more = { $count } trinn til
turns-activity-less = Vis mindre

## Its steps, and the tool calls in them

turns-steps = Trinn
turns-steps-done = { $done } av { $count } ferdig
turns-waiting-steps = Trinn
turns-waiting-steps-at = Trinn { $step } / { $steps }
turns-step-tools = { $count } verktøykall
turns-step-errors = { $count } feil
turns-step-running = Kjører
turns-step-success = Vellykket
turns-step-error = Feil
turns-step-stopped = Stoppet
turns-step-no-result = Uten resultat
turns-step-said = Melding underveis
turns-step-args = Argumenter
turns-step-no-args = (Ingen)

## What runs in the background

turns-background = Kjører i bakgrunnen
turns-background-still = Kjører fortsatt
turns-task-monitor = Overvåking
turns-task-agent = Subagent
turns-task-workflow = Arbeidsflyt
turns-task-shell = Shell
turns-task-since = i { $time }
turns-task-stop = Stopp
turns-task-stopping = Stopper …
turns-task-stop-tip = Stopper den i oppgavelisten til Claude Code og gir Claude beskjed
