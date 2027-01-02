# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Można zaktualizować Gasho App
machines-can-update-both =
    { $count ->
        [one] Można zaktualizować Gasho App i { $count } maszynę
        [few] Można zaktualizować Gasho App i { $count } maszyny
        [many] Można zaktualizować Gasho App i { $count } maszyn
       *[other] Można zaktualizować Gasho App i { $count } maszyny
    }
machines-can-update =
    { $count ->
        [one] Można zaktualizować { $count } maszynę
        [few] Można zaktualizować { $count } maszyny
        [many] Można zaktualizować { $count } maszyn
       *[other] Można zaktualizować { $count } maszyny
    }
machines-update-all = Zaktualizuj wszystko
machines-checking = Sprawdzanie najnowszych wersji
machines-all-latest = Wszystko jest aktualne
machines-updating = Aktualizowanie
machines-restarting = Ponowne uruchamianie
machines-coming = Instalowanie programu Daemon

## The page of a machine

machines-not-reached = Jeśli zasilanie i sieć działają, uruchom ponownie Daemon.
machines-restart = Uruchom ponownie Daemon
machines-software = Oprogramowanie
machines-screen = Sterowanie ekranem
machines-connection = Połączenie i wersje
machines-edit = Edytuj
machines-unregister-title = Wyrejestrować „{ $name }”?

## The devices that are no machine

machines-devices = Inne urządzenia
machines-device-add = Dodaj urządzenie
machines-devices-none = Brak zarejestrowanych urządzeń.
machines-device-add-title = Dodaj urządzenie
machines-device-add-note = Otwórz Gasho na nowym urządzeniu i wpisz adres serwera pośredniczącego oraz ten kod.
machines-device-address = Adres
machines-device-code = Kod rejestracji

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Zaktualizować do { $version }?
machines-update-one = Zaktualizować { $name } do { $version }?
machines-update-one-close = Zaktualizować { $name } do { $version }?
machines-update-lock = Do zakończenia (1–2 minuty) nie można korzystać z Gasho.
machines-update-goes-on = Sesje działają dalej.
machines-update-app-last = Na końcu Gasho App zostanie otwarta ponownie.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = maszyny aktualizacja zaktualizuj Gasho App Daemon Senju agenci logowanie kod rejestracji
machines-shown-once-connected = Pojawi się po połączeniu z serwerem pośredniczącym.
machines-none = Nie ma jeszcze maszyn
machines-count = { $count ->
    [one] { $count } maszyna
    [few] { $count } maszyny
    [many] { $count } maszyn
   *[other] { $count } maszyny
}
machines-lost-relay = Nie można połączyć się z serwerem pośredniczącym
machines-offline = Brak połączenia z serwerem pośredniczącym
machines-db-failing = Serwer pośredniczący nie może zapisywać w bazie danych
machines-does-not-check = Ten serwer pośredniczący nie sprawdza najnowszych wersji
machines-lost-note = Ponowne uruchomienie było ponad 2 minuty temu, a nadal nie można się połączyć. Sprawdź dziennik maszyny.
machines-lost-relay-note = Ponowne uruchomienie było ponad 2 minuty temu, a nadal nie można się połączyć. Sprawdź dziennik na maszynie serwera pośredniczącego.
machines-db-failed = Nie można zapisywać w bazie danych (hub.db). Trwa to { $elapsed } (ostatni błąd: { $ago }). Ekrany nadal się odświeżają i działają, ale zdarzenia, powiadomienia i działania nie są w tym czasie rejestrowane. Na maszynie serwera pośredniczącego sprawdź wolne miejsce na dysku oraz to, czy można zapisywać w hub.db.
machines-agy-needs-relay = Aby z niego korzystać, zaktualizuj serwer pośredniczący do wersji { $version } lub nowszej
machines-update-relay-title = Zaktualizować serwer pośredniczący do { $version }?
machines-revert-relay-title = Przywrócić wersję { $version } serwera pośredniczącego?
machines-restart-note = Sesje działają dalej. Podczas ponownego uruchamiania (około 10 sekund) Gasho nie otrzymuje danych z tej maszyny.

machines-gassho-on = Tryb Gassho włączony
machines-gassho-turn-off = Wyłącz
machines-gassho-switched-on = Tryb Gassho jest włączony. Jedynym emoji w odpowiedziach będzie 🙏.
machines-gassho-switched-off = Tryb Gassho jest wyłączony.
machines-gassho-not-saved = Nie udało się zapisać ustawienia trybu Gassho. { $error }
