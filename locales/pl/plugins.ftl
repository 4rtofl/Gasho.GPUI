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
plugins-runs = Uruchamiane polecenia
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
plugins-may-process = Uruchamianie poleceń
plugins-may-github-read = Odczytywanie danych z GitHub
plugins-may-github-write = Zapisywanie danych w GitHub
plugins-may-files-read = Odczytywanie plików w repozytoriach
plugins-may-session-read = Odczytywanie rozmów w sesjach
plugins-may-session-ask = Zadawanie pytań w kopii sesji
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
plugins-where-hub = W aplikacji i na serwerze Gasho
plugins-where-hub-and-everywhere = W aplikacji, na serwerze Gasho i na każdym serwerze roboczym
plugins-where-unknown = Może działać także poza aplikacją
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
plugins-is-missing = Wtyczka nie jest zainstalowana.
plugins-is-disabled = Wtyczka jest wyłączona.
plugins-api-unsupported = Ta wersja API wtyczek nie jest obsługiwana.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Ta wtyczka nie ma komponentu, który działa w aplikacji (app).
plugins-part-newer-api = To Gasho może uruchamiać część „app” wtyczek dla API { $api } lub starszego (ta wtyczka używa { $wanted }).
plugins-part-disabled = Wtyczka { $name } jest wyłączona.
plugins-part-unavailable = Na tej maszynie nie można uruchomić części „app”.
plugins-part-not-here = Na tym ekranie nie można uruchomić części „app” wtyczek.
plugins-part-no-wasmtime = Nie udało się przygotować wasmtime: { $error }
plugins-part-no-thread = Nie można uruchomić wątku wtyczki: { $error }
plugins-part-no-runtime = Nie można przygotować środowiska uruchomieniowego wtyczki: { $error }
plugins-part-stopped = Wtyczka przestała działać.
plugins-part-panicked = Wtyczka została zatrzymana, ponieważ podczas jej wykonywania wystąpił problem w Gasho.
plugins-part-failed = Coś poszło nie tak. Szczegóły są w dzienniku Gasho.
plugins-component-not-started = Nie udało się uruchomić komponentu: { $error }
plugins-component-wrong-shape = Komponent ma nieprawidłową postać: { $error }
plugins-component-too-large = Komponent jest za duży ({ $size } B).
plugins-component-unread = Nie udało się odczytać komponentu: { $error }
plugins-call-no-answer = Serwer Gasho nie odpowiedział.
plugins-call-not-sent = Nie udało się wysłać danych do serwera Gasho.
plugins-call-bad-json = Wartość nie jest w formacie JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Tego widoku już nie ma. Otwórz go ponownie.
plugins-view-unknown-part = Ta wersja Gasho nie potrafi wyświetlić tego elementu
plugins-view-bad-tree = Drzewo widoku ma nieprawidłową postać.
plugins-view-no-part = Część wtyczki, która wyświetla ten widok, teraz nie działa.
plugins-view-server-missing = Nie można znaleźć serwera roboczego dla tego widoku.
plugins-view-server-offline = Brak połączenia z { $server }, więc nie można wyświetlić tego widoku.
plugins-view-unusable = Nie można wyświetlić tego widoku, ponieważ na { $server } nie można używać wtyczki { $plugin } ({ $why }).
plugins-view-why-old = działająca tam wersja nie potrafi go wyświetlić
plugins-view-why-not-there = nie jest tam zainstalowana
plugins-view-too-many = Otwarto zbyt wiele widoków wtyczek. Zamknij pozostałe.
plugins-view-timed-out = Trwało to zbyt długo, więc zostało zatrzymane.
plugins-view-session = Sesja { $id }
