# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Standaard ({ $model })
composer-model-default-note = Het standaardmodel (aanbevolen) van Claude Code
composer-model-default-note-checked = Het standaardmodel (aanbevolen) van Claude Code ({ $ago } gecontroleerd)
composer-model-opus-note = Voor complex werk en dagelijkse taken
composer-model-fable-note = Voor de moeilijkste problemen
composer-model-sonnet-note = Efficiënt voor eenvoudige taken
composer-model-haiku-note = De snelste antwoorden op korte vragen
composer-model-now = Huidig model
composer-model-now-note = Het model dat deze sessie nu gebruikt
composer-model-api-note = Het model van de API-verbinding (kan niet worden gewijzigd)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Andere modellen
composer-now = Nu
composer-tool-on-now = Nu aan
composer-switches-on-send = Schakelt over bij het versturen
composer-switches-on-send-to = Schakelt bij het versturen over naar { $names }
composer-effort-low = Geeft voorrang aan snelheid
composer-effort-medium = Standaard
composer-effort-high = Denkt zorgvuldig na
composer-effort-xhigh = Denkt nog zorgvuldiger na
composer-effort-max = Denkt zo zorgvuldig mogelijk na
composer-effort-and-ultracode = Effort en Ultracode
composer-tools-heading = Tools
composer-tools-both = Ultracode en Fast
composer-ultracode-note = Gebruikt voor elke taak meerdere agents (alleen deze sessie)
composer-fast-note = Versnelt de uitvoer (alleen deze sessie, verbruikt gebruikstegoed)

## The message box

composer-placeholder = Schrijf een prompt voor de agent…
composer-chat-placeholder = Schrijf een bericht…
composer-read-only = Je kunt vanuit Gasho niet in deze sessie schrijven
composer-shell = Shell
composer-send = Versturen
composer-send-run = Uitvoeren
composer-send-schedule = Inplannen
composer-send-stop = Stoppen (Esc)
composer-session-starting = Wachten tot de sessie start…
composer-session-ended = Deze sessie is beëindigd

## The line under the message box

composer-hint-send = { $keys } om te versturen
composer-hint-run = { $keys } om de shellopdracht uit te voeren
composer-hint-break = { $keys } voor een nieuwe regel
composer-hint-not-started-here = Deze sessie is niet vanuit Gasho gestart, dus je kunt er niets naar versturen
composer-not-sent = Versturen is niet gelukt. Je tekst staat weer in het berichtveld.
composer-too-long = Je bericht is te lang
composer-waiting-to-send = { $count ->
    [one] { $count } bericht wacht. Het wordt verstuurd zodra het werk voltooid is.
   *[other] { $count } berichten wachten. Ze worden op volgorde verstuurd zodra het werk voltooid is.
}
composer-question-not-arrived = Deze vraag heeft Gasho niet bereikt, dus beantwoord hem in de terminal of de officiële app. (Dit gebeurt als gasho-daemon opnieuw start of de vraag verloopt voordat je antwoordt, of als de sessie vóór een update is gestart.)
composer-waiting-elsewhere = Wacht op jou. Antwoord in de terminal of de officiële app.
composer-unsent-put-back = Terugzetten in het berichtveld
composer-unsent-put-back-of = Terugzetten in het berichtveld (nog { $count })
composer-unsent-dismiss = Sluiten

## Attachments (src/attachment.rs)

composer-attach = Bestanden bijvoegen
composer-plus-tip = Bestanden bijvoegen en meer
composer-drop = Zet neer om bij te voegen
composer-attach-not-to-shell = Je kunt geen bestanden bijvoegen bij een shellopdracht
composer-attach-shell = Je kunt geen bestanden bijvoegen bij een shellopdracht.
composer-attach-shell-remove = Je kunt geen bestanden bijvoegen bij een shellopdracht. Verwijder de bijlagen.
composer-attach-too-many = { $count ->
    [one] Je kunt maar { $count } bestand bijvoegen
   *[other] Je kunt maximaal { $count } bestanden bijvoegen
}
composer-attach-too-large = { $name } is groter dan { $size } MB
composer-attach-too-large-together = Bijlagen mogen samen maximaal { $size } MB zijn
composer-attach-too-large-to-send = Bijlagen mogen samen maximaal { $size } MB zijn.
composer-attach-unreadable = Kon { $name } niet lezen: { $error }
composer-attach-folder = Kan { $name } niet bijvoegen, omdat het een map is
composer-attach-not-a-file = Kan { $name } niet bijvoegen, omdat het geen gewoon bestand is
composer-attach-problems = { $first } (en nog { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } prompt verstuurd
   *[other] { $count } prompts verstuurd
}
composer-waiting-cancel = Annuleren
composer-waiting-sending = Versturen…
composer-waiting-until-done = Wordt verstuurd zodra het werk voltooid is
composer-waiting-until-done-turn = Wordt verstuurd zodra het werk voltooid is · wordt beurt { $turn }
composer-waiting-for-step = Komt aan na de huidige stap · kan niet worden geannuleerd
composer-waiting-for-answer = Komt aan zodra je het verzoek beantwoordt
composer-waiting-to-join = Wordt toegevoegd aan het werk voor de vorige prompt

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Bericht inplannen
composer-schedule-at = { $date } om { $hour }:{ $minute }
composer-schedule-sends = Wordt verstuurd op { $time }
composer-schedule-failed = Het bericht voor { $time } is niet verstuurd
composer-schedule-change = Wijzigen
composer-schedule-cancel = Annuleren
composer-schedule-dismiss = Verwijderen
composer-schedule-clear = Niet inplannen
composer-schedule-no-files = Een bericht met bijlagen kan niet worden ingepland. Verwijder de bijlagen of plan het bericht niet in.
composer-schedule-past = Het tijdstip om te versturen is voorbij. Kies een ander tijdstip.
composer-schedule-not-kept = Inplannen is niet gelukt.
composer-schedule-not-kept-why = Inplannen mislukt: { $error }
composer-schedule-not-canceled = Annuleren is niet gelukt.
composer-schedule-not-canceled-why = Annuleren mislukt: { $error }
composer-schedule-heading = Bericht inplannen
composer-schedule-edit-heading = Tijdstip van versturen wijzigen
composer-schedule-note = gasho-daemon verstuurt het naar deze sessie op het tijdstip dat je kiest, ook als Gasho gesloten is.
composer-schedule-time = Tijd
composer-schedule-pick-later = Je kunt geen tijdstip in het verleden kiezen.
composer-schedule-confirm = Bevestigen
composer-schedule-not-changed = Kon het tijdstip niet wijzigen.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Beurt { $turn } · { $heading }
composer-next-if-stopped = Als je stopt zonder te antwoorden, volgt de eerste prompt die je hebt verstuurd
composer-next-if-denied = Als je weigert, volgt de eerste prompt die je hebt verstuurd
composer-write-instead = Prompt schrijven

