# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = A használatához frissítse a gasho-daemont legalább a 0.9.0-s verzióra itt: { $name }.
dialogs-working-server = Munkaszerver
dialogs-sessions = { $count } munkamenet
dialogs-rename-run = Átnevezés
dialogs-renaming = Átnevezés…
dialogs-not-renamed = Nem sikerült átnevezni
dialogs-not-deleted = Nem sikerült törölni
dialogs-not-removed = „{ $name }”: { $error }
dialogs-session-gone = Nem található a munkamenet

## Registering repositories

dialogs-repos-title = Adattárak kezelése
dialogs-repos-note = A hozzáadott adattárak worktree-i akkor is megjelennek az oldalsávon, ha nincs bennük beszélgetés a Gashóban. Minden munkaszervernek saját adattárai vannak.
dialogs-repos-no-server = Nincs munkaszerver.
dialogs-repos-old = Ennek a munkaszervernek a gasho-daemonja túl régi adattárak hozzáadásához. Frissítse a gasho-daemont.
dialogs-repos-offline = A hozzáadott adattárak a csatlakozás után jelennek meg itt.
dialogs-repos-none = Nincs hozzáadott adattár.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Eltávolítás
dialogs-repos-unregistering = Eltávolítás…
dialogs-repos-not-unregistered = Nem sikerült eltávolítani.
dialogs-repos-offered = Hozzáadható adattárak
dialogs-repos-search = Szűrés az adattár neve vagy útvonala alapján
dialogs-repos-no-match = Nincs egyező adattár.
dialogs-repos-offers-old = Ennek a munkaszervernek a gasho-daemonja túl régi ahhoz, hogy adattárakat ajánljon. A javaslatokhoz frissítse a gasho-daemont.
dialogs-repos-none-trusted = A Claude Code által megbízhatónak tartott mappákban nincs Git-adattár.
dialogs-repos-all-registered = A Claude Code által megbízhatónak tartott mappák minden adattára hozzá van adva.
dialogs-repos-other-folder = A listán nem szereplő mappa hozzáadása (worktree vagy worktree-ket tartalmazó mappa esetén a hozzájuk tartozó adattárat adja hozzá)
dialogs-repos-register = Hozzáadás
dialogs-repos-not-absolute = Adja meg a mappa abszolút útvonalát.
dialogs-repos-registered = Hozzáadva: { $path }
dialogs-repos-not-registered = Nem sikerült hozzáadni.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Eltávolítja ezt az adattárat?
dialogs-repo-unregister-does = { $name } kikerül a hozzáadott adattárak közül itt: { $server }. A mappái és a fájljai nem törlődnek.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree-ben munkamenet van ({ $sessions }), ezért ez továbbra is a listán marad.
   *[other] { $count } worktree-ben munkamenet van ({ $sessions }), ezért ezek továbbra is a listán maradnak.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree-ben nincs munkamenet, ezért ez lekerül a listáról.
   *[other] { $count } worktree-ben nincs munkamenet, ezért ezek lekerülnek a listáról.
}
dialogs-repo-unregister-run = Eltávolítás
dialogs-repo-unregister-running = Eltávolítás…
dialogs-repo-unregister-failed = Nem sikerült eltávolítani az adattárat.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Az oldalsáv minden eszközön ezt a nevet mutatja az ág helyett. Ha törli a nevet, ismét az ág látszik.
dialogs-worktree-name-clear = Név törlése
dialogs-worktree-names-title = { $count } worktree átnevezése
dialogs-worktree-names-note = A keresett szöveget mindenhol lecseréli a jelenlegi nevekben (ha nincs név, az ág nevében).
dialogs-worktree-names-search = Keresendő
dialogs-worktree-names-replace = Csere erre
dialogs-worktree-names-cleared = { $branch } (név törölve)
dialogs-worktree-names-unchanged = Nincs változás
dialogs-worktree-names-run = Átnevezés ({ $count })

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Törli ezt a worktree-t?
dialogs-worktree-remove-does = Törli a lemezen lévő fájlokat (git worktree remove).
dialogs-worktree-remove-ends = Befejezi a benne lévő { $count } munkamenetet, és törli a lemezen lévő fájlokat (git worktree remove).
dialogs-worktree-remove-ends-claude = Kilép a Claude Code-ból a benne lévő { $count } munkamenetben, és törli a lemezen lévő fájlokat (git worktree remove).
dialogs-worktree-remove-stops = { " " }A még dolgozó munkamenetek munkája félbeszakad.
dialogs-worktree-remove-kept = A beszélgetések megmaradnak itt: { $server }.
dialogs-worktree-remove-branch = A helyi ág törlése is: { $branch }
dialogs-worktree-remove-forced = Módosítások elvetése és törlés
dialogs-worktree-no-branch = (nincs)
dialogs-changes-uncommitted = { $count } nem commitolt módosítás
dialogs-changes-unpushed = { $count } nem pusholt commit
dialogs-worktree-kept = Nem lett törölve, mert ez van benne: { $changes }. A törléssel ezek elvesznének.
dialogs-worktree-removing = Törlés folyamatban.
dialogs-worktree-server-gone = A munkaszervere már nincs a listán.
dialogs-bulk-remove-title = Töröl { $count } worktree-t?
dialogs-bulk-remove-kept = A beszélgetések megmaradnak a saját munkaszerverükön.
dialogs-bulk-remove-left-out = Nem törlendő worktree-k
dialogs-bulk-remove-branches = A helyi ágaik törlése is
dialogs-bulk-remove-has = Ez van benne: { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree nem lett törölve, mert nem commitolt módosítás vagy nem pusholt commit van benne. A törléssel ezek elvesznének.
   *[other] { $count } worktree nem lett törölve, mert nem commitolt módosítás vagy nem pusholt commit van bennük. A törléssel ezek elvesznének.
}
dialogs-bulk-remove-done = Törölve
dialogs-bulk-remove-run = { $count } worktree törlése
dialogs-bulk-remove-running = Törlés… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Áthelyezi ennek a worktree-nek a beszélgetéseit a Gashóba?
dialogs-end-outside-note = Kilép a Claude Code-ból ezekben a Gashón kívül (az Orcában vagy terminálban) megnyitott beszélgetésekben.
dialogs-end-outside-working = Kilép a Claude Code-ból ezekben a Gashón kívül (az Orcában vagy terminálban) megnyitott beszélgetésekben. A még dolgozó beszélgetések munkája félbeszakad.
dialogs-end-outside-kept = A beszélgetések megmaradnak itt: { $server }. Amelyiket folytatni szeretné, azt a lapoktól balra lévő korábbi beszélgetések közül nyithatja meg újra a Gashóban.
dialogs-end-outside-run = Kilépés a Claude Code-ból
dialogs-end-outside-running = Kilépés…
dialogs-end-outside-failed = Nem sikerült kilépni a Claude Code-ból
dialogs-end-outside-changed = A beszélgetések vagy a munkájuk állapota megváltozott. Ellenőrizze a listát, majd kattintson újra a „Kilépés a Claude Code-ból” gombra.
dialogs-end-outside-none-left = Nincs több befejezhető munkamenet a Gashón kívül.
dialogs-end-outside-no-server = Nem található a munkaszerver.
dialogs-end-outside-offline = A munkaszerver offline.
dialogs-end-outside-old = Ez a munkaszerver nem tudja befejezni a Gashón kívüli munkameneteket.

