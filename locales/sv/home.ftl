# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Hem
home-server-count = { $count ->
    [one] { $count } arbetsserver
   *[other] { $count } arbetsservrar
}
home-session-count = { $count ->
    [one] { $count } session
   *[other] { $count } sessioner
}
home-new-session = Ny session
home-reset-order = Återställ layouten
home-reset-order-tip = Lägger tillbaka rutorna i ursprunglig ordning
home-order-not-saved = Kunde inte spara rutornas ordning. { $error }
home-tile-move = Dra för att flytta (piltangenterna fungerar också)

## The numbers at the top

home-busy = Arbetar
home-waiting = Väntar på dig
home-idle = Inaktiva
home-sent = Skickade prompter
home-tokens = Tokens
home-names-more = { $names } och { $count } till
home-names-none = Inga
home-last-day = Senaste dygnet
home-last-day-both = Senaste dygnet (Claude Code, Codex)
home-last-day-subagents = Senaste dygnet (inkl. subagenter)
home-day-before = Jämfört med föregående dygn
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sessioner
home-sessions-none = Inga sessioner har startats från Gasho än.
home-sessions-loading = Väntar på listan…
home-start-session = Starta en session
home-show-less = Visa färre
home-show-all = Visa alla ({ $count })
home-queued = { $count } i kö
home-session-tokens = { $total } tokens
home-session-tokens-with = Tokens som sessionen har använt hittills (inklusive subagenter)
home-session-tokens-without = Tokens som sessionen har använt hittills (exklusive subagenter)
home-cost = ${ $cost }
home-needs-permission = Behörighetsbegäran
home-needs-answer = Väntar på svar
home-waits-for-answer = Väntar på att du ska svara på en fråga
home-waits-for-plan = Väntar på att du ska godkänna planen
home-waits = Väntar på dig

## The notifications

home-notifications = Notiser
home-notifications-count = { " " }({ $count })
home-notifications-spread = Visa alla
home-notifications-stack = Stapla
home-notifications-read = Markera som läst
home-notifications-none = Inga nya notiser

## The tokens

home-breakdown = Tokenfördelning (senaste dygnet)
home-breakdown-none = Inga tokens har använts det senaste dygnet.
home-tokens-input = Indata
home-tokens-output = Utdata
home-tokens-cache-write = Cacheskrivningar
home-tokens-cache-read = Cacheläsningar
home-tokens-cache-read-note = Cacheläsningar är konversationen hittills, som läses på nytt varje gång.
home-heatmap = Värmekarta över tokens
home-heatmap-loading = Laddar…
home-heatmap-none = Inga tokens har använts än. När en session som startats från Gasho använder tokens visas mängden per dag här.
home-heatmap-outdated = Ingen gasho-daemon skickar antalet tokens per dag. Uppdatera gasho-daemon för att visa antalet här.
home-heatmap-note = Dagarna följer japansk tid. Subagenter ingår.
home-heatmap-note-both = Dagarna följer japansk tid. Subagenter ingår för Claude Code men inte för Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokens
home-heatmap-less = Mindre
home-heatmap-more = Mer
home-heatmap-best = Toppdag: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } det senaste året
home-heatmap-months = { $count ->
    [one] { $total } { $unit } på { $count } månad
   *[other] { $total } { $unit } de senaste { $count } månaderna
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } på { $count } vecka
   *[other] { $total } { $unit } de senaste { $count } veckorna
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] Skickade { $count } fil
   *[other] Skickade { $count } filer
}
home-did-send-prompt = Skickade en prompt
home-did-what = { $did }: { $what }
home-did-allow = Tillät
home-did-allow-always = Tillät alltid
home-did-deny = Nekade
home-did-answer = Svarade på en fråga
home-did-approve = Godkände planen
home-did-revise = Bad om ändringar i planen
home-did-answer-permission = Svarade på en behörighetsbegäran
home-did-stop-at-question = Stoppade utan att svara på frågan
home-did-stop-at-plan = Stoppade utan att godkänna planen
home-did-screen = Skärmåtgärd
home-did-screen-times = { $count ->
    [one] { $count } skärmåtgärd
   *[other] { $count } skärmåtgärder
}
home-did-screen-times-on = { $count ->
    [one] { $count } skärmåtgärd · { $device }
   *[other] { $count } skärmåtgärder · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } skärmåtgärd · { $device } med flera
   *[other] { $count } skärmåtgärder · { $device } med flera
}
home-did-enable-plugin = Aktiverade ett tillägg
home-did-disable-plugin = Inaktiverade ett tillägg
home-did-move-plugin = Ändrade ett tilläggs arbetsservrar
home-did-set-plugin = Ändrade en tilläggsinställning
home-did-add-plugin = Lade till ett tillägg
home-did-update-plugin = Uppdaterade ett tillägg
home-did-remove-plugin = Tog bort ett tillägg
home-did-update-daemon = Uppdaterade gasho-daemon
home-did-open-terminal = Öppnade en terminal
home-did-close-terminal = Stängde en terminal
home-did-end-terminal = Avslutade en terminal
home-did-create-folder = Skapade en mapp
home-did-start = Startade
home-did-trust-and-start = Litade på mappen och startade
home-did-clone = Klonade
home-did-add-repo = Lade till ett repo
home-did-remove-repo = Tog bort ett repo
home-did-create-file = Skapade en fil
home-did-save-file = Sparade en fil
home-did-interrupt = Stoppade arbetet
home-did-stop-task = Stoppade en bakgrundsuppgift
home-did-stop-tasks = Stoppade alla bakgrundsuppgifter
home-did-rename = Bytte namn
home-did-rename-unnamed = Bytte namn på en session
home-did-fork = Forkade
home-did-fork-unnamed = Forkade en session
home-did-delete = Raderade
home-did-delete-unnamed = Raderade en session
home-did-pin = Fäste en flik
home-did-unpin = Lossade en flik
home-did-end-outside = Avslutade en konversation utanför Gasho
home-did-delete-worktree = Raderade en worktree
home-did-delete-worktree-force = Raderade en worktree (ändringarna förkastades)
home-operations = Senaste åtgärder
home-operations-none = Inga åtgärder än.
home-operation-of-plugin = Tillägg
home-operation-of-ended = Avslutad session

## The working servers

home-machines = Arbetsservrar
home-machines-none = Inga arbetsservrar har registrerats.
home-machine-sessions = { $count ->
    [one] { $count } session
   *[other] { $count } sessioner
}
home-machine-can-update = { $facts } (uppdatering finns)
home-machine-offline = Offline · Senast ansluten { $when }

## The memory

home-memory = Minne
home-memory-caution = Observera
home-memory-warning = Varning
home-memory-unsupported = Stöds inte
