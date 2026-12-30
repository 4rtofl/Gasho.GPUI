# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Fájlok
files-new = Új fájl
files-new-tip = Új fájl létrehozása ebben a mappában
files-edit = Szerkesztés
files-edit-tip = A fájl szerkesztése
files-edit-read-only = Ez a fájl nem írható (csak olvasható)
files-stop-editing = Mégse
files-save-tip = Mentés (Ctrl+S, ⌘S)

## A new file

files-new-name = Az új fájl neve (ebben a mappában jön létre)
files-create = Létrehozás
files-creating = Létrehozás…
files-not-created = Nem sikerült létrehozni a fájlt.
files-name-missing = Adjon meg egy fájlnevet.
files-name-spaces = A fájlnév nem kezdődhet és nem végződhet szóközzel.
files-name-not-allowed = Ez a név nem használható.
files-name-slash = A névben nem lehet / jel. Ha másik mappában szeretné létrehozni a fájlt, előbb nyissa meg azt a mappát.
files-name-control = A fájlnévben nem lehet sortörés vagy vezérlőkarakter.
files-name-long = A fájlnév túl hosszú.

## The files of a folder

files-empty-folder = Ez a mappa üres.
files-truncated = Név szerint az első { $count } látható.
files-read-at = Betöltve: { $time }
files-outside = Mappán kívül
files-outside-tip = A munkamenet mappáján kívülre mutató hivatkozás nem nyitható meg.
files-broken-link = Hibás hivatkozás
files-cannot-open = Nem nyitható meg
files-unsaved = Nincs mentve

## A file

files-changed = Módosítva: { $time }
files-lines = { $count } sor
files-crlf = A fájl sortörései CRLF típusúak. Mentéskor is azok maradnak.
files-read-only = Csak olvasható
files-unsaved-changes = Nem mentett módosítások
files-saved = Mentve ({ $time })
files-view = Előnézet
files-source = Szöveg
files-wrap = Tördelés
files-wrap-tip = Hosszú sorok tördelése
files-too-large = Ez a fájl túl nagy a megjelenítéshez ({ $size }). A szöveg legfeljebb 1 MB, a kép legfeljebb 5 MB lehet.
files-not-text = Ez nem szövegfájl (bináris, vagy a kódolása nem UTF-8), ezért nem jelenik meg.
files-empty-file = Ez a fájl üres.
files-encoding-auto = Automatikus
files-view-only = Csak megtekintés
files-view-only-tip = Csak az UTF-8-ként helyesen olvasható fájlok szerkeszthetők és menthetők
files-crlf-view-only = Ebben a fájlban CRLF sorvégek vannak.
files-loading = Betöltés…
files-line-too-long = Egy sor túl hosszú, ezért a szöveg nem jelenik meg. Ha a kódolás hibás, válasszon másikat a fenti mezőben.
files-not-text-in-encoding = A fájl nem olvasható szövegként, ezért nem jelenik meg. Próbáljon másik kódolást választani a fenti mezőben.

## Saving a file

files-not-saved = Nem sikerült menteni a fájlt.
files-conflict = Ez a fájl a szerkesztés megkezdése óta megváltozott (lehet, hogy Claude módosította). Ha felülírja, ezek a változások elvesznek.
files-conflict-refused = A fájl nem lett mentve. A szerkesztés megkezdése óta megváltozott (lehet, hogy Claude módosította). Ha felülírja, ezek a változások elvesznek.
files-overwrite = Felülírás
files-discard-and-reload = Szerkesztések elvetése és újratöltés
files-discard-and-reload-question = Elveti a szerkesztéseket, és betölti a fájl jelenlegi állapotát?
files-discard-question = Elveti a nem mentett módosításokat, és befejezi a szerkesztést?
files-leave-title = Elhagyja a webhelyet?
files-leave-detail = Előfordulhat, hogy a módosításai nem lesznek mentve.
files-leave = Elhagyás
files-view-not-kept = Nem sikerült menteni a fájlok megjelenítési módját. { $error }

## A picture

files-image-loading = Kép betöltése…
files-image-format = Ilyen formátumú kép nem jeleníthető meg ({ $type }).
files-image-unreadable = Nem sikerült beolvasni a kép adatait.
files-image-not-decoded = Nem sikerült dekódolni a képet. { $error }
files-image-not-read = Nem sikerült képként beolvasni, ezért nem jelenik meg.
files-image-too-large = Ez a kép túl nagy a megjelenítéshez ({ $size }). A kép legfeljebb 5 MB lehet.
files-image-previous = Előző kép (←)
files-image-next = Következő kép (→)
files-image-scale = Nagyítás
files-image-fit = Teljes kép
files-image-fit-tip = Vissza ahhoz a mérethez, amelynél a teljes kép elfér

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Vissza a munkamenethez
files-panel-width-not-kept = Nem sikerült menteni a panel szélességét. { $error }
files-session-not-found = Ez a munkamenet nem található. Véget ért, vagy nincs csatlakozva a gasho-daemon itt: { $name }.
files-session-not-found-unnamed = Ez a munkamenet nem található. Véget ért, vagy ezen a munkaszerveren nincs csatlakozva a gasho-daemon.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminál
files-terminal-end = Shell leállítása
files-terminal-opening = Megnyitás…
files-terminal-reopen = Újranyitás
files-terminal-reconnecting = Újracsatlakozás a Gasho-szerverhez…
files-terminal-exited = A shell leállt.
files-terminal-exited-code = A shell leállt (kilépési kód: { $code }).
files-terminal-exited-error = A terminál leállt: { $error }
files-terminal-not-opened = Nem sikerült megnyitni a terminált.
files-terminal-hub-old = Ez a gasho-hub nem támogatja a terminálokat. Frissítse a gasho-hubot.
files-terminal-not-permitted = { $plugin } nem jogosult terminált nyitni (permissions a gasho-plugin.json fájlban).
files-terminal-server-unknown = Ez a munkaszerver ismeretlen.
files-terminal-daemon-old = Ennek a munkaszervernek a gasho-daemonja túl régi terminál megnyitásához. Frissítse a gasho-daemont.
files-terminal-no-session = Ez a munkamenet nincs a munkaszerveren.
