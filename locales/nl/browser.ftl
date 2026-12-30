# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser openen
browser-close = IntegratedBrowser sluiten
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = IntegratedBrowser openen ({ $agent } heeft de bediening)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Nieuw tabblad
browser-close-tab = Tabblad sluiten
browser-widen = Uitbreiden over het gesprek
browser-put-beside = Terugzetten naast het gesprek
browser-go-forward = Vooruit
browser-stop-loading = Stoppen
browser-more-actions = Meer
browser-address-hint = URL of poortnummer

## The menu

browser-page-width = Paginabreedte
browser-width-of-panel = Paneelbreedte
browser-width-of-tablet = Tablet
browser-width-of-phone = Telefoon
browser-open-in-default = Openen in standaardbrowser
browser-clear-site-data = Cookies en opgeslagen gegevens wissen

## The pages offered

browser-ports = Poorten in gebruik
browser-ports-of = Poorten in gebruik op { $server }
browser-recent-pages = Recente pagina’s

## Why there is no page

browser-starting = Browser openen…
browser-not-opened = Kon de browser niet openen
browser-no-chromium = Chromium is niet geïnstalleerd
browser-needs-chromium = Om de browser te gebruiken, moet Chromium op { $server } worden gedownload.
browser-fetch-chromium = Chromium downloaden
browser-fetching-chromium = Chromium wordt gedownload
browser-unreachable = Kan geen verbinding maken met { $place }
browser-port-unused = Geen enkel programma op { $server } luistert op deze poort.
browser-open-place = { $place } openen
browser-reconnecting = Opnieuw verbinden met de Gasho-server…
browser-server-unknown = Over deze werkserver is niets bekend.
browser-old-daemon = gasho-daemon op deze werkserver is te oud om een browser te openen. Werk gasho-daemon bij.
browser-session-gone = Deze sessie staat niet op de werkserver.

## Errors

browser-only-web = Alleen http- en https-adressen kunnen worden geopend.
browser-address-unreadable = Kan dit adres niet lezen.
browser-address-too-long = Dit adres is te lang.
browser-not-copied = Kopiëren is niet gelukt. { $error }
browser-copied-in-part = De geselecteerde tekst is lang, dus alleen de eerste 100.000 tekens zijn gekopieerd.
browser-paste-too-long = De tekst om te plakken is te lang (maximaal 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Alleen de eerste optie wordt getoond
   *[other] Alleen de eerste { $count } opties worden getoond
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Opmerking toevoegen
browser-comment-end = Stoppen (Esc)
browser-comment-hint = Schrijf een opmerking
browser-comment-post-now = Direct plaatsen
browser-comment-post = Plaatsen
browser-comment-put = Toevoegen
browser-comment-delete = Verwijderen
browser-comment-maybe-sent = Misschien niet verzonden
browser-comments-show = Stapel opmerkingen tonen
browser-comments-hide = Stapel opmerkingen sluiten
browser-comments-post-all = Alle opmerkingen plaatsen
browser-comments-post-all-now = Alles plaatsen
browser-comments-count = { $count ->
    [one] { $count } opmerking
   *[other] { $count } opmerkingen
}
browser-comments-none = Er zijn geen opmerkingen.
browser-comments-not-sent = Kon de opmerkingen niet verzenden
browser-comments-not-sent-why = Kon de opmerkingen niet verzenden. { $why }
browser-session-takes-none = Kan nu niets naar deze sessie verzenden.
browser-comments-answer-first = Beantwoord eerst de vraag of het toestemmingsverzoek en plaats daarna.
browser-comments-too-long = Je kunt maximaal { $max } tekens tegelijk verzenden. Haal opmerkingen weg of maak ze korter.
browser-comment-post-now-not-kept = Kon de instelling “Direct plaatsen” niet opslaan. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Schermafbeelding bij het gesprek voegen
browser-console-attach = Bij het gesprek voegen
browser-console-errors = { $count ->
    [one] Console ({ $count } fout)
   *[other] Console ({ $count } fouten)
}
browser-console-empty = Nog niets te zien.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } heeft de bediening
browser-agent-held = Jij hebt de bediening. { $agent } wacht
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Overnemen
# The button beside browser-agent-held.
browser-agent-give = Teruggeven aan { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = “{ $name }” aanwijzen
browser-cursor-click-of = Op “{ $name }” klikken
browser-cursor-click = Klikken
browser-cursor-type-of = In “{ $name }” typen
browser-cursor-type = Typen
browser-cursor-key-of = Op een toets drukken in “{ $name }”
browser-cursor-key = Op een toets drukken
browser-cursor-scroll-of = “{ $name }” scrollen
browser-cursor-scroll = Scrollen
browser-cursor-navigate-of = “{ $name }” openen
browser-cursor-navigate = Pagina openen
browser-cursor-read-of = “{ $name }” lezen
browser-cursor-read = Pagina lezen
browser-cursor-console-of = Console van “{ $name }” lezen
browser-cursor-console = Console lezen
browser-cursor-screenshot-of = Schermafbeelding maken van “{ $name }”
browser-cursor-screenshot = Schermafbeelding maken

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Toestemming voor browser
browser-ask = { $site } bedienen
# What senju-answer-session says under the pointer.
browser-ask-session-tip = { $site } in de browser openen en bedienen voor de rest van deze sessie

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Cookies en opgeslagen gegevens wissen?
browser-data-note = Je wordt uitgelogd bij de sites die in de browser van “{ $session }” zijn geopend.
browser-data-clear-now = Wissen
browser-data-clearing = Wissen…
browser-data-not-open = De browser is niet geopend.
