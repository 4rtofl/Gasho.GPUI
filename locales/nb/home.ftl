# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Hjem
home-server-count = { $count ->
    [one] { $count } arbeidsserver
   *[other] { $count } arbeidsservere
}
home-session-count = { $count ->
    [one] { $count } økt
   *[other] { $count } økter
}
home-new-session = Ny økt
home-reset-order = Tilbakestill oppsett
home-reset-order-tip = Setter flisene tilbake i opprinnelig rekkefølge
home-order-not-saved = Kunne ikke lagre rekkefølgen på flisene. { $error }
home-tile-move = Dra for å flytte (piltastene virker også)

## The numbers at the top

home-busy = Jobber
home-waiting = Venter på deg
home-idle = Ledig
home-sent = Sendte prompter
home-tokens = Tokener
home-names-more = { $names } og { $count } til
home-names-none = Ingen
home-last-day = Siste 24 timer
home-last-day-both = Siste 24 timer (Claude Code og Codex)
home-last-day-subagents = Siste 24 timer (med subagenter)
home-day-before = Sammenlignet med de 24 timene før
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Økter
home-sessions-none = Ingen økter er startet fra Gasho ennå.
home-sessions-loading = Venter på listen …
home-start-session = Start en økt
home-show-less = Vis mindre
home-show-all = Vis alle ({ $count })
home-queued = { $count } i kø
home-session-tokens = { $total } tokener
home-session-tokens-with = Tokener denne økten har brukt så langt (inkludert subagenter)
home-session-tokens-without = Tokener denne økten har brukt så langt (uten subagenter)
home-cost = ${ $cost }
home-needs-permission = Forespørsel om tillatelse
home-needs-answer = Venter på svar
home-waits-for-answer = Venter på at du svarer på et spørsmål
home-waits-for-plan = Venter på at du godkjenner planen
home-waits = Venter på deg

## The notifications

home-notifications = Varsler
home-notifications-count = { " " }({ $count })
home-notifications-spread = Vis alle
home-notifications-stack = Stable
home-notifications-read = Merk alle som lest
home-notifications-none = Ingen nye varsler

## The tokens

home-breakdown = Fordeling av tokener (siste 24 timer)
home-breakdown-none = Ingen tokener er brukt de siste 24 timene.
home-tokens-input = Inndata
home-tokens-output = Utdata
home-tokens-cache-write = Skriving til cache
home-tokens-cache-read = Lesing fra cache
home-tokens-cache-read-note = Lesing fra cache er samtalen så langt, lest på nytt hver gang.
home-heatmap = Varmekart over tokener
home-heatmap-loading = Laster inn …
home-heatmap-none = Ingen tokener er brukt ennå. Når en økt startet fra Gasho bruker noen, vises mengden for hver dag her.
home-heatmap-outdated = Ingen gasho-daemon sender tokener per dag. Oppdater gasho-daemon for å se dem her.
home-heatmap-note = Dagene følger japansk tid. Subagenter er inkludert.
home-heatmap-note-both = Dagene følger japansk tid. Subagenter er inkludert for Claude Code, men ikke for Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokener
home-heatmap-less = Mindre
home-heatmap-more = Mer
home-heatmap-best = Mest: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } det siste året
home-heatmap-months = { $count ->
    [one] { $total } { $unit } siste { $count } måned
   *[other] { $total } { $unit } siste { $count } måneder
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } siste { $count } uke
   *[other] { $total } { $unit } siste { $count } uker
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] Sendte { $count } fil
   *[other] Sendte { $count } filer
}
home-did-send-prompt = Sendte en prompt
home-did-what = { $did }: { $what }
home-did-allow = Tillot
home-did-allow-always = Tillot alltid
home-did-deny = Avslo
home-did-answer = Svarte på et spørsmål
home-did-approve = Godkjente planen
home-did-revise = Ba om endringer i planen
home-did-answer-permission = Svarte på en forespørsel om tillatelse
home-did-stop-at-question = Stoppet uten å svare på spørsmålet
home-did-stop-at-plan = Stoppet uten å godkjenne planen
home-did-screen = Skjermhandling
home-did-screen-times = { $count ->
    [one] { $count } skjermhandling
   *[other] { $count } skjermhandlinger
}
home-did-screen-times-on = { $count ->
    [one] { $count } skjermhandling · { $device }
   *[other] { $count } skjermhandlinger · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } skjermhandling · { $device } og andre
   *[other] { $count } skjermhandlinger · { $device } og andre
}
home-did-enable-plugin = Aktiverte en plugin
home-did-disable-plugin = Deaktiverte en plugin
home-did-move-plugin = Endret arbeidsserverne for en plugin
home-did-set-plugin = Endret en innstilling for en plugin
home-did-add-plugin = La til en plugin
home-did-update-plugin = Oppdaterte en plugin
home-did-remove-plugin = Fjernet en plugin
home-did-update-daemon = Oppdaterte gasho-daemon
home-did-open-terminal = Åpnet en terminal
home-did-close-terminal = Lukket en terminal
home-did-end-terminal = Avsluttet en terminal
home-did-create-folder = Opprettet en mappe
home-did-start = Startet
home-did-trust-and-start = Stolte på mappen og startet
home-did-clone = Klonet
home-did-add-repo = La til et repo
home-did-remove-repo = Fjernet et repo
home-did-create-file = Opprettet en fil
home-did-save-file = Lagret en fil
home-did-interrupt = Stoppet arbeidet
home-did-stop-task = Stoppet en bakgrunnsoppgave
home-did-stop-tasks = Stoppet alle bakgrunnsoppgavene
home-did-rename = Endret navn
home-did-rename-unnamed = Endret navn på en økt
home-did-fork = Forket
home-did-fork-unnamed = Forket en økt
home-did-delete = Slettet
home-did-delete-unnamed = Slettet en økt
home-did-pin = Festet en fane
home-did-unpin = Løsnet en fane
home-did-end-outside = Avsluttet en samtale utenfor Gasho
home-did-delete-worktree = Slettet et worktree
home-did-delete-worktree-force = Slettet et worktree (forkastet endringene)
home-operations = Siste handlinger
home-operations-none = Ingen handlinger ennå.
home-operation-of-plugin = Plugin
home-operation-of-ended = Avsluttet økt

## The working servers

home-machines = Arbeidsservere
home-machines-none = Ingen arbeidsservere er registrert.
home-machine-sessions = { $count ->
    [one] { $count } økt
   *[other] { $count } økter
}
home-machine-can-update = { $facts } (oppdatering tilgjengelig)
home-machine-offline = Frakoblet · Sist tilkoblet { $when }

## The memory

home-memory = Minne
home-memory-caution = Forsiktig
home-memory-warning = Advarsel
home-memory-unsupported = Støttes ikke
