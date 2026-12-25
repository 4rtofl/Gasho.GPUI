# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Bővítmények
plugins-search = Keresés név vagy funkció alapján
plugins-tab-installed = Telepített
plugins-tab-find = Böngészés
plugins-tab-updates = Frissítések
plugins-none-match = Nincs egyező bővítmény.
plugins-none-to-update = Nincs frissíthető bővítmény.
plugins-none-installed = Még nincs telepített bővítmény.
plugins-no-catalog = Nincs GashoPlugins-katalógus.
plugins-catalog-loading = Katalógus betöltése…
plugins-catalog-empty = A GashoPlugins katalógusában nincs bővítmény.
plugins-catalog-not-loaded = A katalógus még nem töltődött be.
plugins-on-server = A Gasho-szerveren telepített bővítmények.
plugins-catalog-failed = Nem sikerült betölteni a katalógust: { $why }

## Updating them all

plugins-update-all = Összes frissítése ({ $count })
plugins-updating-all = Frissítés ({ $index }/{ $total }): { $name }
plugins-update-all-ask = Frissít { $count } bővítményt?
plugins-update-all-how = A Gasho egyenként tölti le az új verziókat a GashoPlugins adattárból, és lecseréli rájuk a régieket. Mindegyik azonnal működésbe lép a megnyitott képernyőkön és a gasho-daemonban.
plugins-update-all-failed-one = Amelyik bővítmény nem frissíthető, változatlan marad, és a többi folytatódik.
plugins-update-all-leaving = Ha elhagyja ezt a képernyőt, az éppen frissülő bővítmény még elkészül, de az utána következők nem frissülnek.
plugins-confirm-update = Frissítés

## A card and its button

plugins-actions = { $count } művelet
plugins-asks = Amit a Gashótól kér
plugins-runs = Futtatott parancsok
plugins-install = Telepítés
plugins-installing = Telepítés…
plugins-installed = Telepítve
plugins-is-installed = Telepítve
plugins-update = Frissítés
plugins-updating = Frissítés…
plugins-updated = Frissítve

## What a plugin may do, one to a line

plugins-may-input = Üzenetek küldése munkameneteknek
plugins-may-launch = Munkamenetek indítása
plugins-may-remove-session = Munkamenetek törlése
plugins-may-remove-worktree = Worktree-k törlése
plugins-may-notification = Munkamenetek értesítéseinek fogadása
plugins-may-terminal = Terminálok megnyitása
plugins-may-process = Parancsok futtatása
plugins-may-github-read = Olvasás a GitHubról
plugins-may-github-write = Írás a GitHubra
plugins-may-files-read = Adattárak fájljainak olvasása
plugins-may-session-read = Munkamenetek beszélgetéseinek olvasása
plugins-may-session-ask = Kérdések feltevése egy munkamenet másolatában
plugins-permissions = Engedélyek: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Egyik munkaszerveren sem fut.
plugins-old-daemon = Egy munkaszerveren elavult a gasho-daemon.
plugins-not-in-catalog = Nincs a GashoPlugins katalógusában.
plugins-absorbed = Már a Gasho része. Távolítsa el a bővítményt.
plugins-two-themes = Több téma is be van kapcsolva; most ez van használatban: { $theme }. Kapcsolja ki azokat, amelyeket nem használ.
plugins-version-needs-api = { $version } használatához szükséges API: { $api }.
plugins-needs-api = Ezzel a Gashóval nem fut (bővítmény-API { $api } kell).
plugins-disabled = Ki van kapcsolva.
plugins-in-development = Fejlesztés alatt (linkelt mappából)
plugins-web-part = A képernyőkhöz adott része az asztali Gashóban nem fut (böngészőben használható).

## Its detail

plugins-asks-nothing = Nem végez műveletet munkameneteken vagy worktree-ken
plugins-where = Hol fut
plugins-where-everywhere = Az alkalmazásban és minden munkaszerveren
plugins-where-app = Csak az alkalmazásban
plugins-where-hub = Az alkalmazásban és a Gasho-szerveren
plugins-where-hub-and-everywhere = Az alkalmazásban, a Gasho-szerveren és minden munkaszerveren
plugins-where-unknown = Az alkalmazáson kívül is futhat
plugins-open-settings = A bővítmény beállításainak megnyitása
plugins-enabled-at-once = A telepítés után azonnal bekapcsol.
plugins-detail-installing = Telepítés…
plugins-detail-updating = Frissítés…
plugins-detail-changing = Módosítás…
plugins-update-to = Frissítés erre: v{ $version }
plugins-enable = Bekapcsolás
plugins-disable = Kikapcsolás
plugins-remove = Eltávolítás
plugins-remove-link = Eltávolítás (a link törlése)
plugins-disabled-everywhere = Ki van kapcsolva, ezért egyik munkaszerveren sem fut.
plugins-no-working-servers = Még nincs regisztrált munkaszerver.

