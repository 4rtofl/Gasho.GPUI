# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Urządzenia
devices-machines = Serwery robocze
devices-browsers = Przeglądarki
devices-add-machine = Zarejestruj serwer roboczy
devices-add-browser = Zarejestruj przeglądarkę
devices-shown-once-connected = Pojawi się po połączeniu z serwerem Gasho.
devices-no-machines = Nie ma jeszcze serwerów roboczych
devices-no-senju = Nie ma jeszcze Senju

## The sentence at the top, and what it offers

devices-see-changes = Zobacz zmiany
devices-update-all = Zaktualizuj wszystko ({ $count })
devices-updating-all = Aktualizowanie ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Aktualizowanie do { $version }
devices-lost-machine = Nie można połączyć się z { $name }
devices-lost-machine-latin = Nie można połączyć się z { $name }
devices-lost-machine-since = Ponowne uruchomienie było ponad 2 minuty temu
devices-lost-hub = Nie można połączyć się z serwerem Gasho
devices-lost-hub-since = Ponowne uruchomienie było ponad 2 minuty temu
devices-offline = Brak połączenia z serwerem Gasho
devices-offline-note = Bieżący stan pojawi się po ponownym połączeniu
devices-some-not-updated = Nie wszystko udało się zaktualizować
devices-some-not-updated-to = Nie wszystko udało się zaktualizować do { $version }
devices-still-previous = { $count ->
    [one] { $count } nadal ma poprzednią wersję
    [few] { $count } nadal mają poprzednią wersję
    [many] { $count } nadal ma poprzednią wersję
   *[other] { $count } nadal ma poprzednią wersję
}
devices-not-logged-in = Nie zalogowano do { $agent }
devices-not-logged-in-note = Nie można używać { $agent } na { $machine }
devices-db-failing = Serwer Gasho nie może zapisywać w bazie danych
devices-db-failing-note = Zdarzenia, powiadomienia i działania nie są w tym czasie rejestrowane
devices-checking = Sprawdzanie najnowszych wersji
devices-update-out = Dostępna jest wersja { $version }
devices-can-update = Można zaktualizować: { $names }
devices-update-by-command = Zaktualizuj poleceniem na samej maszynie: { $names }
devices-machine-count = { $count ->
    [one] { $count } serwer roboczy
    [few] { $count } serwery robocze
    [many] { $count } serwerów roboczych
   *[other] { $count } serwerów roboczych
}
devices-updated-to = Zaktualizowano do { $version }
devices-does-not-check = Ten serwer Gasho nie sprawdza najnowszych wersji
devices-check-failed = Nie udało się sprawdzić najnowszych wersji
devices-latest-unknown = Najnowsze wersje nie są jeszcze znane
devices-all-latest = Wszystko jest aktualne
devices-checked = Sprawdzono { $ago }
devices-check-now = Sprawdź teraz

## The steps of an update

devices-step-install = Instalowanie nowej wersji
devices-step-check = Sprawdzanie, czy może się uruchomić
devices-step-wait = Oczekiwanie na wysłanie promptów z kolejki
devices-step-restart = Przełączanie i ponowne uruchamianie
devices-step-trial = Testowanie nowej wersji
devices-step-unknown = W toku
devices-hub-step-check = Sprawdzanie, czy może się uruchomić i otworzyć bazę danych
devices-hub-step-drain = Oczekiwanie na zakończenie trwających poleceń
devices-hub-step-restart = Przełączanie i ponowne uruchamianie
devices-hub-step-trial = Testowanie nowej wersji (około 1 minuty; jeśli się nie uruchomi, automatycznie wróci poprzednia)
devices-trial = Testowanie nowej wersji (jeśli się nie uruchomi, automatycznie wróci poprzednia)
devices-trial-for = Testowanie nowej wersji (około { $length }; jeśli się nie uruchomi, automatycznie wróci poprzednia)
devices-minutes = { $count ->
    [one] { $count } minuty
    [few] { $count } minut
    [many] { $count } minut
   *[other] { $count } minut
}
devices-seconds = { $count ->
    [one] { $count } sekundy
    [few] { $count } sekund
    [many] { $count } sekund
   *[other] { $count } sekund
}

## The cards

devices-hub-version-unknown = gasho-hub · wersja nieznana
devices-version-unknown = wersja nieznana
devices-not-connected-yet = Jeszcze nie połączono
devices-this-device = To urządzenie
devices-last-seen = Ostatnie połączenie
devices-queued = W kolejce

## What a card says when something is to be done about it

