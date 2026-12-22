# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Acasă
home-server-count = { $count ->
    [one] { $count } server de lucru
    [few] { $count } servere de lucru
   *[other] { $count } de servere de lucru
}
home-session-count = { $count ->
    [one] { $count } sesiune
    [few] { $count } sesiuni
   *[other] { $count } de sesiuni
}
home-new-session = Sesiune nouă
home-reset-order = Resetează aranjarea
home-reset-order-tip = Readuce dalele la ordinea inițială
home-order-not-saved = Nu s-a putut salva ordinea dalelor. { $error }
home-tile-move = Trageți pentru a muta (funcționează și tastele săgeată)

## The numbers at the top

home-busy = Lucrează
home-waiting = Vă așteaptă
home-idle = Inactive
home-sent = Prompturi trimise
home-tokens = Tokeni
home-names-more = { $names } și încă { $count }
home-names-none = Niciuna
home-last-day = Ultimele 24 h
home-last-day-both = Ultimele 24 h (Claude Code și Codex)
home-last-day-subagents = Ultimele 24 h (cu subagenți)
home-day-before = Față de cele 24 de ore anterioare
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sesiuni
home-sessions-none = Nicio sesiune pornită din Gasho deocamdată.
home-sessions-loading = Se așteaptă lista…
home-start-session = Pornește o sesiune
home-show-less = Afișează mai puțin
home-show-all = Afișează tot ({ $count })
home-queued = { $count } în coadă
home-session-tokens = Tokeni: { $total }
home-session-tokens-with = Tokenii folosiți până acum de această sesiune (inclusiv de subagenți)
home-session-tokens-without = Tokenii folosiți până acum de această sesiune (fără cei ai subagenților)
home-cost = ${ $cost }
home-needs-permission = Cerere de permisiune
home-needs-answer = Așteaptă răspuns
home-waits-for-answer = Așteaptă răspunsul la o întrebare
home-waits-for-plan = Așteaptă aprobarea planului
home-waits = Vă așteaptă

## The notifications

home-notifications = Notificări
home-notifications-count = { " " }({ $count })
home-notifications-spread = Afișează tot
home-notifications-stack = Grupează
home-notifications-read = Toate citite
home-notifications-none = Nicio notificare nouă

## The tokens

