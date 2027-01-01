# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Serwer Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } serwer roboczy
    [few] { $count } serwery robocze
    [many] { $count } serwerów roboczych
   *[other] { $count } serwerów roboczych
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = Dostępna jest wersja { $version }
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Można zaktualizować: { $names }
# …or does not.
together-summary-can-close = Można zaktualizować: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] Zaktualizować { $count } element do { $version }?
    [few] Zaktualizować { $count } elementy do { $version }?
    [many] Zaktualizować { $count } elementów do { $version }?
   *[other] Zaktualizować { $count } elementów do { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] Zaktualizować { $count } element?
    [few] Zaktualizować { $count } elementy?
    [many] Zaktualizować { $count } elementów?
   *[other] Zaktualizować { $count } elementów?
}
together-ask-together = Wszystko jest aktualizowane jednocześnie. Do zakończenia (1–2 minuty) nie można korzystać z Gasho. Sesje działają dalej.
together-ask-back = To, co nie uruchomi się poprawnie, zostanie automatycznie przywrócone do poprzedniej wersji.
# Only when this app is one of them.
together-ask-app-last = Na końcu ta aplikacja zostanie otwarta ponownie. Jeśli masz niewysłany tekst, najpierw pojawi się pytanie.
# The last line of the dialog of one card's update.
together-ask-lock = Do zakończenia nie można korzystać z Gasho.
together-ask-senju = Zaktualizować gasho-senju na „{ $name }” do { $version }?
together-ask-senju-does = Instaluje { $version }, przełącza na tę wersję i ponownie uruchamia gasho-senju. Jeśli to się nie uda, nic się nie zmieni.
together-ask-senju-meanwhile = Podczas ponownego uruchamiania (kilka sekund) sesje nie mogą sterować tym Senju.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } prompt czeka na wysłanie. Przełączenie nastąpi po jego wysłaniu. Jeśli po 5 minutach nadal będzie czekać, aktualizacja tego serwera roboczego zostanie anulowana.
    [few] { $count } prompty czekają na wysłanie. Przełączenie nastąpi po ich wysłaniu. Jeśli po 5 minutach któryś nadal będzie czekać, aktualizacja tego serwera roboczego zostanie anulowana.
    [many] { $count } promptów czeka na wysłanie. Przełączenie nastąpi po ich wysłaniu. Jeśli po 5 minutach któryś nadal będzie czekać, aktualizacja tego serwera roboczego zostanie anulowana.
   *[other] { $count } promptów czeka na wysłanie. Przełączenie nastąpi po ich wysłaniu. Jeśli po 5 minutach któryś nadal będzie czekać, aktualizacja tego serwera roboczego zostanie anulowana.
}
together-ask-requests = { $count ->
    [one] { $count } prośba o zgodę czeka. Po ponownym uruchomieniu nie będzie można na nią odpowiedzieć z Gasho, więc odpowiedz w terminalu lub oficjalnej aplikacji.
    [few] { $count } prośby o zgodę czekają. Po ponownym uruchomieniu nie będzie można na nie odpowiedzieć z Gasho, więc odpowiedz w terminalu lub oficjalnej aplikacji.
    [many] { $count } próśb o zgodę czeka. Po ponownym uruchomieniu nie będzie można na nie odpowiedzieć z Gasho, więc odpowiedz w terminalu lub oficjalnej aplikacji.
   *[other] { $count } próśb o zgodę czeka. Po ponownym uruchomieniu nie będzie można na nie odpowiedzieć z Gasho, więc odpowiedz w terminalu lub oficjalnej aplikacji.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Zobacz zmiany w GitHub
together-ask-run = Zaktualizuj

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] Aktualizowanie { $count } elementu…
    [few] Aktualizowanie { $count } elementów…
    [many] Aktualizowanie { $count } elementów…
   *[other] Aktualizowanie { $count } elementów…
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Aktualizowanie: { $name }…
# …or does not.
together-lock-title-one-close = Aktualizowanie: { $name }…
together-lock-sub = Do zakończenia nie można korzystać z Gasho. Sesje działają dalej.
together-lock-leaving = Ponowne otwieranie w wersji { $version }…
together-lock-failed = Nie wszystko udało się zaktualizować do { $version }
together-lock-failed-sub = { $count ->
    [one] { $count } nadal ma poprzednią wersję
    [few] { $count } nadal mają poprzednią wersję
    [many] { $count } nadal ma poprzednią wersję
   *[other] { $count } nadal ma poprzednią wersję
}
together-lock-ready = Wersja { $version } jest gotowa
together-lock-ready-sub = Ponowne otwarcie aplikacji spowoduje utratę niewysłanego tekstu.
together-lock-ready-sub-files = Ponowne otwarcie aplikacji spowoduje utratę niewysłanego tekstu i niezapisanych zmian w plikach.
together-lock-done = Zaktualizowano do { $version }
together-lock-later = Później
together-lock-reopen = Otwórz ponownie
together-lock-close = Zamknij

## A line of the panel: the step one update is at

together-step-starting = Rozpoczynanie aktualizacji
together-step-install = Instalowanie nowej wersji
together-step-check = Sprawdzanie, czy może się uruchomić
together-step-check-hub = Sprawdzanie, czy może się uruchomić i otworzyć bazę danych
together-step-wait = Oczekiwanie na wysłanie promptów z kolejki
together-step-drain = Oczekiwanie na zakończenie trwających poleceń
together-step-restart = Przełączanie i ponowne uruchamianie
together-step-restart-hub = Przełączanie i ponowne uruchamianie
together-step-trial = Testowanie nowej wersji
# A step this version of the app does not know.
together-step-other = W toku
together-step-download = Pobieranie wersji { $version } ({ $percent }%)
together-step-checking = Sprawdzanie wersji { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Oczekiwanie na zakończenie pozostałych aktualizacji
together-step-ready = Wersja { $version } jest gotowa
together-step-leaving = Ponowne otwieranie w wersji { $version }…
together-step-done = Zaktualizowano

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Nie udało się zaktualizować do { $version } ({ $error }). Nic nie zostało zmienione.
together-failed-plain = Nie udało się zaktualizować do { $version }. Nic nie zostało zmienione.
together-rolled-back = Wersja { $from } się nie uruchomiła, więc automatycznie przywrócono { $to }.
together-timed-out = Aktualizacja do { $version } nie zakończyła się w ciągu 10 minut, więc przestano na nią czekać.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Nie udało się rozpocząć aktualizacji do { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Dostępna jest już wersja { $version }. Zaktualizuj ponownie.
together-not-answered = Nie otrzymano odpowiedzi.
together-gone = Nie udało się zaktualizować, ponieważ rejestracja została anulowana.

## A Senju's card

# In its 「…」.
together-senju-update = Zaktualizuj do { $version }
together-senju-cannot = Nie można zaktualizować z Gasho.