devices-lost-machine-note = Ponowne uruchomienie było ponad 2 minuty temu, a nadal nie można się połączyć. Sprawdź dziennik serwera roboczego.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Ponowne uruchomienie było ponad 2 minuty temu, a nadal nie można się połączyć. Sprawdź dziennik na maszynie serwera Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Tej wersji nie można zaktualizować z Gasho. Zaktualizuj ją raz tym poleceniem, a następne aktualizacje będą możliwe z Gasho.
devices-machine-install-to = Tej wersji nie można zaktualizować do { $version } z Gasho. Zaktualizuj ją raz tym poleceniem, a następne aktualizacje będą możliwe z Gasho.
devices-hub-install = Tej wersji nie można zaktualizować z Gasho. Uruchom raz to polecenie, a następne aktualizacje będą możliwe z Gasho.
devices-cannot-update = Nie można zaktualizować z Gasho.
devices-update-failed = Nie udało się zaktualizować do { $version } ({ $ago }). Nic nie zostało zmienione.
devices-rolled-back = Wersja { $from } się nie uruchomiła, więc automatycznie przywrócono { $to } ({ $ago }).
devices-db-failed = Nie można zapisywać w bazie danych (hub.db). Trwa to { $elapsed } (ostatni błąd: { $ago }). Ekrany nadal się odświeżają i działają, ale zdarzenia, powiadomienia i działania nie są w tym czasie rejestrowane. Na maszynie serwera Gasho sprawdź wolne miejsce na dysku oraz to, czy można zapisywać w hub.db.
devices-codex-old = Starsza niż { $version }, wersja sprawdzona z Gasho
devices-agy-missing = Nie można znaleźć agy (umieść go w PATH lub wskaż w GASHO_AGY_BIN)
devices-agy-needs-hub = Aby z niego korzystać, zaktualizuj serwer Gasho do wersji { $version } lub nowszej

## The menu of a card

devices-menu-update = Zaktualizuj do { $version }
devices-menu-revert = Przywróć { $version }
devices-unregister = Wyrejestruj

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Zaktualizować gasho-daemon na „{ $name }” do { $version }?
devices-revert-machine-title = Przywrócić wersję { $version } gasho-daemon na „{ $name }”?
devices-update-hub-title = Zaktualizować serwer Gasho do { $version }?
devices-revert-hub-title = Przywrócić wersję { $version } serwera Gasho?
devices-update-all-title = { $count ->
    [one] Zaktualizować { $count } element?
    [few] Zaktualizować { $count } elementy?
    [many] Zaktualizować { $count } elementów?
   *[other] Zaktualizować { $count } elementów?
}
devices-update-all-title-to = { $count ->
    [one] Zaktualizować { $count } element do { $version }?
    [few] Zaktualizować { $count } elementy do { $version }?
    [many] Zaktualizować { $count } elementów do { $version }?
   *[other] Zaktualizować { $count } elementów do { $version }?
}
devices-update-run = Zaktualizuj
devices-revert-run = Przywróć
devices-update-starting = Rozpoczynanie…
devices-changes-since = Zobacz w GitHub zmiany od wersji { $version }
devices-changes-tip = Zobacz zmiany w GitHub
devices-machine-switches = Przełącza na zainstalowaną już wersję { $version } i ponownie uruchamia gasho-daemon.
devices-machine-installs = Instaluje { $version }, sprawdza, czy może się uruchomić, a potem przełącza na tę wersję i ponownie uruchamia gasho-daemon. Jeśli to się nie uda, nic się nie zmieni.
devices-machine-restart = Sesje działają dalej. Podczas ponownego uruchamiania (około 10 sekund) Gasho nie otrzymuje danych z tego serwera roboczego.
devices-machine-goes-back = Jeśli nowa wersja nie uruchomi się prawidłowo (zatrzyma się w ciągu { $length }), automatycznie wróci poprzednia.
devices-inputs-wait = { $count ->
    [one] { $count } prompt czeka na wysłanie. Przełączenie nastąpi po jego wysłaniu. Jeśli po 5 minutach nadal będzie czekać, aktualizacja zostanie anulowana.
    [few] { $count } prompty czekają na wysłanie. Przełączenie nastąpi po ich wysłaniu. Jeśli po 5 minutach któryś nadal będzie czekać, aktualizacja zostanie anulowana.
    [many] { $count } promptów czeka na wysłanie. Przełączenie nastąpi po ich wysłaniu. Jeśli po 5 minutach któryś nadal będzie czekać, aktualizacja zostanie anulowana.
   *[other] { $count } promptów czeka na wysłanie. Przełączenie nastąpi po ich wysłaniu. Jeśli po 5 minutach któryś nadal będzie czekać, aktualizacja zostanie anulowana.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } prompt czeka na wysłanie. Przełączenie nastąpi po jego wysłaniu. Jeśli po 5 minutach nadal będzie czekać, aktualizacja tego serwera roboczego zostanie anulowana.
    [few] { $count } prompty czekają na wysłanie. Przełączenie nastąpi po ich wysłaniu. Jeśli po 5 minutach któryś nadal będzie czekać, aktualizacja tego serwera roboczego zostanie anulowana.
    [many] { $count } promptów czeka na wysłanie. Przełączenie nastąpi po ich wysłaniu. Jeśli po 5 minutach któryś nadal będzie czekać, aktualizacja tego serwera roboczego zostanie anulowana.
   *[other] { $count } promptów czeka na wysłanie. Przełączenie nastąpi po ich wysłaniu. Jeśli po 5 minutach któryś nadal będzie czekać, aktualizacja tego serwera roboczego zostanie anulowana.
}
devices-requests-wait = { $count ->
    [one] { $count } prośba o zgodę czeka. Po ponownym uruchomieniu nie będzie można na nią odpowiedzieć z Gasho, więc odpowiedz w terminalu lub oficjalnej aplikacji.
    [few] { $count } prośby o zgodę czekają. Po ponownym uruchomieniu nie będzie można na nie odpowiedzieć z Gasho, więc odpowiedz w terminalu lub oficjalnej aplikacji.
    [many] { $count } próśb o zgodę czeka. Po ponownym uruchomieniu nie będzie można na nie odpowiedzieć z Gasho, więc odpowiedz w terminalu lub oficjalnej aplikacji.
   *[other] { $count } próśb o zgodę czeka. Po ponownym uruchomieniu nie będzie można na nie odpowiedzieć z Gasho, więc odpowiedz w terminalu lub oficjalnej aplikacji.
}
devices-hub-switches = Przełącza na zainstalowaną już wersję { $version } i ponownie uruchamia serwer Gasho.
devices-hub-installs = Instaluje { $version }, sprawdza, czy może się uruchomić i otworzyć bazę danych (jej kopię), a potem przełącza na tę wersję i ponownie uruchamia serwer Gasho. Jeśli to się nie uda, nic się nie zmieni.
devices-hub-drains = Przed ponownym uruchomieniem czeka na zakończenie trwających poleceń (wysyłania do sesji, uruchamiania sesji, dodawania wtyczek itp.). W tym czasie nie przyjmuje nowych poleceń, a jeśli trwające nie zakończą się w ciągu 2 minut, anuluje aktualizację.
devices-hub-restart = Podczas ponownego uruchamiania (kilka sekund) nie można połączyć się z Gasho. Sesje na serwerach roboczych działają dalej.
devices-hub-goes-back = Jeśli nowa wersja nie uruchomi się prawidłowo (zatrzyma się w ciągu 1 minuty), automatycznie wróci poprzednia.
devices-hub-reloads = Otwarte strony po ponownym połączeniu wczytają nowe ekrany. Strona z niewysłanym tekstem w polu wiadomości najpierw o to zapyta.
devices-update-all-note = Aktualizacje przebiegają od góry do dołu. Sesje działają dalej. Po opuszczeniu tego ekranu reszta nie zostanie zaktualizowana.

