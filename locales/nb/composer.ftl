# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Standard ({ $model })
composer-model-default-note = Standardmodellen (anbefalt) i Claude Code
composer-model-opus-note = For komplekst arbeid og daglige oppgaver
composer-model-fable-note = For de vanskeligste problemene
composer-model-sonnet-note = Effektiv for enkle oppgaver
composer-model-haiku-note = De raskeste svarene på korte spørsmål
composer-model-now = Nåværende modell
composer-model-api-note = Modellen til API-tilkoblingen (kan ikke byttes)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Andre modeller
composer-switches-on-send = Bytter når du sender
composer-switches-on-send-simplify = Bytter når du sender (Forenkle svar: på)
composer-switches-on-send-to = Bytter til { $names } når du sender
composer-effort-low = Prioriterer hastighet
composer-effort-medium = Normalt nivå
composer-effort-high = Tenker grundig
composer-effort-xhigh = Tenker enda grundigere
composer-effort-max = Tenker så grundig som mulig
composer-effort-and-ultracode = Effort og Ultracode
composer-tools-heading = Verktøy
composer-tools-both = Ultracode og Fast
composer-tools-simplify = Forenkle svar
composer-tools-simplify-on = Forenkle svar (på)
composer-tools-goal = Mål
composer-tools-goal-about = Gjør neste melding til målet

## The message box

composer-placeholder = Skriv en prompt til agenten …
composer-chat-placeholder = Skriv en melding …
composer-read-only = Kan ikke skrive til denne økten fra Gasho
composer-shell = Shell
composer-shell-tip = Tekst som begynner med «!», kjøres direkte som en shell-kommando, i shell-modusen til Claude Code
composer-send = Send
composer-send-run = Kjør
composer-send-schedule = Planlegg
composer-send-stop = Stopp (Esc)
composer-session-starting = Venter på at økten skal starte …
composer-session-ended = Denne økten er avsluttet

## The line under the message box

composer-hint-send = { $keys } for å sende
composer-hint-run = { $keys } for å kjøre shell-kommandoen
composer-hint-break = { $keys } for ny linje
composer-hint-not-started-here = Økten ble ikke startet fra Gasho, så du kan ikke sende til den
composer-too-long = Meldingen er for lang. Den kan ha opptil 20{ "\u00A0" }000 tegn.
composer-waiting-to-send = { $count ->
    [one] { $count } melding venter. Den sendes når arbeidet er ferdig.
   *[other] { $count } meldinger venter. De sendes i rekkefølge når arbeidet er ferdig.
}
composer-waiting-elsewhere = Du kan ikke svare på dette fra Gasho. Svar i terminalen eller den offisielle appen.
composer-unsent = Tilkoblingen ble brutt, så den siste prompten din kom kanskje ikke fram.
composer-unsent-put-back = Legg tilbake i meldingsfeltet
composer-unsent-put-back-of = Legg tilbake i meldingsfeltet ({ $count } igjen)
composer-session-no-model = Kan ikke bytte modell i denne økten.
composer-session-no-effort = Kan ikke endre Effort i denne økten.
composer-session-no-ultracode = Kan ikke bruke Ultracode i denne økten.
composer-session-no-fast = Kan ikke bruke Fast i denne økten.
composer-model-no-model = Kan ikke bytte modell med den nåværende modellen.
composer-model-no-effort = Kan ikke endre Effort med den nåværende modellen.
composer-model-no-ultracode = Kan ikke bruke Ultracode med den nåværende modellen.
composer-model-no-fast = Kan ikke bruke Fast med den nåværende modellen.

## Attachments (src/attachment.rs)

composer-attach = Legg ved filer
composer-plus-tip = Legg ved filer og mer
composer-drop = Slipp for å legge ved
composer-attach-not-to-shell = Kan ikke legge ved filer til en shell-kommando
composer-attach-shell = Kan ikke legge ved filer til en shell-kommando.
composer-attach-shell-remove = Kan ikke legge ved filer til en shell-kommando. Fjern vedleggene.
composer-attach-too-many = { $count ->
    [one] Du kan bare legge ved { $count } fil
   *[other] Du kan legge ved opptil { $count } filer
}
composer-attach-too-large = { $name } er over { $size } MB
composer-attach-too-large-together = Vedlegg kan være på opptil { $size } MB til sammen
composer-attach-too-large-to-send = Vedlegg kan være på opptil { $size } MB til sammen.
composer-attach-unreadable = Kunne ikke lese { $name }: { $error }
composer-attach-folder = Kan ikke legge ved { $name } fordi det er en mappe
composer-attach-not-a-file = Kan ikke legge ved { $name } fordi det ikke er en vanlig fil
composer-attach-problems = { $first } (og { $count } til)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } prompt sendt
   *[other] { $count } prompter sendt
}
composer-waiting-cancel = Avbryt sending
composer-waiting-sending = Sender …
composer-waiting-until-done = Sendes når arbeidet er ferdig
composer-waiting-until-done-turn = Sendes når arbeidet er ferdig · blir runde { $turn }
composer-waiting-for-step = Kommer fram etter trinnet som pågår · kan ikke avbrytes
composer-waiting-until-step = Kommer fram etter trinnet som pågår
composer-waiting-for-answer = Kommer fram når du svarer på forespørselen
composer-waiting-to-join = Legges til arbeidet med forrige prompt

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Planlegg en melding
composer-schedule-at = { $date } kl. { $hour }:{ $minute }
composer-schedule-sending = Sendes { $time } ({ $left })
composer-schedule-soon = om et øyeblikk
composer-schedule-in-minutes = om { $count } min
composer-schedule-in-hours = om { $count } t
composer-schedule-in-hours-minutes = om { $hours } t { $minutes } min
composer-schedule-in-days = { $count ->
    [one] om { $count } dag
   *[other] om { $count } dager
}
composer-schedule-in-days-hours = { $days ->
    [one] om { $days } dag { $hours } t
   *[other] om { $days } dager { $hours } t
}
composer-schedule-sends-note = { $sending }, selv om Gasho er lukket.
composer-schedule-failed = Meldingen planlagt til { $time } ble ikke sendt
composer-schedule-change = Endre
composer-schedule-cancel = Avbryt sending
composer-schedule-dismiss = Fjern
composer-schedule-no-files = Kan ikke planlegge en melding med vedlegg. Fjern dem, eller la være å planlegge.
composer-schedule-no-goal = Kan ikke planlegge et mål. Slå av Mål, eller la være å planlegge.
composer-schedule-past = Tidspunktet for sending er passert. Velg et annet tidspunkt.
composer-schedule-not-kept = Kunne ikke planlegge meldingen.
composer-schedule-not-canceled = Kunne ikke avbryte sendingen.
composer-schedule-heading = Planlegg en melding
composer-schedule-edit-heading = Endre når den sendes
composer-schedule-time = Klokkeslett
composer-schedule-pick-later = Kan ikke velge et tidspunkt som er passert.
composer-schedule-confirm = Bekreft
composer-schedule-not-changed = Kunne ikke endre tidspunktet.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Runde { $turn } · { $heading }
composer-next-if-stopped = Hvis du stopper uten å svare, står den første prompten du sendte, for tur
composer-next-if-denied = Hvis du avslår, står den første prompten du sendte, for tur

