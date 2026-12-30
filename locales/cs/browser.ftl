# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Otevřít IntegratedBrowser
browser-close = Zavřít IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Otevřít IntegratedBrowser (ovládá ho { $agent })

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

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Přidat komentář
browser-comment-end = Ukončit (Esc)
browser-comment-hint = Napište komentář
browser-comment-post-now = Zveřejnit hned
browser-comment-post = Zveřejnit
browser-comment-put = Přidat
browser-comment-delete = Smazat
browser-comment-maybe-sent = Možná se neodeslalo
browser-comments-show = Zobrazit seznam komentářů
browser-comments-hide = Zavřít seznam komentářů
browser-comments-post-all = Zveřejnit všechny komentáře
browser-comments-post-all-now = Zveřejnit vše
browser-comments-count = { $count ->
    [one] { $count } komentář
    [few] { $count } komentáře
   *[other] { $count } komentářů
}
browser-comments-none = Nejsou tu žádné komentáře.
browser-comments-not-sent = Komentáře se nepodařilo odeslat
browser-comments-not-sent-why = Komentáře se nepodařilo odeslat. { $why }
browser-session-takes-none = Do této relace teď nelze nic odeslat.
browser-comments-answer-first = Nejprve odpovězte na otázku nebo žádost o povolení, potom komentáře zveřejněte.
browser-comments-too-long = Najednou lze odeslat nejvýše { $max } znaků. Uberte komentáře nebo je zkraťte.
browser-comment-post-now-not-kept = Nastavení „Zveřejnit hned“ se nepodařilo uložit. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Přiložit snímek stránky ke konverzaci
browser-console-attach = Přiložit ke konverzaci
browser-console-errors = { $count ->
    [one] Konzole ({ $count } chyba)
    [few] Konzole ({ $count } chyby)
   *[other] Konzole ({ $count } chyb)
}
browser-console-empty = Zatím tu nic není.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = Ovládá { $agent }
browser-agent-held = Ovládáte vy. { $agent } čeká
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Převzít ovládání
# The button beside browser-agent-held.
browser-agent-give = Vrátit ovládání: { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Ukázat na „{ $name }“
browser-cursor-click-of = Kliknout na „{ $name }“
browser-cursor-click = Kliknout
browser-cursor-type-of = Psát do „{ $name }“
browser-cursor-type = Psát
browser-cursor-key-of = Stisknout klávesu v „{ $name }“
browser-cursor-key = Stisknout klávesu
browser-cursor-scroll-of = Posunout „{ $name }“
browser-cursor-scroll = Posunout
browser-cursor-navigate-of = Otevřít „{ $name }“
browser-cursor-navigate = Otevřít stránku
browser-cursor-read-of = Přečíst „{ $name }“
browser-cursor-read = Přečíst stránku
browser-cursor-console-of = Přečíst konzoli: „{ $name }“
browser-cursor-console = Přečíst konzoli
browser-cursor-screenshot-of = Pořídit snímek: „{ $name }“
browser-cursor-screenshot = Pořídit snímek obrazovky

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Povolení k prohlížeči
browser-ask = Ovládat { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Otevřít a ovládat { $site } v prohlížeči po zbytek této relace

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Smazat cookies a uložená data?
browser-data-note = Dojde k odhlášení z webů otevřených v prohlížeči relace „{ $session }“.
browser-data-clear-now = Smazat
browser-data-clearing = Maže se…
browser-data-not-open = Prohlížeč není otevřený.
