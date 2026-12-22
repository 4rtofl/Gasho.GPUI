# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Færdig
turns-state-ask = Spørgsmål
turns-state-wait = Venter
turns-state-working = Arbejder
turns-state-progress = I gang
turns-state-post = Opslag

## What the message box says while it is empty

turns-placeholder-reaction = Skriv, hvad den skal gøre og hvornår
turns-placeholder-next = Send en opfølgende prompt
turns-placeholder-next-number = Når du sender, starter runde { $turn }, og du kommer til den nyeste
turns-placeholder-interrupt = Send en prompt, mens den arbejder
turns-placeholder-interrupt-number = Når du sender, føjes det til arbejdet i runde { $turn }
turns-placeholder-after-work = Prompt, der sendes efter dette arbejde
turns-placeholder-after-work-number = Når du sender, starter runde { $turn } efter dette arbejde

## The button to the latest turn, over the message box

turns-latest = Tilbage til den nyeste (runde { $turn })
turns-latest-working = Arbejder på runde { $turn } · Vis
turns-latest-waiting = Runde { $turn } venter på dig · Vis
turns-latest-ask = Runde { $turn } har et spørgsmål til dig · Vis
turns-latest-done = Runde { $turn } er færdig · Vis

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } tidligere
turns-preview = Runde { $turn } · { $from } → { $to }
turns-preview-state = Runde { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Dig: { $prompt }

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
turns-list-none = Ingen matchende runder
turns-list-gap = — Intet fra { $from } til { $to }

## A turn's page

turns-heading = Runde { $turn } · Dig
turns-heading-at = Runde { $turn } · Dig · { $time }
turns-heading-post = Runde { $turn } · { $name } kørte · { $time }
turns-post-event = Hændelse: { $event }
turns-post-ran = { $name } kørte
turns-answers-ask = Besvarer spørgsmålet i runde { $turn }
turns-answered-by = Dit svar: “{ $prompt }” (runde { $turn })
turns-took = { $time } · { $minutes } min.
turns-added = Tilføjet
turns-added-at = Tilføjet · modtaget kl. { $time }
turns-stop-hook = Fortsatte på grund af et Stop-hook
turns-steps-hidden = Ikke vist: { $said ->
    [one] { $said } besked undervejs
   *[other] { $said } beskeder undervejs
} og { $tools } værktøjskald
turns-steps-show = Vis dem
turns-steps-hide = Skjul

## A turn just sent, or under way

turns-sent-sending = Sender…
turns-sent-starting = Starter arbejdet…
turns-working-tool = Arbejder · værktøjskald { $call }
turns-answer-comes = Svaret vises her, når arbejdet er færdigt.
turns-waiting = Venter på dig
turns-waiting-tip = Svar i beskedfeltet

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Tillod { $what }
turns-answer-always = Tillod { $what } fremover
turns-answer-deny = Afviste { $what }
turns-answer-question = Besvarede et spørgsmål: { $what }
turns-answer-approve = Godkendte planen
turns-answer-revise = Bad om ændringer i planen: { $what }

## Skills

turns-skill = Skill
turns-skill-started = Startede { $skill }
turns-skills-used = Brugte skills
turns-skill-by-person = Skrevet af dig
turns-skill-by-claude = Brugt af Claude
turns-skill-args = Argumenter
turns-skill-tools = { $count } værktøjskald, mens den kørte
turns-skill-using = Bruger { $skill }
turns-skill-using-since = Bruger { $skill } · siden kl. { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Genererer
turns-reply-complete = Færdig
turns-reply-error = Fejl
turns-reply-cancelled = Afbrudt
turns-working-since = Arbejder · siden kl. { $time }
turns-reply-haiku = Overskrift skrevet af Haiku
turns-reply-regenerate = Generer igen
turns-reply-not-regenerated = Kunne ikke generere svaret igen: { $error }
turns-reply-not-sent = Kunne ikke sende prompten.
turns-reply-maybe-sent = Prompten er måske ikke sendt. Hvis den ikke er i samtalen, så prøv igen.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP er slået til i kontoens indstillinger
turns-cvp-on = CVP er slået til

## What the agent does while it works

turns-now = Lige nu
turns-awaiting-what = Venter på
turns-awaiting-then = Derefter
turns-told = Hvad den skrev
turns-activity-empty = Intet gjort endnu
turns-activity-waiting = På standby
turns-activity-more = { $count } trin til
turns-activity-less = Vis færre

## Its steps, and the tool calls in them

turns-steps = Trin
turns-steps-done = { $done } af { $count } færdige
turns-waiting-steps = Trin
turns-waiting-steps-at = Trin { $step } / { $steps }
turns-step-tools = { $count } værktøjskald
turns-step-errors = { $count } fejl
turns-step-running = Kører
turns-step-success = Lykkedes
turns-step-error = Fejl
turns-step-stopped = Stoppet
turns-step-no-result = Intet resultat
turns-step-said = Besked undervejs
turns-step-args = Argumenter
turns-step-no-args = (Ingen)

## What runs in the background

turns-background = Kører i baggrunden
turns-background-still = Kører stadig
turns-task-monitor = Overvågning
turns-task-agent = Subagent
turns-task-workflow = Workflow
turns-task-shell = Shell
turns-task-since = i { $time }
turns-task-stop = Stop
turns-task-stopping = Stopper…
turns-task-stop-tip = Stopper det på Claude Codes opgaveliste og giver Claude besked
