# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Otevřít IntegratedBrowser
browser-close = Zavřít IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Nová karta
browser-close-tab = Zavřít kartu
browser-widen = Rozšířit přes konverzaci
browser-put-beside = Vrátit vedle konverzace
browser-go-forward = Vpřed
browser-stop-loading = Zastavit
browser-more-actions = Další
browser-address-hint = URL nebo číslo portu

## The menu

browser-page-width = Šířka stránky
browser-width-of-panel = Šířka panelu
browser-width-of-tablet = Tablet
browser-width-of-phone = Telefon
browser-open-in-default = Otevřít ve výchozím prohlížeči
browser-clear-site-data = Smazat cookies a uložená data

## The pages offered

browser-ports = Používané porty
browser-ports-of = Používané porty na pracovním serveru { $server }
browser-recent-pages = Nedávné stránky

## Why there is no page

browser-starting = Otevírá se prohlížeč…
browser-not-opened = Prohlížeč se nepodařilo otevřít
browser-no-chromium = Chromium není nainstalované
browser-needs-chromium = K použití prohlížeče je potřeba stáhnout Chromium na pracovní server { $server }.
browser-fetch-chromium = Stáhnout Chromium
browser-fetching-chromium = Stahuje se Chromium
browser-unreachable = Nelze se připojit k adrese { $place }
browser-port-unused = Na pracovním serveru { $server } na tomto portu nenaslouchá žádný program.
browser-open-place = Otevřít { $place }
browser-reconnecting = Obnovuje se připojení k serveru Gasho…
browser-server-unknown = O tomto pracovním serveru není nic známo.
browser-old-daemon = gasho-daemon na tomto pracovním serveru je příliš starý a neumí otevřít prohlížeč. Aktualizujte gasho-daemon.
browser-session-gone = Tato relace na pracovním serveru není.

## Errors

browser-only-web = Otevřít lze jen adresy http a https.
browser-address-unreadable = Adresu nelze přečíst.
browser-address-too-long = Adresa je příliš dlouhá.
browser-not-copied = Kopírování se nezdařilo. { $error }
browser-copied-in-part = Vybraný text je dlouhý, proto se zkopírovalo jen prvních 100{ "\u00A0" }000 znaků.
browser-paste-too-long = Vkládaný text je příliš dlouhý (nejvýše 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Zobrazuje se jen první { $count } možnost
    [few] Zobrazují se jen první { $count } možnosti
   *[other] Zobrazuje se jen prvních { $count } možností
}

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Smazat cookies a uložená data?
browser-data-note = Dojde k odhlášení z webů otevřených v prohlížeči relace „{ $session }“.
browser-data-clear-now = Smazat
browser-data-clearing = Maže se…
browser-data-not-open = Prohlížeč není otevřený.
