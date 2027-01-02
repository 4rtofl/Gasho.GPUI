# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Deschide IntegratedBrowser
browser-close = Închide IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Filă nouă
browser-close-tab = Închide fila
browser-widen = Extinde peste conversație
browser-put-beside = Pune la loc lângă conversație
browser-go-forward = Înainte
browser-stop-loading = Oprește
browser-more-actions = Mai multe
browser-address-hint = URL sau număr de port

## The menu

browser-page-width = Lățimea paginii
browser-width-of-panel = Lățimea panoului
browser-width-of-tablet = Tabletă
browser-width-of-phone = Telefon
browser-open-in-default = Deschide în browserul implicit
browser-clear-site-data = Șterge cookie-urile și datele salvate

## The pages offered

browser-ports = Porturi folosite
browser-ports-of = Porturi folosite pe { $server }
browser-recent-pages = Pagini recente

## Why there is no page

browser-starting = Se deschide browserul…
browser-not-opened = Nu s-a putut deschide browserul
browser-no-chromium = Chromium nu este instalat
browser-needs-chromium = Pentru a folosi browserul, trebuie descărcat Chromium pe { $server }.
browser-fetch-chromium = Descarcă Chromium
browser-fetching-chromium = Se descarcă Chromium
browser-unreachable = Nu se poate realiza conexiunea la { $place }
browser-port-unused = Niciun program de pe { $server } nu ascultă pe acest port.
browser-open-place = Deschide { $place }
browser-reconnecting = Se reface conexiunea la serverul Gasho…
browser-server-unknown = Nu există informații despre acest server de lucru.
browser-old-daemon = gasho-daemon de pe acest server de lucru este prea vechi pentru a deschide un browser. Actualizați gasho-daemon.
browser-session-gone = Această sesiune nu este pe serverul de lucru.

## Errors

browser-only-web = Se pot deschide doar adrese http și https.
browser-address-unreadable = Adresa nu se poate citi.
browser-address-too-long = Adresa este prea lungă.
browser-not-copied = Nu s-a putut copia. { $error }
browser-copied-in-part = Textul selectat este lung, așa că s-au copiat doar primele 100.000 de caractere.
browser-paste-too-long = Textul de lipit este prea lung (cel mult 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Se afișează doar prima opțiune
    [few] Se afișează doar primele { $count } opțiuni
   *[other] Se afișează doar primele { $count } de opțiuni
}

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Ștergeți cookie-urile și datele salvate?
browser-data-note = Veți fi deconectat de pe site-urile deschise în browserul sesiunii „{ $session }”.
browser-data-clear-now = Șterge
browser-data-clearing = Se șterg…
browser-data-not-open = Browserul nu este deschis.
