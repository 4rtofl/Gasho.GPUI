# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser megnyitása
browser-close = IntegratedBrowser bezárása
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = IntegratedBrowser megnyitása ({ $agent } vezérel)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Új lap
browser-close-tab = Lap bezárása
browser-widen = Kiterjesztés a beszélgetés fölé
browser-put-beside = Vissza a beszélgetés mellé
browser-go-forward = Előre
browser-stop-loading = Leállítás
browser-more-actions = Továbbiak
browser-address-hint = URL vagy portszám

## The menu

browser-page-width = Oldalszélesség
browser-width-of-panel = Panel szélessége
browser-width-of-tablet = Táblagép
browser-width-of-phone = Telefon
browser-open-in-default = Megnyitás az alapértelmezett böngészőben
browser-clear-site-data = Cookie-k és mentett adatok törlése

## The pages offered

browser-ports = Használt portok
browser-ports-of = Használt portok itt: { $server }
browser-recent-pages = Legutóbbi oldalak

## Why there is no page

browser-starting = Böngésző megnyitása…
browser-not-opened = Nem sikerült megnyitni a böngészőt
browser-no-chromium = Nincs telepítve a Chromium
browser-needs-chromium = A böngésző használatához le kell tölteni a Chromiumot ide: { $server }.
browser-fetch-chromium = Chromium letöltése
browser-fetching-chromium = Chromium letöltése folyamatban
browser-unreachable = Nem lehet csatlakozni ide: { $place }
browser-port-unused = { $server }: egyetlen program sem figyel ezen a porton.
browser-open-place = Megnyitás: { $place }
browser-reconnecting = Újracsatlakozás a Gasho-szerverhez…
browser-server-unknown = Erről a munkaszerverről nincs információ.
browser-old-daemon = Ezen a munkaszerveren a gasho-daemon túl régi a böngésző megnyitásához. Frissítse a gasho-daemont.
browser-session-gone = Ez a munkamenet nincs a munkaszerveren.

## Errors

browser-only-web = Csak http- és https-címek nyithatók meg.
browser-address-unreadable = A cím nem olvasható.
browser-address-too-long = Túl hosszú a cím.
browser-not-copied = Nem sikerült másolni. { $error }
browser-copied-in-part = A kijelölt szöveg hosszú, ezért csak az első 100{ "\u00A0" }000 karakter lett kimásolva.
browser-paste-too-long = Túl hosszú a beillesztendő szöveg (legfeljebb 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = Csak az első { $count } lehetőség látható

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Megjegyzés hozzáadása
browser-comment-end = Befejezés (Esc)
browser-comment-hint = Megjegyzés írása
browser-comment-post-now = Azonnali közzététel
browser-comment-post = Közzététel
browser-comment-put = Hozzáadás
browser-comment-delete = Törlés
browser-comment-maybe-sent = Lehet, hogy nem lett elküldve
browser-comments-show = Megjegyzéslista megjelenítése
browser-comments-hide = Megjegyzéslista bezárása
browser-comments-post-all = Összes megjegyzés közzététele
browser-comments-post-all-now = Összes közzététele
browser-comments-count = { $count } megjegyzés
browser-comments-none = Nincsenek megjegyzések.
browser-comments-not-sent = Nem sikerült elküldeni a megjegyzéseket
browser-comments-not-sent-why = Nem sikerült elküldeni a megjegyzéseket. { $why }
browser-session-takes-none = Ebbe a munkamenetbe most nem lehet küldeni.
browser-comments-answer-first = Előbb válaszoljon a kérdésre vagy az engedélykérésre, utána tegye közzé.
browser-comments-too-long = Egyszerre legfeljebb { $max } karakter küldhető el. Töröljön megjegyzéseket, vagy rövidítse le őket.
browser-comment-post-now-not-kept = Nem sikerült menteni az „Azonnali közzététel” beállítást. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Képernyőkép csatolása a beszélgetéshez
browser-console-attach = Csatolás a beszélgetéshez
browser-console-errors = Konzol ({ $count } hiba)
browser-console-empty = Még nincs itt semmi.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } vezérel
browser-agent-held = Most Ön vezérel. { $agent } várakozik
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Vezérlés átvétele
# The button beside browser-agent-held.
browser-agent-give = Visszaadás neki: { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Rámutatás: „{ $name }”
browser-cursor-click-of = Kattintás ide: „{ $name }”
browser-cursor-click = Kattintás
browser-cursor-type-of = Gépelés ide: „{ $name }”
browser-cursor-type = Gépelés
browser-cursor-key-of = Billentyű lenyomása itt: „{ $name }”
browser-cursor-key = Billentyű lenyomása
browser-cursor-scroll-of = Görgetés itt: „{ $name }”
browser-cursor-scroll = Görgetés
browser-cursor-navigate-of = Megnyitás: „{ $name }”
browser-cursor-navigate = Oldal megnyitása
browser-cursor-read-of = Olvasás: „{ $name }”
browser-cursor-read = Oldal olvasása
browser-cursor-console-of = Konzol olvasása itt: „{ $name }”
browser-cursor-console = Konzol olvasása
browser-cursor-screenshot-of = Képernyőkép erről: „{ $name }”
browser-cursor-screenshot = Képernyőkép készítése

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Böngészőengedély
browser-ask = Vezérlés: { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Megnyitás és vezérlés a böngészőben a munkamenet végéig: { $site }

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Törli a cookie-kat és a mentett adatokat?
browser-data-note = Ki lesz jelentkeztetve azokról a webhelyekről, amelyeket a(z) „{ $session }” munkamenet böngészőjében nyitott meg.
browser-data-clear-now = Törlés
browser-data-clearing = Törlés…
browser-data-not-open = A böngésző nincs megnyitva.