## Why an update did not go

devices-already-starting = Aktualizacja już się rozpoczyna
devices-start-unconfirmed = Nie udało się potwierdzić rozpoczęcia aktualizacji.
devices-start-failed = Nie udało się rozpocząć aktualizacji.
devices-start-failed-why = Nie udało się rozpocząć aktualizacji
devices-not-started = Nie udało się rozpocząć aktualizacji do { $version }. { $why }
devices-gave-up = Aktualizacja do { $version } nie zakończyła się w ciągu 10 minut, więc rozpoczęto następne bez czekania na nią.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Zmienia nazwę widoczną na liście urządzeń i na pasku bocznym. Na każdym urządzeniu widać tę samą nazwę.
devices-rename-note = Zmienia nazwę widoczną na liście urządzeń. Na każdym urządzeniu widać tę samą nazwę.
devices-unregistering = Wyrejestrowywanie…
devices-unregister-this-title = Wyrejestrować to urządzenie?
devices-unregister-this-note = To urządzenie, z którego teraz korzystasz („{ $name }”). Po wyrejestrowaniu pojawi się ekran rejestracji, a do czasu ponownej rejestracji nie będzie można tu używać Gasho.
devices-unregister-title = Wyrejestrować { $device }?
devices-unregister-note = Dalsze korzystanie będzie możliwe dopiero po ponownej rejestracji.
devices-named = { $kind } „{ $name }”
devices-kind-machine = serwer roboczy
devices-kind-browser = przeglądarkę

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Zarejestruj urządzenie
devices-tab-browser = Przeglądarka
devices-tab-machine = Serwer roboczy
devices-code-new = Uzyskaj kod
devices-code-issuing = Uzyskiwanie kodu…
devices-code-failed = Nie udało się uzyskać kodu.
devices-code-left = Pozostało { $time }
devices-code-expired = Wygasł
devices-code-again = Uzyskaj nowy kod
devices-register-browser = Otwórz Gasho na nowym urządzeniu i wpisz ten kod.
devices-register-machine = Uruchom to polecenie na maszynie, którą chcesz zarejestrować.
devices-register-copy = Kopiuj kod rejestracyjny

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Zamknięto Claude Code w { $count } rozmowie. Można ją ponownie otworzyć w Gasho z poprzednich rozmów po lewej stronie kart.
    [few] Zamknięto Claude Code w { $count } rozmowach. Można je ponownie otworzyć w Gasho z poprzednich rozmów po lewej stronie kart.
    [many] Zamknięto Claude Code w { $count } rozmowach. Można je ponownie otworzyć w Gasho z poprzednich rozmów po lewej stronie kart.
   *[other] Zamknięto Claude Code w { $count } rozmowach. Można je ponownie otworzyć w Gasho z poprzednich rozmów po lewej stronie kart.
}
