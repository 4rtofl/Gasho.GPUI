# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } eszközhívás
conversation-tool-input = Bemenet
conversation-tool-result = Eredmény ({ $count } karakter)
conversation-tool-error = Hiba ({ $count } karakter)
conversation-tool-result-label = Eredmény
conversation-tool-no-result = (Még nincs)
conversation-tool-no-output = (Nincs kimenet)
conversation-tool-failed = Hiba
conversation-tools-failed = { $count } hiba
conversation-subagent = Alügynök
conversation-copy = Másolás
conversation-copied = Másolva

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Ez a munkaszerver offline: „{ $server }”. A többi betöltődik, amint csatlakozik.
conversation-not-loaded = Nem sikerült betölteni a beszélgetést: { $error }
conversation-empty = Még nincs üzenet
conversation-loading-older = Korábbi üzenetek betöltése…

## Lines of the conversation

conversation-unreadable = Ez a sor nem jeleníthető meg
conversation-interrupted = Megszakítva
conversation-summarized = Beszélgetés összefoglalva
conversation-link-disabled = A hivatkozás biztonsági okból ki van kapcsolva

## What the person sent

conversation-sent = Elküldött üzenetek
conversation-image = Kép
conversation-pending-command = Futtatásra vár (a munka végeztével)
conversation-pending-running = Futtatás…
conversation-pending-message = Küldésre vár (a munka végeztével)
conversation-pending-step = Küldésre vár (a jelenlegi lépés után)

## Files and images

conversation-press-to-show = { $name } (megtekintés kattintással)
conversation-press-to-save = { $name } (mentés kattintással)
conversation-press-to-enlarge = { $name } (nagyítás kattintással)
conversation-files-offline = A munkaszerver offline, ezért a fájlok nem menthetők.
conversation-media-offline = A munkaszerver offline, ezért a képek és a videók nem jeleníthetők meg.
conversation-media-files-offline = A munkaszerver offline, ezért a képek és a videók nem jeleníthetők meg, a fájlok pedig nem menthetők.
conversation-files-not-sent = Nem sikerült elküldeni: { $error }
conversation-no-reason = (nincs rögzített ok)
conversation-image-named = Kép: { $name }
conversation-image-unsupported = { $name }: Ez a formátum nem jeleníthető meg ({ $type })
conversation-image-missing = { $name }: Nem jeleníthető meg (lehet, hogy a fájlt törölték vagy áthelyezték)
conversation-type-unknown = ismeretlen típus

## An image over the whole window

conversation-viewer-previous = Előző (←)
conversation-viewer-next = Következő (→)
conversation-viewer-unsupported = Ez a formátum nem jeleníthető meg ({ $type })
conversation-viewer-missing = Nem jeleníthető meg (lehet, hogy a fájlt törölték vagy áthelyezték)
conversation-viewer-unreadable = Nem sikerült beolvasni a képet. Lehet, hogy a fájl már nincs meg, vagy a munkaszerver nincs csatlakozva.
conversation-viewer-scale = Nagyítás
conversation-viewer-fit = Teljes kép
conversation-viewer-fit-tip = A teljes kép igazítása a nézethez
conversation-subtasks = Kiosztott munka
conversation-subtask-open = Megnyitás
conversation-subtask-stop = Leállítás
conversation-subtask-stopping = Leállítás…
conversation-subtask-stop-tip = Megszakítja ezt a munkát. A beszélgetés megmarad, és később megnyitható
conversation-subtask-not-stopped = Nem sikerült leállítani
conversation-subtask-full = Megnyitás teljes képernyőn
conversation-subtasks-given = Kiosztott feladatok: { $count }
conversation-subtask-working = Dolgozik
conversation-subtask-done = Kész
conversation-subtask-stopped = Leállítva
conversation-subtask-unfinished = Nem fejeződött be
conversation-subtask-not-started = Nem sikerült elindítani: { $error }
conversation-subtasks-used = Megbízott ügynökök
conversation-subtasks-more = Még { $count }