## A permission request

composer-permission-heading = Forespørsel om tillatelse
composer-permission-input = Inndata
composer-permission-allow = Tillat
composer-permission-always = Tillat alltid ({ $what })
composer-permission-always-tip = Tillater dette fra nå av uten å spørre: { $what }
composer-permission-deny = Avslå
composer-permission-deny-claude = Claude slutter å jobbe og venter på den neste prompten din
composer-permission-deny-agent = Forteller { $agent } at du avslo, og { $agent } reagerer på det
composer-permission-old-daemon = Kan ikke svare fra Gasho fordi gasho-daemon på denne arbeidsserveren er for gammel. Svar i terminalen eller den offisielle appen.

## A question

composer-question-from = Spørsmål fra { $agent }
composer-question-many = Velg så mange du vil
composer-question-as-message = Kan ikke svare på dette spørsmålet direkte fra Gasho. Når du svarer, lukkes spørsmålet i terminalen, og svaret ditt sendes til Claude som neste melding.
composer-question-answered = { $answered } av { $total } besvart
composer-question-sent = Sendt
composer-question-answer = Svar
composer-question-answer-all = Svar på alle spørsmålene
composer-question-stop = Stopp uten å svare
composer-question-stop-claude = Stopper Claude uten å svare. Claude venter på den neste prompten din.
composer-question-stop-agent = Går tilbake til { $agent } uten svar
composer-question-bubble = ✋ Spørsmål

## A question to answer in the terminal

composer-terminal-badge = Svar i terminalen
composer-terminal-expired = Spørsmålet fikk tidsavbrudd, så det kan ikke lenger besvares fra Gasho. Svar på det i terminalen.
composer-terminal-undelivered = Dette spørsmålet kom ikke fram til Gasho, så det kan ikke besvares herfra. Svar på det i terminalen.
composer-terminal-unanswerable = Dette spørsmålet kan ikke lenger besvares fra Gasho. Svar på det i terminalen.
composer-terminal-attach = Kjør denne kommandoen på arbeidsserveren for å åpne terminalen til denne økten (Ctrl+] for å gå ut).
composer-terminal-list = Kjør denne kommandoen på arbeidsserveren for å vise terminalene til øktene.
composer-terminal-pick = Finn navnet for mappen til denne økten ({ $folder }) på listen, og åpne det med { $command } (Ctrl+] for å gå ut).
composer-terminal-pick-command = gasho-daemon attach <navn>
composer-open-official-app = Åpne i den offisielle appen

## A plan to approve

composer-plan-heading = Godkjenning av plan
composer-plan-question = { $agent } har laget en plan. Vil du gå videre med den?
composer-plan-auto = Ja, i auto-modus
composer-plan-edits = Ja, og godkjenn hver endring
composer-plan-edits-tip = Ber om tillatelse hver gang en fil skal endres
composer-plan-revise = Si hva som skal endres
composer-plan-send = Send
composer-plan-stop = Stopp
composer-plan-stop-tip = Stopper Claude uten å godkjenne planen. Claude venter på den neste prompten din.

## The work running in the background

composer-background-heading = Kjører i bakgrunnen
composer-background-show = Vis det som kjører i bakgrunnen
composer-background-hide = Skjul det som kjører i bakgrunnen
composer-background-stop = Stopp
composer-background-stop-tip = Stopper den i oppgavelisten til Claude Code. Claude får beskjed om at den ble stoppet.
composer-background-stop-all = Stopp alle
composer-background-stop-all-tip = Stopper alt som kjører i bakgrunnen
composer-background-stopping = Stopper …

## A paused session coming back

composer-resuming = Gjenopptar { $agent }.
composer-not-resumed = Kunne ikke gjenoppta: { $error }
composer-resume-again = Prøv igjen