## Forking a session

dialogs-fork-title = Elágaztatás
dialogs-fork-note = Új munkamenetet indít ugyanabban a mappában az eddigi beszélgetéssel. Az eredeti munkamenet továbbra is használható.
dialogs-fork-name = Az új munkamenet neve (a hivatalos alkalmazásban is ez látszik)
dialogs-fork-name-codex = Az új munkamenet neve (a Codexben is ez látszik)
dialogs-fork-name-of = { $name } (elágazás)
dialogs-fork-name-empty = Adjon meg egy nevet.
dialogs-fork-name-long = A név legfeljebb 60 karakter lehet.
dialogs-fork-name-control = A névben nem lehet sortörés vagy vezérlőkarakter.
dialogs-fork-account-own = { $name } (mint az eredeti munkamenetben)
dialogs-fork-run = Elágaztatás
dialogs-fork-running = Indítás…
dialogs-fork-failed = Nem sikerült elágaztatni a munkamenetet.
dialogs-fork-opened = Az elágazás megnyílt.

## Renaming a session

dialogs-session-rename-claude = A nevet a Gashóban és a hivatalos alkalmazásban módosítja. A Claude Code a /rename paranccsal kapja meg (ha dolgozik, a munka végeztével).
dialogs-session-rename-codex = A nevet a Gashóban és a Codexben módosítja.
dialogs-session-rename-antigravity = A nevet a Gashóban módosítja. A beszélgetés címe az Antigravityben változatlan marad.
dialogs-session-rename-qwen = A nevet a Gashóban módosítja. A beszélgetés címe a Qwen Code-ban változatlan marad.
dialogs-session-renamed = A név módosult.
dialogs-session-not-renamed = Nem sikerült módosítani a nevet.

## Deleting a session

dialogs-session-remove-title = Törli ezt a munkamenetet?
dialogs-session-remove-does = Eltávolítja a Gasho listájáról: „{ $name }”.
dialogs-session-remove-does-claude = Kilép a Claude Code-ból ebben a munkamenetben: „{ $name }”, és eltávolítja a Gasho listájáról.
dialogs-session-remove-stops = { " " }A munkája félbeszakad.
dialogs-session-remove-unsent = { " " }{ $count } küldésre váró üzenet nem megy el.
dialogs-session-remove-kept = A beszélgetés megmarad itt: { $server }. A lapoktól balra lévő korábbi beszélgetések közül nyithatja meg újra.
dialogs-session-remove-kept-terminal = A beszélgetés megmarad itt: { $server }. Terminálban ezzel nyithatja meg újra: { $command }.
dialogs-session-remove-kept-codex = A beszélgetés megmarad a Codexben. A codex resume paranccsal nyithatja meg itt: { $server }.
dialogs-session-remove-kept-agent = A beszélgetés megmarad itt: { $agent } ({ $server }). A lapoktól balra lévő korábbi beszélgetések közül nyithatja meg újra (az elküldött képek nélkül).

## The menus a right click opens

dialogs-menu-rename = Átnevezés…
dialogs-menu-delete = Törlés…
dialogs-menu-unregister = Eltávolítás…
dialogs-menu-unregister-named = { $name } eltávolítása…
dialogs-menu-worktrees = { $count } kijelölt worktree
dialogs-menu-worktrees-kept = A kijelölt worktree-k egyike sem törölhető.
dialogs-menu-fork = Elágaztatás…
dialogs-menu-pin = Lap rögzítése
dialogs-menu-unpin = Rögzítés feloldása
dialogs-menu-account-add = Hozzáadás ide: { $server }
dialogs-menu-account-add-old = Használatához frissítse a gasho-daemont
dialogs-menu-account-default = Legyen alap ehhez: { $provider }
dialogs-menu-account-cvp = CVP bekapcsolva
dialogs-menu-account-cvp-note = „CVP” megjelenítése a modell neve mellett az Opus-, Sonnet- és Mythos-munkamenetekben
dialogs-menu-account-remove = Eltávolítás…
dialogs-menu-account-logout = Kijelentkezés…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Megerősítés
dialogs-plugin-button-yes = Folytatás
