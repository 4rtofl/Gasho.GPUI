# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Kezdőlap
home-server-count = { $count } munkaszerver
home-session-count = { $count } munkamenet
home-new-session = Új munkamenet
home-reset-order = Elrendezés visszaállítása
home-reset-order-tip = Visszaállítja a csempék eredeti sorrendjét
home-order-not-saved = Nem sikerült menteni a csempék sorrendjét. { $error }
home-tile-move = Áthelyezés húzással (a nyílbillentyűk is működnek)

## The numbers at the top

home-busy = Dolgozik
home-waiting = Önre vár
home-idle = Tétlen
home-sent = Elküldött utasítás
home-tokens = Token
home-names-more = { $names } és még { $count }
home-names-none = Nincs
home-last-day = Elmúlt 24 óra
home-last-day-both = Elmúlt 24 óra (Claude Code és Codex)
home-last-day-subagents = Elmúlt 24 óra (alügynökökkel)
home-day-before = Az azt megelőző 24 órához képest
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Munkamenetek
home-sessions-none = Még nincs a Gashóból indított munkamenet.
home-sessions-loading = Várakozás a listára…
home-start-session = Munkamenet indítása
home-show-less = Kevesebb
home-show-all = Összes megjelenítése ({ $count })
home-queued = { $count } küldésre vár
home-session-tokens = { $total } token
home-session-tokens-with = A munkamenet által eddig használt tokenek (alügynökökkel együtt)
home-session-tokens-without = A munkamenet által eddig használt tokenek (alügynökök nélkül)
home-cost = { $cost } $
home-needs-permission = Engedélykérés
home-needs-answer = Válaszra vár
home-waits-for-answer = Választ vár egy kérdésre
home-waits-for-plan = A terv jóváhagyására vár
home-waits = Önre vár

## The notifications

home-notifications = Értesítések
home-notifications-count = { " " }({ $count })
home-notifications-spread = Kibontás
home-notifications-stack = Halmozás
home-notifications-read = Mind olvasott
home-notifications-none = Nincs új értesítés

## The tokens

home-breakdown = Tokenek megoszlása (elmúlt 24 óra)
home-breakdown-none = Az elmúlt 24 órában nem volt tokenhasználat.
home-tokens-input = Bemenet
home-tokens-output = Kimenet
home-tokens-cache-write = Írás a gyorsítótárba
home-tokens-cache-read = Olvasás a gyorsítótárból
home-tokens-cache-read-note = A gyorsítótárból olvasott rész az addigi beszélgetés, amelyet az ügynök minden alkalommal újraolvas.
home-heatmap = Tokenhőtérkép
home-heatmap-loading = Betöltés…
home-heatmap-none = Még nem volt tokenhasználat. Amint egy Gashóból indított munkamenet tokent használ, itt megjelenik a napi mennyiség.
home-heatmap-outdated = Egyik gasho-daemon sem küld napi tokenadatokat. A megjelenítésükhöz frissítse a gasho-daemont.
home-heatmap-note = A napok japán idő szerint értendők. Az alügynökök is beleszámítanak.
home-heatmap-note-both = A napok japán idő szerint értendők. Az alügynökök a Claude Code-nál beleszámítanak, a Codexnél nem.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = token
home-heatmap-less = Kevesebb
home-heatmap-more = Több
home-heatmap-best = Csúcs: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } az elmúlt évben
home-heatmap-months = { $total } { $unit } az elmúlt { $count } hónapban
home-heatmap-weeks = { $total } { $unit } az elmúlt { $count } hétben

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count } fájl elküldve
home-did-send-prompt = Utasítás elküldve
home-did-what = { $did }: { $what }
home-did-allow = Engedélyezve
home-did-allow-always = Mindig engedélyezve
home-did-deny = Elutasítva
home-did-answer = Kérdés megválaszolva
home-did-approve = Terv jóváhagyva
home-did-revise = Tervmódosítás kérve
home-did-answer-permission = Engedélykérés megválaszolva
home-did-stop-at-question = Leállítva a kérdés megválaszolása nélkül
home-did-stop-at-plan = Leállítva a terv jóváhagyása nélkül
home-did-screen = Képernyőművelet
home-did-screen-times = { $count } képernyőművelet
home-did-screen-times-on = { $count } képernyőművelet · { $device }
home-did-screen-times-on-others = { $count } képernyőművelet · { $device } és továbbiak
home-did-enable-plugin = Bővítmény bekapcsolva
home-did-disable-plugin = Bővítmény kikapcsolva
home-did-move-plugin = Bővítmény munkaszerverei módosítva
home-did-set-plugin = Bővítmény beállítása módosítva
home-did-add-plugin = Bővítmény hozzáadva
home-did-update-plugin = Bővítmény frissítve
home-did-remove-plugin = Bővítmény eltávolítva
home-did-update-daemon = gasho-daemon frissítve
home-did-open-terminal = Terminál megnyitva
home-did-close-terminal = Terminál bezárva
home-did-end-terminal = Terminál leállítva
home-did-create-folder = Mappa létrehozva
home-did-start = Elindítva
home-did-trust-and-start = Megbízhatónak jelölve és elindítva
home-did-clone = Klónozva
home-did-add-repo = Adattár hozzáadva
home-did-remove-repo = Adattár eltávolítva
home-did-create-file = Fájl létrehozva
home-did-save-file = Fájl mentve
home-did-interrupt = Munka leállítva
home-did-stop-task = Háttérfeladat leállítva
home-did-stop-tasks = Összes háttérfeladat leállítva
home-did-rename = Átnevezve
home-did-rename-unnamed = Munkamenet átnevezve
home-did-fork = Elágaztatva
home-did-fork-unnamed = Munkamenet elágaztatva
home-did-delete = Törölve
home-did-delete-unnamed = Munkamenet törölve
home-did-pin = Lap rögzítve
home-did-unpin = Lap rögzítése feloldva
home-did-end-outside = Gashón kívüli beszélgetés befejezve
home-did-delete-worktree = Worktree törölve
home-did-delete-worktree-force = Worktree törölve (módosítások elvetve)
home-operations = Legutóbbi műveletek
home-operations-none = Még nem volt művelet.
home-operation-of-plugin = Bővítmény
home-operation-of-ended = Befejezett munkamenet

## The working servers

home-machines = Munkaszerverek
home-machines-none = Nincs regisztrált munkaszerver.
home-machine-sessions = { $count } munkamenet
home-machine-can-update = { $facts } (frissíthető)
home-machine-offline = Offline · Utolsó kapcsolat: { $when }

## The memory

home-memory = Memória
home-memory-caution = Figyelem
home-memory-warning = Figyelmeztetés
home-memory-unsupported = Nem támogatott
