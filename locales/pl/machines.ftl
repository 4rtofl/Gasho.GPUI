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
