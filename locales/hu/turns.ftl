# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Kész
turns-state-ask = Kérdés
turns-state-wait = Önre vár
turns-state-working = Dolgozik
turns-state-progress = Folyamatban
turns-state-post = Bejegyzés

## What the message box says while it is empty

turns-placeholder-reaction = Írja le, mit tegyen és mikor
turns-placeholder-next = Folytassa egy újabb utasítással
turns-placeholder-next-number = Küldés: új forduló ({ $turn }.), és ugrás a legújabbra
turns-placeholder-interrupt = Utasítás küldése munka közben
turns-placeholder-interrupt-number = Küldés a most folyó munkához ({ $turn }. forduló)
turns-placeholder-after-work = A munka után küldendő utasítás
turns-placeholder-after-work-number = Küldés: új forduló ({ $turn }.) a munka után

## The button to the latest turn, over the message box

turns-latest = Vissza a legújabbhoz ({ $turn }. forduló)
turns-latest-working = { $turn }. forduló: dolgozik · Megtekintés
turns-latest-waiting = { $turn }. forduló: Önre vár · Megtekintés
turns-latest-ask = { $turn }. forduló: kérdése van · Megtekintés
turns-latest-done = { $turn }. forduló: kész · Megtekintés

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } korábbi
turns-preview = { $turn }. forduló · { $from } → { $to }
turns-preview-state = { $turn }. forduló · { $state } · { $from } → { $to }
turns-preview-prompt = Ön: { $prompt }

## The list of the turns

turns-list = Lista
turns-list-all = { $count } forduló, a legújabb elöl
turns-list-found = { $count } forduló
turns-list-none = Nincs egyező forduló
turns-list-gap = — Nem történt semmi: { $from }–{ $to }

## A turn's page

turns-heading = { $turn }. forduló · Ön
turns-heading-at = { $turn }. forduló · Ön · { $time }
turns-heading-post = { $turn }. forduló · { $name } lefutott · { $time }
turns-post-event = Esemény: { $event }
turns-post-ran = { $name } lefutott
turns-answers-ask = Válasz a kérdésre ({ $turn }. forduló)
turns-answered-by = Az Ön válasza: „{ $prompt }” ({ $turn }. forduló)
turns-took = { $time } · { $minutes } perc
turns-added = Hozzáadva
turns-added-at = Hozzáadva · érkezett: { $time }
turns-stop-hook = A Stop hook folytatta
turns-steps-hidden = Nem látszik: { $said } köztes üzenet és { $tools } eszközhívás
turns-steps-show = Megjelenítés
turns-steps-hide = Elrejtés

## A turn just sent, or under way

turns-sent-sending = Küldés…
turns-sent-starting = A munka kezdődik…
turns-working-tool = Dolgozik · { $call }. eszközhívás
turns-answer-comes = A válasz a munka végeztével itt jelenik meg.
turns-waiting = Önre vár
turns-waiting-tip = Válaszoljon az üzenetmezőben

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Engedélyezve: { $what }
turns-answer-always = Mostantól mindig engedélyezve: { $what }
turns-answer-deny = Elutasítva: { $what }
turns-answer-question = Kérdés megválaszolva: { $what }
turns-answer-approve = Terv jóváhagyva
turns-answer-revise = Tervmódosítás kérve: { $what }

## Skills

turns-skill = Készség
turns-skill-started = Elindult: { $skill }
turns-skills-used = Használt készségek
turns-skill-by-person = Ön írta be
turns-skill-by-claude = Claude használta
turns-skill-args = Argumentumok
turns-skill-tools = { $count } eszközhívás a futása közben
turns-skill-using = Használatban: { $skill }
turns-skill-using-since = Használatban: { $skill } · { $time } óta

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Készül
turns-reply-complete = Kész
turns-reply-error = Hiba
turns-reply-cancelled = Megszakítva
turns-working-since = Dolgozik · { $time } óta
turns-reply-haiku = A címet a Haiku írta
turns-reply-regenerate = Újragenerálás
turns-reply-not-regenerated = Nem sikerült újragenerálni a választ: { $error }
turns-reply-not-sent = Nem sikerült elküldeni az utasítást.
turns-reply-maybe-sent = Lehet, hogy az utasítás nem ment el. Ha nincs a beszélgetésben, próbálja újra.
turns-cvp = CVP ({ $tier })
turns-cvp-account = A CVP a fiók beállításaiban van bekapcsolva
turns-cvp-on = CVP bekapcsolva

## What the agent does while it works

turns-now = Most
turns-awaiting-what = Erre vár
turns-awaiting-then = Utána
turns-told = Amit írt
turns-activity-empty = Még nem történt semmi
turns-activity-waiting = Várakozik
turns-activity-more = Még { $count } lépés
turns-activity-less = Kevesebb

## Its steps, and the tool calls in them

turns-steps = Lépések
turns-steps-done = { $done } / { $count } kész
turns-waiting-steps = Lépések
turns-waiting-steps-at = Lépés: { $step } / { $steps }
turns-step-tools = { $count } eszközhívás
turns-step-errors = { $count } hiba
turns-step-running = Fut
turns-step-success = Sikeres
turns-step-error = Hiba
turns-step-stopped = Leállt
turns-step-no-result = Nincs eredmény
turns-step-said = Köztes üzenet
turns-step-args = Argumentumok
turns-step-no-args = (Nincs)

## What runs in the background

turns-background = Fut a háttérben
turns-background-still = Még fut
turns-task-monitor = Figyelés
turns-task-agent = Alügynök
turns-task-workflow = Munkafolyamat
turns-task-shell = Shell
turns-task-since = futásidő: { $time }
turns-task-stop = Leállítás
turns-task-stopping = Leállítás…
turns-task-stop-tip = A Claude Code feladatlistájában állítja le. Claude értesül a leállításról