## A permission request

composer-permission-heading = Toestemmingsverzoek
composer-permission-input = Invoer
composer-permission-allow = Toestaan
composer-permission-always = Altijd toestaan ({ $what })
composer-permission-always-tip = Staat dit voortaan toe zonder te vragen: { $what }
composer-permission-deny = Weigeren
composer-permission-deny-claude = Claude stopt met werken en wacht op je volgende prompt
composer-permission-deny-agent = Laat { $agent } weten dat je hebt geweigerd, en { $agent } reageert daarop
composer-permission-old-daemon = Je kunt niet vanuit Gasho antwoorden, omdat de gasho-daemon van deze werkserver te oud is. Antwoord in de terminal of de officiële app.

## A question

composer-question-from = Vraag van { $agent }
composer-question-many = Kies er zoveel als je wilt
composer-question-as-message = Je kunt deze vraag niet rechtstreeks vanuit Gasho beantwoorden. Als je antwoordt, wordt de vraag in de terminal gesloten en gaat je antwoord als volgend bericht naar Claude.
composer-question-answered = { $answered } van { $total } beantwoord
composer-question-sent = Verstuurd
composer-question-answer = Antwoorden
composer-question-answer-all = Beantwoord alle vragen
composer-question-stop = Stoppen zonder te antwoorden
composer-question-stop-claude = Stopt Claude zonder te antwoorden. Claude wacht op je volgende prompt.
composer-question-stop-agent = Gaat zonder antwoord terug naar { $agent }
composer-question-bubble = ✋ Vraag

## A question to answer in the terminal

composer-terminal-badge = Antwoorden in terminal
composer-terminal-expired = De vraag is verlopen, dus je kunt hem niet meer vanuit Gasho beantwoorden. Beantwoord hem in de terminal.
composer-terminal-undelivered = Deze vraag heeft Gasho niet bereikt, dus je kunt hem niet van hieruit beantwoorden. Beantwoord hem in de terminal.
composer-terminal-unanswerable = Je kunt deze vraag niet meer vanuit Gasho beantwoorden. Beantwoord hem in de terminal.
composer-terminal-attach = Voer deze opdracht uit op de werkserver om de terminal van deze sessie te openen (Ctrl+] om te verlaten).
composer-terminal-list = Voer deze opdracht uit op de werkserver om de terminals van de sessies te tonen.
composer-terminal-pick = Zoek in de lijst de naam bij de map van deze sessie ({ $folder }) en open die met { $command } (Ctrl+] om te verlaten).
composer-terminal-pick-command = gasho-daemon attach <naam>
composer-open-official-app = Openen in de officiële app

## A plan to approve

composer-plan-heading = Plan goedkeuren
composer-plan-question = { $agent } heeft een plan gemaakt. Wil je hiermee doorgaan?
composer-plan-auto = Ja, in auto-modus
composer-plan-edits = Ja, en elke bewerking goedkeuren
composer-plan-edits-tip = Vraagt om toestemming telkens als er een bestand wordt bewerkt
composer-plan-revise = Aangeven wat er anders moet
composer-plan-send = Versturen
composer-plan-stop = Stoppen
composer-plan-stop-tip = Stopt Claude zonder het plan goed te keuren. Claude wacht op je volgende prompt.

## The work running in the background

composer-background-heading = Actief op de achtergrond
composer-background-show = Tonen wat er op de achtergrond actief is
composer-background-hide = Verbergen wat er op de achtergrond actief is
composer-background-stop = Stoppen
composer-background-stop-tip = Stopt het in de takenlijst van Claude Code. Claude krijgt te horen dat het is gestopt.
composer-background-stop-all = Alles stoppen
composer-background-stop-all-tip = Stopt alles wat op de achtergrond actief is
composer-background-stopping = Stoppen…

## A paused session coming back

composer-resuming = { $agent } wordt hervat.
composer-not-resumed = Hervatten mislukt: { $error }
composer-resume-again = Opnieuw hervatten
