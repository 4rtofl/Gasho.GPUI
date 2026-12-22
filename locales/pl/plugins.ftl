# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Wtyczki
plugins-search = Szukaj po nazwie lub funkcji
plugins-tab-installed = Zainstalowane
plugins-tab-find = Przeglądaj
plugins-tab-updates = Aktualizacje
plugins-none-match = Brak pasujących wtyczek.
plugins-none-to-update = Nie ma wtyczek do zaktualizowania.
plugins-none-installed = Nie zainstalowano jeszcze żadnych wtyczek.
plugins-no-catalog = Nie ma katalogu GashoPlugins.
plugins-catalog-loading = Wczytywanie katalogu…
plugins-catalog-empty = W GashoPlugins nie ma wtyczek.
plugins-catalog-not-loaded = Katalog nie został jeszcze wczytany.
plugins-on-server = Wtyczki zainstalowane na serwerze Gasho.
plugins-catalog-failed = Nie udało się wczytać katalogu: { $why }

## Updating them all

plugins-update-all = Zaktualizuj wszystkie ({ $count })
plugins-updating-all = Aktualizowanie ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Zaktualizować { $count } wtyczkę?
    [few] Zaktualizować { $count } wtyczki?
    [many] Zaktualizować { $count } wtyczek?
   *[other] Zaktualizować { $count } wtyczek?
}
plugins-update-all-how = Nowe wersje są pobierane z GashoPlugins i podmieniane po kolei. Każda zaczyna działać od razu, na otwartych ekranach i w gasho-daemon.
plugins-update-all-failed-one = Wtyczka, której nie uda się zaktualizować, pozostanie bez zmian, a pozostałe będą dalej aktualizowane.
plugins-update-all-leaving = Jeśli opuścisz ten ekran, aktualizacja bieżącej wtyczki zostanie dokończona, ale następne nie zostaną zaktualizowane.
plugins-confirm-update = Zaktualizuj

## A card and its button

plugins-actions = { $count ->
    [one] { $count } działanie
    [few] { $count } działania
    [many] { $count } działań
   *[other] { $count } działań
}
plugins-asks = Działania zlecane Gasho
plugins-install = Zainstaluj
plugins-installing = Instalowanie…
plugins-installed = Zainstalowano
plugins-is-installed = Zainstalowana
plugins-update = Zaktualizuj
plugins-updating = Aktualizowanie…
plugins-updated = Zaktualizowano

## What a plugin may do, one to a line

plugins-may-input = Wysyłanie wiadomości do sesji
plugins-may-launch = Uruchamianie sesji
plugins-may-remove-session = Usuwanie sesji
plugins-may-remove-worktree = Usuwanie worktree
plugins-may-notification = Odbieranie powiadomień z sesji
plugins-may-terminal = Otwieranie terminali
plugins-permissions = Uprawnienia: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Nie działa na serwerze roboczym.
plugins-old-daemon = Na serwerze roboczym jest stary gasho-daemon.
plugins-not-in-catalog = Nie ma jej w katalogu GashoPlugins.
plugins-absorbed = To już część Gasho. Odinstaluj wtyczkę.
plugins-two-themes = Włączono co najmniej dwa motywy, a używany jest { $theme }. Wyłącz te, których nie używasz.
plugins-version-needs-api = { $version } wymaga API { $api }.
plugins-needs-api = Nie działa w tym Gasho (wymaga API wtyczek { $api }).
plugins-disabled = Jest wyłączona.
plugins-in-development = W trakcie tworzenia (z podlinkowanego folderu)
plugins-web-part = Jej dodatki do ekranów nie działają w aplikacji komputerowej (użyj Gasho w przeglądarce).

## Its detail

plugins-asks-nothing = Nie wykonuje działań na sesjach ani worktree
plugins-where = Gdzie działa
plugins-where-everywhere = W aplikacji i na każdym serwerze roboczym
plugins-where-app = Tylko w aplikacji
plugins-open-settings = Otwórz ustawienia tej wtyczki
plugins-enabled-at-once = Włącza się od razu po zainstalowaniu.
plugins-detail-installing = Instalowanie…
plugins-detail-updating = Aktualizowanie…
plugins-detail-changing = Zmienianie…
plugins-update-to = Zaktualizuj do v{ $version }
plugins-enable = Włącz
plugins-disable = Wyłącz
plugins-remove = Odinstaluj
plugins-remove-link = Odinstaluj (usuń link)
plugins-disabled-everywhere = Jest wyłączona, więc nie działa na żadnym serwerze roboczym.
plugins-no-working-servers = Nie zarejestrowano jeszcze żadnych serwerów roboczych.

## How its part on a working server stands

plugins-state-running = Działa
plugins-state-stopped = Uruchamianie
plugins-state-off = Wyłączona
plugins-state-old = gasho-daemon jest za stary
plugins-state-failed = Błąd

## Before it is installed

plugins-install-ask = Zainstalować { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Włącza się od razu po zainstalowaniu. Wtyczki działają z tymi samymi uprawnieniami co ekrany Gasho.
plugins-install-servers = Część przeznaczona dla serwerów roboczych działa na wszystkich, także na tych zarejestrowanych później.

## Removing it, with 元に戻す

plugins-removed = Odinstalowano { $name }
plugins-restored = Przywrócono { $name }

## Its settings

plugins-setting-shared = Wspólne dla wszystkich urządzeń
plugins-not-a-number = Podaj liczbę.

## Errors

plugins-not-installed-now = Nie udało się zainstalować.
plugins-not-updated = Nie udało się zaktualizować.
plugins-not-updated-to = Nie udało się zaktualizować do { $version }.
plugins-not-removed = Nie udało się odinstalować.
plugins-failed-why = { $failed } { $why }
plugins-waiting = Trwa jeszcze inna zmiana.
plugins-is-missing = Wtyczka nie jest zainstalowana.
plugins-is-disabled = Wtyczka jest wyłączona.
plugins-api-unsupported = Ta wersja API wtyczek nie jest obsługiwana.
plugins-result-unknown = Utracono połączenie z serwerem Gasho, więc wynik jest nieznany.
