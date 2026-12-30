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

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Adaugă comentariu
browser-comment-end = Termină (Esc)
browser-comment-hint = Scrieți un comentariu
browser-comment-post-now = Publică imediat
browser-comment-post = Publică
browser-comment-put = Adaugă
browser-comment-delete = Șterge
browser-comment-maybe-sent = Poate că nu s-a trimis
browser-comments-show = Afișează lista de comentarii
browser-comments-hide = Închide lista de comentarii
browser-comments-post-all = Publică toate comentariile
browser-comments-post-all-now = Publică tot
browser-comments-count = { $count ->
    [one] { $count } comentariu
    [few] { $count } comentarii
   *[other] { $count } de comentarii
}
browser-comments-none = Nu există comentarii.
browser-comments-not-sent = Nu s-au putut trimite comentariile
browser-comments-not-sent-why = Nu s-au putut trimite comentariile. { $why }
browser-session-takes-none = În această sesiune nu se poate trimite nimic acum.
browser-comments-answer-first = Răspundeți mai întâi la întrebare sau la cererea de permisiune, apoi publicați.
browser-comments-too-long = Se pot trimite cel mult { $max } de caractere odată. Eliminați din comentarii sau scurtați-le.
browser-comment-post-now-not-kept = Nu s-a putut salva setarea „Publică imediat”. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Atașează o captură de ecran la conversație
browser-console-attach = Atașează la conversație
browser-console-errors = { $count ->
    [one] Consolă ({ $count } eroare)
    [few] Consolă ({ $count } erori)
   *[other] Consolă ({ $count } de erori)
}
browser-console-empty = Încă nu este nimic aici.

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Ștergeți cookie-urile și datele salvate?
browser-data-note = Veți fi deconectat de pe site-urile deschise în browserul sesiunii „{ $session }”.
browser-data-clear-now = Șterge
browser-data-clearing = Se șterg…
browser-data-not-open = Browserul nu este deschis.
