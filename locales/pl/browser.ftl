# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Otwórz IntegratedBrowser
browser-close = Zamknij IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Otwórz IntegratedBrowser (steruje { $agent })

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

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Dodaj komentarz
browser-comment-end = Zakończ (Esc)
browser-comment-hint = Napisz komentarz
browser-comment-post-now = Publikuj od razu
browser-comment-post = Opublikuj
browser-comment-put = Dodaj
browser-comment-delete = Usuń
browser-comment-maybe-sent = Być może nie wysłano
browser-comments-show = Pokaż listę komentarzy
browser-comments-hide = Zamknij listę komentarzy
browser-comments-post-all = Opublikuj wszystkie komentarze
browser-comments-post-all-now = Opublikuj wszystkie
browser-comments-count = { $count ->
    [one] { $count } komentarz
    [few] { $count } komentarze
    [many] { $count } komentarzy
   *[other] { $count } komentarzy
}
browser-comments-none = Nie ma komentarzy.
browser-comments-not-sent = Nie udało się wysłać komentarzy
browser-comments-not-sent-why = Nie udało się wysłać komentarzy. { $why }
browser-session-takes-none = Teraz nie można nic wysłać do tej sesji.
browser-comments-answer-first = Najpierw odpowiedz na pytanie lub prośbę o zgodę, a potem opublikuj.
browser-comments-too-long = Jednorazowo można wysłać do { $max } znaków. Usuń część komentarzy lub je skróć.
browser-comment-post-now-not-kept = Nie udało się zapisać ustawienia „Publikuj od razu”. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Dołącz zrzut ekranu do rozmowy
browser-console-attach = Dołącz do rozmowy
browser-console-errors = { $count ->
    [one] Konsola ({ $count } błąd)
    [few] Konsola ({ $count } błędy)
    [many] Konsola ({ $count } błędów)
   *[other] Konsola ({ $count } błędów)
}
browser-console-empty = Jeszcze nic tu nie ma.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = Steruje { $agent }
browser-agent-held = Sterujesz Ty. { $agent } czeka
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Przejmij sterowanie
# The button beside browser-agent-held.
browser-agent-give = Oddaj sterowanie: { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Wskazanie „{ $name }”
browser-cursor-click-of = Kliknięcie „{ $name }”
browser-cursor-click = Kliknięcie
browser-cursor-type-of = Pisanie w „{ $name }”
browser-cursor-type = Pisanie
browser-cursor-key-of = Naciśnięcie klawisza w „{ $name }”
browser-cursor-key = Naciśnięcie klawisza
browser-cursor-scroll-of = Przewijanie „{ $name }”
browser-cursor-scroll = Przewijanie
browser-cursor-navigate-of = Otwarcie „{ $name }”
browser-cursor-navigate = Otwarcie strony
browser-cursor-read-of = Odczyt „{ $name }”
browser-cursor-read = Odczyt strony
browser-cursor-console-of = Odczyt konsoli: „{ $name }”
browser-cursor-console = Odczyt konsoli
browser-cursor-screenshot-of = Zrzut ekranu: „{ $name }”
browser-cursor-screenshot = Zrzut ekranu

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Dostęp do przeglądarki
browser-ask = Sterowanie { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Otwieranie { $site } w przeglądarce i sterowanie do końca tej sesji

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Wyczyścić pliki cookie i zapisane dane?
browser-data-note = Nastąpi wylogowanie ze stron otwartych w przeglądarce sesji „{ $session }”.
browser-data-clear-now = Wyczyść
browser-data-clearing = Czyszczenie…
browser-data-not-open = Przeglądarka nie jest otwarta.
