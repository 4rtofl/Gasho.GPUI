# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Otwórz IntegratedBrowser
browser-close = Zamknij IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Nowa karta
browser-close-tab = Zamknij kartę
browser-widen = Rozszerz na rozmowę
browser-put-beside = Umieść z powrotem obok rozmowy
browser-go-forward = Dalej
browser-stop-loading = Zatrzymaj
browser-more-actions = Więcej
browser-address-hint = URL lub numer portu

## The menu

browser-page-width = Szerokość strony
browser-width-of-panel = Szerokość panelu
browser-width-of-tablet = Tablet
browser-width-of-phone = Telefon
browser-open-in-default = Otwórz w domyślnej przeglądarce
browser-clear-site-data = Wyczyść pliki cookie i zapisane dane

## The pages offered

browser-ports = Używane porty
browser-ports-of = Używane porty na { $server }
browser-recent-pages = Ostatnie strony

## Why there is no page

browser-starting = Otwieranie przeglądarki…
browser-not-opened = Nie udało się otworzyć przeglądarki
browser-no-chromium = Chromium nie jest zainstalowane
browser-needs-chromium = Aby używać przeglądarki, trzeba pobrać Chromium na { $server }.
browser-fetch-chromium = Pobierz Chromium
browser-fetching-chromium = Pobieranie Chromium
browser-unreachable = Nie można połączyć się z { $place }
browser-port-unused = Żaden program na { $server } nie nasłuchuje na tym porcie.
browser-open-place = Otwórz { $place }
browser-reconnecting = Ponowne łączenie z serwerem Gasho…
browser-server-unknown = Brak informacji o tym serwerze roboczym.
browser-old-daemon = gasho-daemon na tym serwerze roboczym jest zbyt stary, aby otworzyć przeglądarkę. Zaktualizuj gasho-daemon.
browser-session-gone = Tej sesji nie ma na serwerze roboczym.

## Errors

browser-only-web = Można otwierać tylko adresy http i https.
browser-address-unreadable = Nie można odczytać tego adresu.
browser-address-too-long = Ten adres jest za długi.
browser-not-copied = Nie udało się skopiować. { $error }
browser-copied-in-part = Zaznaczony tekst jest długi, więc skopiowano tylko pierwsze 100{ "\u00A0" }000 znaków.
browser-paste-too-long = Tekst do wklejenia jest za długi (najwyżej 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Widać tylko pierwszą opcję
    [few] Widać tylko pierwsze { $count } opcje
    [many] Widać tylko pierwsze { $count } opcji
   *[other] Widać tylko pierwsze { $count } opcji
}

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Wyczyścić pliki cookie i zapisane dane?
browser-data-note = Nastąpi wylogowanie ze stron otwartych w przeglądarce sesji „{ $session }”.
browser-data-clear-now = Wyczyść
browser-data-clearing = Czyszczenie…
browser-data-not-open = Przeglądarka nie jest otwarta.
