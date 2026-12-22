# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Klar
turns-state-ask = Fråga
turns-state-wait = Väntar
turns-state-working = Arbetar
turns-state-progress = Pågår
turns-state-post = Inlägg

## What the message box says while it is empty

turns-placeholder-reaction = Skriv vad som ska göras och när
turns-placeholder-next = Skicka en uppföljande prompt
turns-placeholder-next-number = Skicka för att starta omgång { $turn } och gå till den senaste
turns-placeholder-interrupt = Skicka en prompt under arbetet
turns-placeholder-interrupt-number = Skicka för att lägga till i arbetet i omgång { $turn }
turns-placeholder-after-work = Prompt att skicka efter arbetet
turns-placeholder-after-work-number = Skicka för att starta omgång { $turn } efter arbetet

## The button to the latest turn, over the message box

turns-latest = Tillbaka till den senaste (omgång { $turn })
turns-latest-working = Arbetar med omgång { $turn } · Visa
turns-latest-waiting = Omgång { $turn } väntar på dig · Visa
turns-latest-ask = Omgång { $turn } har en fråga till dig · Visa
turns-latest-done = Omgång { $turn } är klar · Visa

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } tidigare
turns-preview = Omgång { $turn } · { $from } → { $to }
turns-preview-state = Omgång { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Du: { $prompt }

## The list of the turns

turns-list = Lista
turns-list-all = { $count ->
    [one] { $count } omgång, senaste först
   *[other] { $count } omgångar, senaste först
}
turns-list-found = { $count ->
    [one] { $count } omgång
   *[other] { $count } omgångar
}
turns-list-none = Inga matchande omgångar
turns-list-gap = — Inget från { $from } till { $to }

## A turn's page

turns-heading = Omgång { $turn } · Du
turns-heading-at = Omgång { $turn } · Du · { $time }
turns-heading-post = Omgång { $turn } · { $name } kördes · { $time }
turns-post-event = Händelse: { $event }
turns-post-ran = { $name } kördes
turns-answers-ask = Svarar på frågan i omgång { $turn }
turns-answered-by = Ditt svar: ”{ $prompt }” (omgång { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Tillagt
turns-added-at = Tillagt · togs emot kl. { $time }
turns-stop-hook = Fortsatte på grund av Stop-hooken
turns-steps-hidden = Visas inte: { $said ->
    [one] { $said } meddelande under arbetet
   *[other] { $said } meddelanden under arbetet
} och { $tools } verktygsanrop
turns-steps-show = Visa dem
turns-steps-hide = Dölj

## A turn just sent, or under way

turns-sent-sending = Skickar…
turns-sent-starting = Börjar arbeta…
turns-working-tool = Arbetar · verktygsanrop { $call }
turns-answer-comes = Svaret visas här när arbetet är klart.
turns-waiting = Väntar på dig
turns-waiting-tip = Svara i meddelandefältet

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Tillät { $what }
turns-answer-always = Tillät { $what } i fortsättningen
turns-answer-deny = Nekade { $what }
turns-answer-question = Svarade på en fråga: { $what }
turns-answer-approve = Godkände planen
turns-answer-revise = Bad om ändringar i planen: { $what }

## Skills

turns-skill = Färdighet
turns-skill-started = Startade { $skill }
turns-skills-used = Färdigheter som användes
turns-skill-by-person = Skrevs av dig
turns-skill-by-claude = Användes av Claude
turns-skill-args = Argument
turns-skill-tools = { $count } verktygsanrop medan den kördes
turns-skill-using = Använder { $skill }
turns-skill-using-since = Använder { $skill } · sedan kl. { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Genererar
turns-reply-complete = Klart
turns-reply-error = Fel
turns-reply-cancelled = Avbrutet
turns-working-since = Arbetar · sedan kl. { $time }
turns-reply-haiku = Rubrik skriven av Haiku
turns-reply-regenerate = Generera om
turns-reply-not-regenerated = Kunde inte generera om svaret: { $error }
turns-reply-not-sent = Kunde inte skicka prompten.
turns-reply-maybe-sent = Det är osäkert om prompten skickades. Försök igen om den inte finns i konversationen.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP är aktiverat i kontots inställningar
turns-cvp-on = CVP är aktiverat

## What the agent does while it works

turns-now = Just nu
turns-awaiting-what = Väntar på
turns-awaiting-then = Därefter
turns-told = Vad agenten skrev
turns-activity-empty = Inget gjort än
turns-activity-waiting = Avvaktar
turns-activity-more = { $count } steg till
turns-activity-less = Visa färre

## Its steps, and the tool calls in them

turns-steps = Steg
turns-steps-done = { $done } av { $count } klara
turns-waiting-steps = Steg
turns-waiting-steps-at = Steg { $step } / { $steps }
turns-step-tools = { $count } verktygsanrop
turns-step-errors = { $count } fel
turns-step-running = Körs
turns-step-success = Lyckades
turns-step-error = Fel
turns-step-stopped = Stoppades
turns-step-no-result = Inget resultat
turns-step-said = Meddelande under arbetet
turns-step-args = Argument
turns-step-no-args = (Inga)

## What runs in the background

turns-background = Körs i bakgrunden
turns-background-still = Körs fortfarande
turns-task-monitor = Övervakning
turns-task-agent = Subagent
turns-task-workflow = Arbetsflöde
turns-task-shell = Shell
turns-task-since = i { $time }
turns-task-stop = Stoppa
turns-task-stopping = Stoppar…
turns-task-stop-tip = Stoppar uppgiften i Claude Codes uppgiftslista och meddelar Claude