## How its part on a working server stands

plugins-state-running = Fut
plugins-state-stopped = Indul
plugins-state-off = Kikapcsolva
plugins-state-old = Elavult gasho-daemon
plugins-state-failed = Sikertelen

## Before it is installed

plugins-install-ask = Telepíti ezt: { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = A telepítés után azonnal bekapcsol. A bővítmények ugyanazokkal a jogosultságokkal futnak, mint a Gasho saját képernyői.
plugins-install-servers = A munkaszervereken futó része mindegyik munkaszerveren fut, a később regisztráltakon is.

## Removing it, with 元に戻す

plugins-removed = Eltávolítva: { $name }
plugins-restored = Visszaállítva: { $name }

## Its settings

plugins-setting-shared = Minden eszközön közös
plugins-not-a-number = Adjon meg egy számot.

## Errors

plugins-not-installed-now = Nem sikerült telepíteni.
plugins-not-updated = Nem sikerült frissíteni.
plugins-not-updated-to = Nem sikerült erre frissíteni: { $version }.
plugins-not-removed = Nem sikerült eltávolítani.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = A bővítmény nincs telepítve.
plugins-is-disabled = A bővítmény ki van kapcsolva.
plugins-api-unsupported = A bővítmény-API ezen verziója nem támogatott.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Ennek a bővítménynek nincs az alkalmazásban futó komponense (app).
plugins-part-newer-api = Ez a Gasho legfeljebb { $api } verziójú bővítmény-API-hoz készült alkalmazásrészeket tud futtatni (ennek a bővítménynek { $wanted } kell).
plugins-part-disabled = { $name } ki van kapcsolva.
plugins-part-unavailable = Ezen a gépen nem futtathatók alkalmazásrészek.
plugins-part-not-here = Ezen a képernyőn nem futtathatók a bővítmények alkalmazásrészei.
plugins-part-no-wasmtime = Nem sikerült előkészíteni a wasmtime-ot: { $error }
plugins-part-no-thread = Nem lehet elindítani a bővítmény szálát: { $error }
plugins-part-no-runtime = Nem lehet előkészíteni a bővítmény futtatókörnyezetét: { $error }
plugins-part-stopped = A bővítmény leállt.
plugins-part-panicked = A Gasho leállította a bővítményt, mert hiba történt a futtatása közben.
plugins-part-failed = Hiba történt. A részleteket a Gasho naplójában találja.
plugins-component-not-started = Nem sikerült elindítani a komponenst: { $error }
plugins-component-wrong-shape = A komponens formátuma nem megfelelő: { $error }
plugins-component-too-large = A komponens túl nagy ({ $size } bájt).
plugins-component-unread = Nem sikerült beolvasni a komponenst: { $error }
plugins-call-no-answer = A Gasho-szerver nem válaszolt.
plugins-call-not-sent = Nem sikerült elküldeni a Gasho-szervernek.
plugins-call-bad-json = Az érték nem JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Ez a nézet már nem létezik. Nyissa meg újra.
plugins-view-unknown-part = A Gasho ezen verziója nem tudja megjeleníteni ezt az elemet
plugins-view-bad-tree = A nézet fastruktúrája nem megfelelő.
plugins-view-no-part = A bővítménynek az a része, amely ezt a nézetet megjeleníti, most nem fut.
plugins-view-server-missing = Nem található az ehhez a nézethez tartozó munkaszerver.
plugins-view-server-offline = Ez a nézet nem jeleníthető meg, mert nincs kapcsolat ezzel a munkaszerverrel: { $server }.
plugins-view-unusable = Ez a nézet nem jeleníthető meg, mert { $plugin } nem használható itt: { $server } ({ $why }).
plugins-view-why-old = az ott futó verzió nem tudja megjeleníteni
plugins-view-why-not-there = ott nincs telepítve
plugins-view-too-many = Túl sok bővítménynézet van nyitva. Zárja be a többit.
plugins-view-timed-out = Túl sokáig tartott, ezért a Gasho leállította.
plugins-view-session = Munkamenet: { $id }
