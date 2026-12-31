# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Standard ({ $model })
composer-model-default-note = Claude Codes standardmodel (anbefalet)
composer-model-opus-note = Til komplekst arbejde og daglige opgaver
composer-model-fable-note = Til de sværeste problemer
composer-model-sonnet-note = Effektiv til enkle opgaver
composer-model-haiku-note = De hurtigste svar på korte spørgsmål
composer-model-now = Nuværende model
composer-model-api-note = API-forbindelsens model (kan ikke skiftes)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Andre modeller
composer-switches-on-send = Skifter, når du sender
composer-switches-on-send-simplify = Skifter, når du sender (Forenkl svar: til)
composer-switches-on-send-to = Skifter til { $names }, når du sender
composer-effort-low = Prioriterer hastighed
composer-effort-medium = Normal
composer-effort-high = Tænker grundigt
composer-effort-xhigh = Tænker endnu grundigere
composer-effort-max = Tænker så grundigt som muligt
composer-effort-and-ultracode = Effort og Ultracode
composer-tools-heading = Værktøjer
composer-tools-both = Ultracode og Fast
composer-tools-simplify = Forenkl svar
composer-tools-simplify-on = Forenkl svar (til)
composer-tools-goal = Mål
composer-tools-goal-about = Gør den næste besked til målet

## The message box

composer-placeholder = Skriv en prompt til agenten…
composer-chat-placeholder = Skriv en besked…
composer-read-only = Kan ikke skrive til denne session fra Gasho
composer-shell = Shell
composer-shell-tip = Input, der begynder med “!”, køres direkte som en shellkommando i Claude Codes shelltilstand
composer-send = Send
composer-send-run = Kør
composer-send-schedule = Planlæg
composer-send-stop = Stop (Esc)
composer-session-starting = Venter på, at sessionen starter…
composer-session-ended = Denne session er afsluttet

## The line under the message box

composer-hint-send = { $keys } for at sende
composer-hint-run = { $keys } for at køre shellkommandoen
composer-hint-break = { $keys } for ny linje
composer-hint-not-started-here = Sessionen blev ikke startet fra Gasho, så du kan ikke sende til den
composer-too-long = Beskeden er for lang. Den må højst være på 20.000 tegn.
composer-waiting-to-send = { $count ->
    [one] { $count } besked venter. Den sendes, når arbejdet er færdigt.
   *[other] { $count } beskeder venter. De sendes i rækkefølge, når arbejdet er færdigt.
}
composer-waiting-elsewhere = Denne anmodning kan ikke besvares fra Gasho. Svar i terminalen eller den officielle app.
composer-unsent = Forbindelsen blev afbrudt, så din seneste prompt er måske ikke nået frem.
composer-unsent-put-back = Læg den tilbage i beskedfeltet
composer-unsent-put-back-of = Læg den tilbage i beskedfeltet ({ $count } resterer)
composer-session-no-model = Du kan ikke skifte model i denne session.
composer-session-no-effort = Du kan ikke ændre Effort i denne session.
composer-session-no-ultracode = Du kan ikke bruge Ultracode i denne session.
composer-session-no-fast = Du kan ikke bruge Fast i denne session.
composer-model-no-model = Du kan ikke skifte model med den nuværende model.
composer-model-no-effort = Du kan ikke ændre Effort med den nuværende model.
composer-model-no-ultracode = Du kan ikke bruge Ultracode med den nuværende model.
composer-model-no-fast = Du kan ikke bruge Fast med den nuværende model.

## Attachments (src/attachment.rs)

composer-attach = Vedhæft filer
composer-plus-tip = Vedhæft filer m.m.
composer-drop = Slip for at vedhæfte
composer-attach-not-to-shell = Kan ikke vedhæfte filer til en shellkommando
composer-attach-shell = Kan ikke vedhæfte filer til en shellkommando.
composer-attach-shell-remove = Kan ikke vedhæfte filer til en shellkommando. Fjern de vedhæftede filer.
composer-attach-too-many = { $count ->
    [one] Du kan kun vedhæfte { $count } fil
   *[other] Du kan vedhæfte op til { $count } filer
}
composer-attach-too-large = { $name } fylder mere end { $size } MB
composer-attach-too-large-together = Vedhæftede filer må højst fylde { $size } MB i alt
composer-attach-too-large-to-send = Vedhæftede filer må højst fylde { $size } MB i alt.
composer-attach-unreadable = Kunne ikke læse { $name }: { $error }
composer-attach-folder = Kan ikke vedhæfte { $name }, fordi det er en mappe
composer-attach-not-a-file = Kan ikke vedhæfte { $name }, fordi det ikke er en almindelig fil
composer-attach-problems = { $first } (og { $count } til)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } prompt sendt
   *[other] { $count } prompts sendt
}
composer-waiting-cancel = Annuller
composer-waiting-sending = Sender…
composer-waiting-until-done = Sendes, når arbejdet er færdigt
composer-waiting-until-done-turn = Sendes, når arbejdet er færdigt · bliver runde { $turn }
composer-waiting-for-step = Når frem efter det nuværende trin · kan ikke annulleres
composer-waiting-until-step = Når frem efter det nuværende trin
composer-waiting-for-answer = Når frem, når du har svaret på anmodningen
composer-waiting-to-join = Føjes til arbejdet med den forrige prompt

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Planlæg en besked
composer-schedule-at = { $date } kl. { $hour }:{ $minute }
composer-schedule-sending = Sendes den { $time } ({ $left })
composer-schedule-soon = om et øjeblik
composer-schedule-in-minutes = om { $count } min.
composer-schedule-in-hours = om { $count } t.
composer-schedule-in-hours-minutes = om { $hours } t. { $minutes } min.
composer-schedule-in-days = { $count ->
    [one] om { $count } dag
   *[other] om { $count } dage
}
composer-schedule-in-days-hours = { $days ->
    [one] om { $days } dag { $hours } t.
   *[other] om { $days } dage { $hours } t.
}
composer-schedule-sends-note = { $sending }, også selvom Gasho er lukket.
composer-schedule-failed = Beskeden, der var planlagt til den { $time }, blev ikke sendt
composer-schedule-change = Ændr
composer-schedule-cancel = Annuller
composer-schedule-dismiss = Fjern
composer-schedule-no-files = Kan ikke planlægge en besked med vedhæftede filer. Fjern dem, eller lad være med at planlægge beskeden.
composer-schedule-no-goal = Kan ikke planlægge et mål. Slå Mål fra, eller lad være med at planlægge beskeden.
composer-schedule-past = Afsendelsestidspunktet er passeret. Vælg et andet.
composer-schedule-not-kept = Kunne ikke planlægge beskeden.
composer-schedule-not-canceled = Kunne ikke annullere beskeden.
composer-schedule-heading = Planlæg en besked
composer-schedule-edit-heading = Ændr afsendelsestidspunkt
composer-schedule-time = Klokkeslæt
composer-schedule-pick-later = Du kan ikke vælge et tidspunkt, der er passeret.
composer-schedule-confirm = Bekræft
composer-schedule-not-changed = Kunne ikke ændre tidspunktet.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Runde { $turn } · { $heading }
composer-next-if-stopped = Hvis du stopper uden at svare, bliver den første prompt, du har sendt, den næste
composer-next-if-denied = Hvis du afviser, bliver den første prompt, du har sendt, den næste