home-breakdown = Defalcarea tokenilor (ultimele 24 de ore)
home-breakdown-none = Niciun token folosit în ultimele 24 de ore.
home-tokens-input = Intrare
home-tokens-output = Ieșire
home-tokens-cache-write = Scrieri în cache
home-tokens-cache-read = Citiri din cache
home-tokens-cache-read-note = Citirile din cache reprezintă conversația de până atunci, recitită de fiecare dată.
home-heatmap = Harta termică a tokenilor
home-heatmap-loading = Se încarcă…
home-heatmap-none = Niciun token folosit deocamdată. După ce o sesiune pornită din Gasho consumă tokeni, aici apare cantitatea pentru fiecare zi.
home-heatmap-outdated = Niciun gasho-daemon nu trimite tokenii pe zile. Actualizați gasho-daemon pentru a-i vedea aici.
home-heatmap-note = Zilele sunt după ora Japoniei. Subagenții sunt incluși.
home-heatmap-note-both = Zilele sunt după ora Japoniei. Subagenții sunt incluși pentru Claude Code, dar nu și pentru Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokeni
home-heatmap-less = Mai puțin
home-heatmap-more = Mai mult
home-heatmap-best = Maxim: { $date } ·{ " " }
home-heatmap-year = În ultimul an ({ $unit }): { $total }
home-heatmap-months = { $count ->
    [one] În ultima lună ({ $unit }): { $total }
    [few] În ultimele { $count } luni ({ $unit }): { $total }
   *[other] În ultimele { $count } de luni ({ $unit }): { $total }
}
home-heatmap-weeks = { $count ->
    [one] În ultima săptămână ({ $unit }): { $total }
    [few] În ultimele { $count } săptămâni ({ $unit }): { $total }
   *[other] În ultimele { $count } de săptămâni ({ $unit }): { $total }
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] { $count } fișier trimis
    [few] { $count } fișiere trimise
   *[other] { $count } de fișiere trimise
}
home-did-send-prompt = Prompt trimis
home-did-what = { $did }: { $what }
home-did-allow = Permis
home-did-allow-always = Permis întotdeauna
home-did-deny = Refuzat
home-did-answer = Răspuns la o întrebare
home-did-approve = Plan aprobat
home-did-revise = Modificări cerute la plan
home-did-answer-permission = Răspuns la o cerere de permisiune
home-did-stop-at-question = Oprit fără răspuns la întrebare
home-did-stop-at-plan = Oprit fără aprobarea planului
home-did-screen = Acțiune pe ecran
home-did-screen-times = { $count ->
    [one] { $count } acțiune pe ecran
    [few] { $count } acțiuni pe ecran
   *[other] { $count } de acțiuni pe ecran
}
home-did-screen-times-on = { $count ->
    [one] { $count } acțiune pe ecran · { $device }
    [few] { $count } acțiuni pe ecran · { $device }
   *[other] { $count } de acțiuni pe ecran · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } acțiune pe ecran · { $device } și altele
    [few] { $count } acțiuni pe ecran · { $device } și altele
   *[other] { $count } de acțiuni pe ecran · { $device } și altele
}
home-did-enable-plugin = Plugin activat
home-did-disable-plugin = Plugin dezactivat
home-did-move-plugin = Servere de lucru schimbate pentru un plugin
home-did-set-plugin = Setare de plugin modificată
home-did-add-plugin = Plugin adăugat
home-did-update-plugin = Plugin actualizat
home-did-remove-plugin = Plugin eliminat
home-did-update-daemon = gasho-daemon actualizat
home-did-open-terminal = Terminal deschis
home-did-close-terminal = Terminal închis
home-did-end-terminal = Terminal oprit
home-did-create-folder = Folder creat
home-did-start = Sesiune pornită
home-did-trust-and-start = Încredere acordată și sesiune pornită
home-did-clone = Depozit clonat
home-did-add-repo = Depozit adăugat
home-did-remove-repo = Depozit eliminat
home-did-create-file = Fișier creat
home-did-save-file = Fișier salvat
home-did-interrupt = Activitate oprită
home-did-stop-task = Sarcină din fundal oprită
home-did-stop-tasks = Toate sarcinile din fundal oprite
home-did-rename = Sesiune redenumită
home-did-rename-unnamed = Sesiune redenumită
home-did-fork = Fork creat
home-did-fork-unnamed = Fork creat dintr-o sesiune
home-did-delete = Sesiune ștearsă
home-did-delete-unnamed = Sesiune ștearsă
home-did-pin = Filă fixată
home-did-unpin = Fixarea filei a fost anulată
home-did-end-outside = Conversație din afara Gasho încheiată
home-did-delete-worktree = Worktree șters
home-did-delete-worktree-force = Worktree șters (cu tot cu modificări)
home-operations = Acțiuni recente
home-operations-none = Nicio acțiune deocamdată.
home-operation-of-plugin = Plugin
home-operation-of-ended = Sesiune încheiată

## The working servers

home-machines = Servere de lucru
home-machines-none = Niciun server de lucru înregistrat.
home-machine-sessions = { $count ->
    [one] { $count } sesiune
    [few] { $count } sesiuni
   *[other] { $count } de sesiuni
}
home-machine-can-update = { $facts } (actualizare disponibilă)
home-machine-offline = Offline · Ultima conectare: { $when }

## The memory

home-memory = Memorie
home-memory-caution = Atenție
home-memory-warning = Avertisment
home-memory-unsupported = Neacceptat
