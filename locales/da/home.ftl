# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Hjem
home-server-count = { $count ->
    [one] { $count } arbejdsserver
   *[other] { $count } arbejdsservere
}
home-session-count = { $count ->
    [one] { $count } session
   *[other] { $count } sessioner
}
home-new-session = Ny session
home-reset-order = Nulstil layout
home-reset-order-tip = Sætter felterne tilbage i den oprindelige rækkefølge
home-order-not-saved = Kunne ikke gemme felternes rækkefølge. { $error }
home-tile-move = Træk for at flytte (piletasterne virker også)

## The numbers at the top

home-busy = Arbejder
home-waiting = Venter på dig
home-idle = Inaktive
home-sent = Sendte prompts
home-tokens = Tokens
home-names-more = { $names } og { $count } til
home-names-none = Ingen
home-last-day = Seneste 24 timer
home-last-day-both = Seneste 24 timer (Claude Code, Codex)
home-last-day-subagents = Seneste 24 timer (inkl. subagenter)
home-day-before = Sammenlignet med de foregående 24 timer
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sessioner
home-sessions-none = Ingen sessioner er startet fra Gasho endnu.
home-sessions-loading = Venter på listen…
home-start-session = Start en session
home-show-less = Vis færre
home-show-all = Vis alle ({ $count })
home-queued = { $count } i kø
home-session-tokens = { $total } tokens
home-session-tokens-with = Tokens, som sessionen har brugt indtil nu (inkl. subagenter)
home-session-tokens-without = Tokens, som sessionen har brugt indtil nu (ekskl. subagenter)
home-cost = ${ $cost }
home-needs-permission = Kræver tilladelse
home-needs-answer = Venter på svar
home-waits-for-answer = Venter på, at du besvarer et spørgsmål
home-waits-for-plan = Venter på, at du godkender planen
home-waits = Venter på dig

## The notifications

home-notifications = Notifikationer
home-notifications-count = { " " }({ $count })
home-notifications-spread = Vis alle
home-notifications-stack = Saml
home-notifications-read = Markér alle læst
home-notifications-none = Ingen nye notifikationer

## The tokens

home-breakdown = Fordeling af tokens (seneste 24 timer)
home-breakdown-none = Ingen tokens brugt de seneste 24 timer.
home-tokens-input = Input
home-tokens-output = Output
home-tokens-cache-write = Cacheskrivninger
home-tokens-cache-read = Cachelæsninger
home-tokens-cache-read-note = Cachelæsninger er samtalen indtil nu, som læses igen hver gang.
home-heatmap = Varmekort over tokens
home-heatmap-loading = Indlæser…
home-heatmap-none = Ingen tokens brugt endnu. Når en session, der er startet fra Gasho, bruger nogle, vises mængden for hver dag her.
home-heatmap-outdated = Ingen gasho-daemon sender tokens pr. dag. Opdater gasho-daemon for at se dem her.
home-heatmap-note = Dagene følger japansk tid. Subagenter er talt med.
home-heatmap-note-both = Dagene følger japansk tid. Subagenter er talt med for Claude Code, men ikke for Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokens
home-heatmap-less = Mindre
home-heatmap-more = Mere
home-heatmap-best = Højest: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } det seneste år
home-heatmap-months = { $count ->
    [one] { $total } { $unit } den seneste { $count } måned
   *[other] { $total } { $unit } de seneste { $count } måneder
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } den seneste { $count } uge
   *[other] { $total } { $unit } de seneste { $count } uger
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] Sendte { $count } fil
   *[other] Sendte { $count } filer
}
home-did-send-prompt = Sendte en prompt
home-did-what = { $did }: { $what }
home-did-allow = Tillod
home-did-allow-always = Tillod altid
home-did-deny = Afviste
home-did-answer = Besvarede et spørgsmål
home-did-approve = Godkendte planen
home-did-revise = Bad om ændringer i planen
home-did-answer-permission = Besvarede en anmodning om tilladelse
home-did-stop-at-question = Stoppede uden at besvare spørgsmålet
home-did-stop-at-plan = Stoppede uden at godkende planen
home-did-screen = Skærmhandling
home-did-screen-times = { $count ->
    [one] { $count } skærmhandling
   *[other] { $count } skærmhandlinger
}
home-did-screen-times-on = { $count ->
    [one] { $count } skærmhandling · { $device }
   *[other] { $count } skærmhandlinger · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } skærmhandling · { $device } m.fl.
   *[other] { $count } skærmhandlinger · { $device } m.fl.
}
home-did-enable-plugin = Aktiverede et plugin
home-did-disable-plugin = Deaktiverede et plugin
home-did-move-plugin = Ændrede et plugins arbejdsservere
home-did-set-plugin = Ændrede en pluginindstilling
home-did-add-plugin = Tilføjede et plugin
home-did-update-plugin = Opdaterede et plugin
home-did-remove-plugin = Fjernede et plugin
home-did-update-daemon = Opdaterede gasho-daemon
home-did-open-terminal = Åbnede en terminal
home-did-close-terminal = Lukkede en terminal
home-did-end-terminal = Afsluttede en terminal
home-did-create-folder = Oprettede en mappe
home-did-start = Startede
home-did-trust-and-start = Stolede på mappen og startede
home-did-clone = Klonede
home-did-add-repo = Tilføjede et repository
home-did-remove-repo = Fjernede et repository
home-did-create-file = Oprettede en fil
home-did-save-file = Gemte en fil
home-did-interrupt = Stoppede arbejdet
home-did-stop-task = Stoppede en baggrundsopgave
home-did-stop-tasks = Stoppede alle baggrundsopgaver
home-did-rename = Omdøbte
home-did-rename-unnamed = Omdøbte en session
home-did-fork = Forkede
home-did-fork-unnamed = Forkede en session
home-did-delete = Slettede
home-did-delete-unnamed = Slettede en session
home-did-pin = Fastgjorde en fane
home-did-unpin = Frigjorde en fane
home-did-end-outside = Afsluttede en samtale uden for Gasho
home-did-delete-worktree = Slettede et worktree
home-did-delete-worktree-force = Slettede et worktree (og kasserede ændringerne)
home-operations = Seneste handlinger
home-operations-none = Ingen handlinger endnu.
home-operation-of-plugin = Plugin
home-operation-of-ended = Afsluttet session

## The working servers

home-machines = Arbejdsservere
home-machines-none = Ingen arbejdsservere er registreret.
home-machine-sessions = { $count ->
    [one] { $count } session
   *[other] { $count } sessioner
}
home-machine-can-update = { $facts } (kan opdateres)
home-machine-offline = Offline · sidst forbundet { $when }

## The memory

home-memory = Hukommelse
home-memory-caution = Bemærk
home-memory-warning = Advarsel
home-memory-unsupported = Ikke understøttet
