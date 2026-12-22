# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Home
home-server-count = { $count ->
    [one] { $count } werkserver
   *[other] { $count } werkservers
}
home-session-count = { $count ->
    [one] { $count } sessie
   *[other] { $count } sessies
}
home-new-session = Nieuwe sessie
home-reset-order = Indeling herstellen
home-reset-order-tip = Zet de tegels terug in de oorspronkelijke volgorde
home-order-not-saved = Kon de volgorde van de tegels niet opslaan. { $error }
home-tile-move = Sleep om te verplaatsen (de pijltoetsen werken ook)

## The numbers at the top

home-busy = Bezig
home-waiting = Wacht op jou
home-idle = Inactief
home-sent = Verstuurde prompts
home-tokens = Tokens
home-names-more = { $names } en nog { $count }
home-names-none = Geen
home-last-day = Laatste 24 uur
home-last-day-both = Laatste 24 uur (Claude Code en Codex)
home-last-day-subagents = Laatste 24 uur (met subagents)
home-day-before = Vergeleken met de 24 uur daarvoor
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sessies
home-sessions-none = Nog geen sessies gestart vanuit Gasho.
home-sessions-loading = Wachten op de lijst…
home-start-session = Sessie starten
home-show-less = Minder tonen
home-show-all = Alles tonen ({ $count })
home-queued = { $count } in wachtrij
home-session-tokens = { $total } tokens
home-session-tokens-with = Tokens die deze sessie tot nu toe heeft gebruikt (inclusief subagents)
home-session-tokens-without = Tokens die deze sessie tot nu toe heeft gebruikt (zonder subagents)
home-cost = ${ $cost }
home-needs-permission = Toestemmingsverzoek
home-needs-answer = Wacht op antwoord
home-waits-for-answer = Wacht tot je een vraag beantwoordt
home-waits-for-plan = Wacht tot je het plan goedkeurt
home-waits = Wacht op jou

## The notifications

home-notifications = Meldingen
home-notifications-count = { " " }({ $count })
home-notifications-spread = Alles tonen
home-notifications-stack = Stapelen
home-notifications-read = Alles gelezen
home-notifications-none = Geen nieuwe meldingen

## The tokens

home-breakdown = Verdeling van tokens (laatste 24 uur)
home-breakdown-none = Geen tokens gebruikt in de laatste 24 uur.
home-tokens-input = Invoer
home-tokens-output = Uitvoer
home-tokens-cache-write = Naar cache geschreven
home-tokens-cache-read = Uit cache gelezen
home-tokens-cache-read-note = Uit cache gelezen tokens zijn het gesprek tot nu toe, dat elke keer opnieuw wordt gelezen.
home-heatmap = Heatmap van tokens
home-heatmap-loading = Laden…
home-heatmap-none = Nog geen tokens gebruikt. Zodra een vanuit Gasho gestarte sessie tokens gebruikt, verschijnt hier de hoeveelheid per dag.
home-heatmap-outdated = Geen enkele gasho-daemon stuurt tokens per dag door. Werk gasho-daemon bij om ze hier te zien.
home-heatmap-note = Dagen volgens Japanse tijd. Subagents zijn meegeteld.
home-heatmap-note-both = Dagen volgens Japanse tijd. Subagents zijn meegeteld voor Claude Code, maar niet voor Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokens
home-heatmap-less = Minder
home-heatmap-more = Meer
home-heatmap-best = Piek: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } in het afgelopen jaar
home-heatmap-months = { $count ->
    [one] { $total } { $unit } in de afgelopen { $count } maand
   *[other] { $total } { $unit } in de afgelopen { $count } maanden
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } in de afgelopen { $count } week
   *[other] { $total } { $unit } in de afgelopen { $count } weken
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] { $count } bestand verstuurd
   *[other] { $count } bestanden verstuurd
}
home-did-send-prompt = Prompt verstuurd
home-did-what = { $did }: { $what }
home-did-allow = Toegestaan
home-did-allow-always = Altijd toegestaan
home-did-deny = Geweigerd
home-did-answer = Vraag beantwoord
home-did-approve = Plan goedgekeurd
home-did-revise = Aanpassing van het plan gevraagd
home-did-answer-permission = Toestemmingsverzoek beantwoord
home-did-stop-at-question = Gestopt zonder de vraag te beantwoorden
home-did-stop-at-plan = Gestopt zonder het plan goed te keuren
home-did-screen = Schermactie
home-did-screen-times = { $count ->
    [one] { $count } schermactie
   *[other] { $count } schermacties
}
home-did-screen-times-on = { $count ->
    [one] { $count } schermactie · { $device }
   *[other] { $count } schermacties · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } schermactie · { $device } en andere
   *[other] { $count } schermacties · { $device } en andere
}
home-did-enable-plugin = Plug-in ingeschakeld
home-did-disable-plugin = Plug-in uitgeschakeld
home-did-move-plugin = Werkservers van een plug-in gewijzigd
home-did-set-plugin = Instelling van een plug-in gewijzigd
home-did-add-plugin = Plug-in toegevoegd
home-did-update-plugin = Plug-in bijgewerkt
home-did-remove-plugin = Plug-in verwijderd
home-did-update-daemon = gasho-daemon bijgewerkt
home-did-open-terminal = Terminal geopend
home-did-close-terminal = Terminal gesloten
home-did-end-terminal = Terminal beëindigd
home-did-create-folder = Map gemaakt
home-did-start = Gestart
home-did-trust-and-start = Vertrouwd en gestart
home-did-clone = Gekloond
home-did-add-repo = Repository toegevoegd
home-did-remove-repo = Repository weggehaald
home-did-create-file = Bestand gemaakt
home-did-save-file = Bestand opgeslagen
home-did-interrupt = Werk gestopt
home-did-stop-task = Achtergrondtaak gestopt
home-did-stop-tasks = Alle achtergrondtaken gestopt
home-did-rename = Naam gewijzigd
home-did-rename-unnamed = Naam van een sessie gewijzigd
home-did-fork = Geforkt
home-did-fork-unnamed = Sessie geforkt
home-did-delete = Verwijderd
home-did-delete-unnamed = Sessie verwijderd
home-did-pin = Tabblad vastgezet
home-did-unpin = Tabblad losgemaakt
home-did-end-outside = Gesprek buiten Gasho beëindigd
home-did-delete-worktree = Worktree verwijderd
home-did-delete-worktree-force = Worktree verwijderd (wijzigingen weggegooid)
home-operations = Recente acties
home-operations-none = Nog geen acties.
home-operation-of-plugin = Plug-in
home-operation-of-ended = Beëindigde sessie

## The working servers

home-machines = Werkservers
home-machines-none = Geen werkservers geregistreerd.
home-machine-sessions = { $count ->
    [one] { $count } sessie
   *[other] { $count } sessies
}
home-machine-can-update = { $facts } (update beschikbaar)
home-machine-offline = Offline · Laatst verbonden: { $when }

## The memory

home-memory = Geheugen
home-memory-caution = Let op
home-memory-warning = Waarschuwing
home-memory-unsupported = Niet ondersteund
