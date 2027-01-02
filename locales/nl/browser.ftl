# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser openen
browser-close = IntegratedBrowser sluiten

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

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Cookies en opgeslagen gegevens wissen?
browser-data-note = Je wordt uitgelogd bij de sites die in de browser van “{ $session }” zijn geopend.
browser-data-clear-now = Wissen
browser-data-clearing = Wissen…
browser-data-not-open = De browser is niet geopend.