## A permission request

composer-permission-heading = Anmodning om tilladelse
composer-permission-input = Input
composer-permission-allow = Tillad
composer-permission-always = Tillad altid ({ $what })
composer-permission-always-tip = Tillader fremover dette uden at spørge: { $what }
composer-permission-deny = Afvis
composer-permission-deny-claude = Claude stopper arbejdet og venter på din næste prompt
composer-permission-deny-agent = Fortæller { $agent }, at du har afvist det, og { $agent } svarer på det
composer-permission-old-daemon = Kan ikke svare fra Gasho, fordi gasho-daemon på denne arbejdsserver er for gammel. Svar i terminalen eller den officielle app.

## A question

composer-question-from = Spørgsmål fra { $agent }
composer-question-many = Vælg så mange, du vil
composer-question-as-message = Spørgsmålet kan ikke besvares direkte fra Gasho. Når du svarer, lukkes spørgsmålet i terminalen, og dit svar sendes til Claude som den næste besked.
composer-question-answered = { $answered } af { $total } besvaret
composer-question-sent = Sendt
composer-question-answer = Svar
composer-question-answer-all = Besvar alle spørgsmålene
composer-question-stop = Stop uden at svare
composer-question-stop-claude = Stopper Claude uden at svare. Claude venter på din næste prompt.
composer-question-stop-agent = Går tilbage til { $agent } uden et svar
composer-question-bubble = ✋ Spørgsmål

## A question to answer in the terminal

composer-terminal-badge = Svar i terminalen
composer-terminal-expired = Spørgsmålet fik timeout, så det kan ikke længere besvares fra Gasho. Svar på det i terminalen.
composer-terminal-undelivered = Spørgsmålet nåede ikke frem til Gasho, så det kan ikke besvares herfra. Svar på det i terminalen.
composer-terminal-unanswerable = Spørgsmålet kan ikke længere besvares fra Gasho. Svar på det i terminalen.
composer-terminal-attach = Kør denne kommando på arbejdsserveren for at åbne sessionens terminal (Ctrl+] for at forlade den).
composer-terminal-list = Kør denne kommando på arbejdsserveren for at få en liste over sessionernes terminaler.
composer-terminal-pick = Find navnet for sessionens mappe ({ $folder }) på listen, og åbn terminalen med { $command } (Ctrl+] for at forlade den).
composer-terminal-pick-command = gasho-daemon attach <navn>
composer-open-official-app = Åbn i den officielle app

## A plan to approve

composer-plan-heading = Godkendelse af plan
composer-plan-question = { $agent } har lavet en plan. Vil du gå videre med den?
composer-plan-auto = Ja, i auto-tilstand
composer-plan-edits = Ja, og godkend hver redigering
composer-plan-edits-tip = Beder om tilladelse, hver gang en fil redigeres
composer-plan-revise = Skriv, hvad der skal ændres
composer-plan-send = Send
composer-plan-stop = Stop
composer-plan-stop-tip = Stopper Claude uden at godkende planen. Claude venter på din næste prompt.

## The work running in the background

composer-background-heading = Kører i baggrunden
composer-background-show = Vis, hvad der kører i baggrunden
composer-background-hide = Skjul, hvad der kører i baggrunden
composer-background-stop = Stop
composer-background-stop-tip = Stopper det på Claude Codes opgaveliste. Claude får at vide, at det er stoppet.
composer-background-stop-all = Stop alle
composer-background-stop-all-tip = Stopper alt, der kører i baggrunden
composer-background-stopping = Stopper…

## A paused session coming back

composer-resuming = Genoptager { $agent }.
composer-not-resumed = Kunne ikke genoptage: { $error }
composer-resume-again = Prøv igen
