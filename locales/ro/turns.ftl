# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Finalizată
turns-state-ask = Întrebare
turns-state-wait = Vă așteaptă
turns-state-working = Lucrează
turns-state-progress = În curs
turns-state-post = Postare

## What the message box says while it is empty

turns-placeholder-reaction = Scrieți ce trebuie să facă și când
turns-placeholder-next = Trimiteți un prompt în continuare
turns-placeholder-next-number = Trimiterea începe runda { $turn } și vă duce la cea mai recentă
turns-placeholder-interrupt = Trimiteți un prompt în timp ce lucrează
turns-placeholder-interrupt-number = Promptul se adaugă la lucrul din runda { $turn }
turns-placeholder-after-work = Prompt de trimis după ce se termină lucrul
turns-placeholder-after-work-number = După ce se termină lucrul, promptul începe runda { $turn }

## The button to the latest turn, over the message box

turns-latest = Înapoi la cea mai recentă rundă ({ $turn })
turns-latest-working = Lucrează la runda { $turn } · Vezi
turns-latest-waiting = Runda { $turn } vă așteaptă · Vezi
turns-latest-ask = Runda { $turn } are o întrebare · Vezi
turns-latest-done = Runda { $turn } s-a finalizat · Vezi

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } mai vechi
turns-preview = Runda { $turn } · { $from } → { $to }
turns-preview-state = Runda { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Eu: { $prompt }

## The list of the turns

turns-list = Listă
turns-list-all = { $count ->
    [one] { $count } rundă, cele mai noi primele
    [few] { $count } runde, cele mai noi primele
   *[other] { $count } de runde, cele mai noi primele
}
turns-list-found = { $count ->
    [one] { $count } rundă
    [few] { $count } runde
   *[other] { $count } de runde
}
turns-list-none = Nicio rundă găsită
turns-list-gap = — Nimic între { $from } și { $to }

## A turn's page

turns-heading = Runda { $turn } · Eu
turns-heading-at = Runda { $turn } · Eu · { $time }
turns-heading-post = Runda { $turn } · A rulat { $name } · { $time }
turns-post-event = Eveniment: { $event }
turns-post-ran = A rulat { $name }
turns-answers-ask = Răspunde la întrebarea din runda { $turn }
turns-answered-by = Răspunsul la întrebare: „{ $prompt }” (runda { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Adăugat
turns-added-at = Adăugat · primit la { $time }
turns-stop-hook = Continuat de hookul Stop
turns-steps-hidden = Ascunse: { $said ->
    [one] { $said } mesaj intermediar
    [few] { $said } mesaje intermediare
   *[other] { $said } de mesaje intermediare
} și { $tools ->
    [one] { $tools } apel de instrument
    [few] { $tools } apeluri de instrumente
   *[other] { $tools } de apeluri de instrumente
}
turns-steps-show = Afișează-le
turns-steps-hide = Ascunde

## A turn just sent, or under way

turns-sent-sending = Se trimite…
turns-sent-starting = Se începe lucrul…
turns-working-tool = Lucrează · apelul de instrument { $call }
turns-answer-comes = Răspunsul va apărea aici când se termină lucrul.
turns-waiting = Vă așteaptă
turns-waiting-tip = Răspundeți în caseta de mesaj

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Permis: { $what }
turns-answer-always = Permis de acum înainte: { $what }
turns-answer-deny = Refuzat: { $what }
turns-answer-question = Răspuns la o întrebare: { $what }
turns-answer-approve = Plan aprobat
turns-answer-revise = Modificări cerute la plan: { $what }

## Skills

turns-skill = Abilitate
turns-skill-started = A început { $skill }
turns-skills-used = Abilități folosite
turns-skill-by-person = Scrisă de utilizator
turns-skill-by-claude = Folosită de Claude
turns-skill-args = Argumente
turns-skill-tools = { $count ->
    [one] { $count } apel de instrument cât a rulat
    [few] { $count } apeluri de instrumente cât a rulat
   *[other] { $count } de apeluri de instrumente cât a rulat
}
turns-skill-using = Folosește { $skill }
turns-skill-using-since = Folosește { $skill } · de la { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Se generează
turns-reply-complete = Finalizat
turns-reply-error = Eroare
turns-reply-cancelled = Întrerupt
turns-working-since = Lucrează · de la { $time }
turns-reply-haiku = Titlu scris de Haiku
turns-reply-regenerate = Regenerează
turns-reply-not-regenerated = Nu s-a putut regenera răspunsul: { $error }
turns-reply-not-sent = Nu s-a putut trimite promptul.
turns-reply-maybe-sent = Este posibil ca promptul să nu fi fost trimis. Dacă nu apare în conversație, încercați din nou.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP este activat în setările contului
turns-cvp-on = CVP este activat

## What the agent does while it works

turns-now = Acum
turns-awaiting-what = Așteaptă
turns-awaiting-then = După aceea
turns-told = Ce a scris
turns-activity-empty = Încă nu a făcut nimic
turns-activity-waiting = În așteptare
turns-activity-more = { $count ->
    [one] Încă { $count } pas
    [few] Încă { $count } pași
   *[other] Încă { $count } de pași
}
turns-activity-less = Afișează mai puțin

## Its steps, and the tool calls in them

turns-steps = Pași
turns-steps-done = Finalizați: { $done } din { $count }
turns-waiting-steps = Pași
turns-waiting-steps-at = Pasul { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } apel de instrument
    [few] { $count } apeluri de instrumente
   *[other] { $count } de apeluri de instrumente
}
turns-step-errors = { $count ->
    [one] { $count } eroare
    [few] { $count } erori
   *[other] { $count } de erori
}
turns-step-running = Rulează
turns-step-success = Reușit
turns-step-error = Eroare
turns-step-stopped = Oprit
turns-step-no-result = Niciun rezultat
turns-step-said = Mesaj intermediar
turns-step-args = Argumente
turns-step-no-args = (Niciunul)

## What runs in the background

turns-background = Rulează în fundal
turns-background-still = Rulează în continuare
turns-task-monitor = Monitorizare
turns-task-agent = Subagent
turns-task-workflow = Flux de lucru
turns-task-shell = Shell
turns-task-since = de { $time }
turns-task-stop = Oprește
turns-task-stopping = Se oprește…
turns-task-stop-tip = Oprește activitatea din lista de sarcini Claude Code și îl anunță pe Claude
