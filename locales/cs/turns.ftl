# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Hotovo
turns-state-ask = Otázka
turns-state-wait = Čeká
turns-state-working = Pracuje
turns-state-progress = Probíhá
turns-state-post = Příspěvek

## What the message box says while it is empty

turns-placeholder-reaction = Napište, co a kdy má dělat
turns-placeholder-next = Napište další prompt
turns-placeholder-next-number = Odesláním začne kolo { $turn } a přejdete na nejnovější
turns-placeholder-interrupt = Pošlete prompt během práce
turns-placeholder-interrupt-number = Přidá se k práci v kole { $turn }
turns-placeholder-after-work = Prompt, který se odešle po této práci
turns-placeholder-after-work-number = Po této práci začne kolo { $turn }

## The button to the latest turn, over the message box

turns-latest = Zpět na nejnovější (kolo { $turn })
turns-latest-working = Pracuje na kole { $turn } · Zobrazit
turns-latest-waiting = Kolo { $turn } čeká na vás · Zobrazit
turns-latest-ask = V kole { $turn } je na vás otázka · Zobrazit
turns-latest-done = Kolo { $turn } je hotové · Zobrazit

## The row of the turns, and what shows over one the pointer is on

turns-earlier = Dřívější: { $count }
turns-preview = Kolo { $turn } · { $from } → { $to }
turns-preview-state = Kolo { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Vy: { $prompt }

## The list of the turns

turns-list = Seznam
turns-list-all = { $count ->
    [one] { $count } kolo, od nejnovějšího
    [few] { $count } kola, od nejnovějšího
   *[other] { $count } kol, od nejnovějšího
}
turns-list-found = { $count ->
    [one] { $count } kolo
    [few] { $count } kola
   *[other] { $count } kol
}
turns-list-none = Žádná odpovídající kola
turns-list-gap = — Od { $from } do { $to } nic

## A turn's page

turns-heading = Kolo { $turn } · Vy
turns-heading-at = Kolo { $turn } · Vy · { $time }
turns-heading-post = Kolo { $turn } · spuštěna { $name } · { $time }
turns-post-event = Událost: { $event }
turns-post-ran = Spuštěna { $name }
turns-answers-ask = Odpovídá na otázku v kole { $turn }
turns-answered-by = Vaše odpověď: „{ $prompt }“ (kolo { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Přidáno
turns-added-at = Přidáno · doručeno { $time }
turns-stop-hook = Pokračování kvůli hooku Stop
turns-steps-hidden = Nezobrazeno: { $said ->
    [one] { $said } průběžná zpráva
    [few] { $said } průběžné zprávy
   *[other] { $said } průběžných zpráv
} a { $tools ->
    [one] { $tools } volání nástroje
    [few] { $tools } volání nástrojů
   *[other] { $tools } volání nástrojů
}
turns-steps-show = Zobrazit je
turns-steps-hide = Skrýt

## A turn just sent, or under way

turns-sent-sending = Odesílá se…
turns-sent-starting = Začíná práce…
turns-working-tool = Pracuje · { $call }. volání nástroje
turns-answer-comes = Až bude práce hotová, objeví se tu odpověď.
turns-waiting = Čeká na vás
turns-waiting-tip = Odpovězte v poli pro zprávu

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Povoleno: { $what }
turns-answer-always = Vždy povoleno: { $what }
turns-answer-deny = Zamítnuto: { $what }
turns-answer-question = Zodpovězena otázka: { $what }
turns-answer-approve = Schválen plán
turns-answer-revise = Vyžádány změny plánu: { $what }

## Skills

turns-skill = Dovednost
turns-skill-started = Spuštěna dovednost { $skill }
turns-skills-used = Použité dovednosti
turns-skill-by-person = Zadáno vámi
turns-skill-by-claude = Použil Claude
turns-skill-args = Argumenty
turns-skill-tools = { $count ->
    [one] { $count } volání nástroje za jejího běhu
    [few] { $count } volání nástrojů za jejího běhu
   *[other] { $count } volání nástrojů za jejího běhu
}
turns-skill-using = Používá { $skill }
turns-skill-using-since = Používá { $skill } · od { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Generuje se
turns-reply-complete = Hotovo
turns-reply-error = Chyba
turns-reply-cancelled = Přerušeno
turns-working-since = Pracuje · od { $time }
turns-reply-haiku = Nadpis napsal Haiku
turns-reply-regenerate = Vygenerovat znovu
turns-reply-not-regenerated = Odpověď se nepodařilo znovu vygenerovat: { $error }
turns-reply-not-sent = Prompt se nepodařilo odeslat.
turns-reply-maybe-sent = Prompt možná nebyl odeslán. Pokud v konverzaci není, zkuste to znovu.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP je zapnuté v nastavení účtu
turns-cvp-on = CVP je zapnuté

## What the agent does while it works

turns-now = Právě teď
turns-awaiting-what = Čeká na
turns-awaiting-then = Potom
turns-told = Co agent napsal
turns-activity-empty = Zatím nic neudělal
turns-activity-waiting = Vyčkává
turns-activity-more = { $count ->
    [one] { $count } další krok
    [few] { $count } další kroky
   *[other] { $count } dalších kroků
}
turns-activity-less = Zobrazit méně

## Its steps, and the tool calls in them

turns-steps = Kroky
turns-steps-done = Hotovo { $done } z { $count }
turns-waiting-steps = Kroky
turns-waiting-steps-at = Krok { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } volání nástroje
    [few] { $count } volání nástrojů
   *[other] { $count } volání nástrojů
}
turns-step-errors = { $count ->
    [one] { $count } chyba
    [few] { $count } chyby
   *[other] { $count } chyb
}
turns-step-running = Probíhá
turns-step-success = Úspěch
turns-step-error = Chyba
turns-step-stopped = Zastaveno
turns-step-no-result = Bez výsledku
turns-step-said = Průběžná zpráva
turns-step-args = Argumenty
turns-step-no-args = (Žádné)

## What runs in the background

turns-background = Běží na pozadí
turns-background-still = Stále běží
turns-task-monitor = Monitor
turns-task-agent = Subagent
turns-task-workflow = Workflow
turns-task-shell = Shell
turns-task-since = už { $time }
turns-task-stop = Zastavit
turns-task-stopping = Zastavuje se…
turns-task-stop-tip = Zastaví úlohu v seznamu úloh Claude Code a Claude se to dozví
