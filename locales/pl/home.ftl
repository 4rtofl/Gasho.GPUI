# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Strona główna
home-server-count = { $count ->
    [one] { $count } serwer roboczy
    [few] { $count } serwery robocze
    [many] { $count } serwerów roboczych
   *[other] { $count } serwerów roboczych
}
home-session-count = { $count ->
    [one] { $count } sesja
    [few] { $count } sesje
    [many] { $count } sesji
   *[other] { $count } sesji
}
home-new-session = Nowa sesja
home-reset-order = Przywróć układ
home-reset-order-tip = Przywraca początkową kolejność kafelków
home-order-not-saved = Nie udało się zapisać kolejności kafelków. { $error }
home-tile-move = Przeciągnij, aby przenieść (działają też klawisze strzałek)

## The numbers at the top

home-busy = Pracują
home-waiting = Czekają na Ciebie
home-idle = Bezczynne
home-sent = Wysłane prompty
home-tokens = Tokeny
home-names-more = { $names } i jeszcze { $count }
home-names-none = Brak
home-last-day = Ostatnie 24 h
home-last-day-both = Ostatnie 24 h (Claude Code i Codex)
home-last-day-subagents = Ostatnie 24 h (z subagentami)
home-day-before = W porównaniu z poprzednimi 24 godzinami
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sesje
home-sessions-none = Nie ma jeszcze sesji uruchomionych z Gasho.
home-sessions-loading = Oczekiwanie na listę…
home-start-session = Uruchom sesję
home-show-less = Pokaż mniej
home-show-all = Pokaż wszystkie ({ $count })
home-queued = { $count } w kolejce
home-session-tokens = Tokeny: { $total }
home-session-tokens-with = Tokeny zużyte dotąd w tej sesji (z subagentami)
home-session-tokens-without = Tokeny zużyte dotąd w tej sesji (bez subagentów)
home-cost = ${ $cost }
home-needs-permission = Prośba o zgodę
home-needs-answer = Czeka na odpowiedź
home-waits-for-answer = Czeka na Twoją odpowiedź na pytanie
home-waits-for-plan = Czeka na zatwierdzenie planu
home-waits = Czeka na Ciebie

## The notifications

home-notifications = Powiadomienia
home-notifications-count = { " " }({ $count })
home-notifications-spread = Rozwiń
home-notifications-stack = Zwiń
home-notifications-read = Przeczytane
home-notifications-none = Brak nowych powiadomień

## The tokens

home-breakdown = Podział tokenów (ostatnie 24 h)
home-breakdown-none = W ciągu ostatnich 24 godzin nie zużyto tokenów.
home-tokens-input = Wejście
home-tokens-output = Wyjście
home-tokens-cache-write = Zapis do pamięci podręcznej
home-tokens-cache-read = Odczyt z pamięci podręcznej
home-tokens-cache-read-note = Odczyt z pamięci podręcznej to dotychczasowa rozmowa, za każdym razem czytana od nowa.
home-heatmap = Mapa cieplna tokenów
home-heatmap-loading = Wczytywanie…
home-heatmap-none = Nie zużyto jeszcze tokenów. Gdy zużyje je sesja uruchomiona z Gasho, zobaczysz tu ich liczbę z każdego dnia.
home-heatmap-outdated = Żaden gasho-daemon nie przesyła dziennej liczby tokenów. Zaktualizuj gasho-daemon, aby zobaczyć ją tutaj.
home-heatmap-note = Dni są liczone według czasu japońskiego. Uwzględniono subagentów.
home-heatmap-note-both = Dni są liczone według czasu japońskiego. Subagentów uwzględniono dla Claude Code, ale nie dla Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokenów
home-heatmap-less = Mniej
home-heatmap-more = Więcej
home-heatmap-best = Maksimum: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } w ciągu ostatniego roku
home-heatmap-months = { $count ->
    [one] { $total } { $unit } w ciągu { $count } ostatniego miesiąca
    [few] { $total } { $unit } w ciągu { $count } ostatnich miesięcy
    [many] { $total } { $unit } w ciągu { $count } ostatnich miesięcy
   *[other] { $total } { $unit } w ciągu { $count } ostatnich miesięcy
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } w ciągu { $count } ostatniego tygodnia
    [few] { $total } { $unit } w ciągu { $count } ostatnich tygodni
    [many] { $total } { $unit } w ciągu { $count } ostatnich tygodni
   *[other] { $total } { $unit } w ciągu { $count } ostatnich tygodni
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] Wysłano { $count } plik
    [few] Wysłano { $count } pliki
    [many] Wysłano { $count } plików
   *[other] Wysłano { $count } plików
}
home-did-send-prompt = Wysłano prompt
home-did-what = { $did }: { $what }
home-did-allow = Zezwolono
home-did-allow-always = Zezwolono na stałe
home-did-deny = Odmówiono
home-did-answer = Odpowiedziano na pytanie
home-did-approve = Zatwierdzono plan
home-did-revise = Poproszono o zmiany w planie
home-did-answer-permission = Odpowiedziano na prośbę o zgodę
home-did-stop-at-question = Zatrzymano bez odpowiedzi na pytanie
home-did-stop-at-plan = Zatrzymano bez zatwierdzenia planu
home-did-screen = Działanie na ekranie
home-did-screen-times = { $count ->
    [one] { $count } działanie na ekranie
    [few] { $count } działania na ekranie
    [many] { $count } działań na ekranie
   *[other] { $count } działań na ekranie
}
home-did-screen-times-on = { $count ->
    [one] { $count } działanie na ekranie · { $device }
    [few] { $count } działania na ekranie · { $device }
    [many] { $count } działań na ekranie · { $device }
   *[other] { $count } działań na ekranie · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } działanie na ekranie · { $device } i inne
    [few] { $count } działania na ekranie · { $device } i inne
    [many] { $count } działań na ekranie · { $device } i inne
   *[other] { $count } działań na ekranie · { $device } i inne
}
home-did-enable-plugin = Włączono wtyczkę
home-did-disable-plugin = Wyłączono wtyczkę
home-did-move-plugin = Zmieniono serwery robocze wtyczki
home-did-set-plugin = Zmieniono ustawienie wtyczki
home-did-add-plugin = Dodano wtyczkę
home-did-update-plugin = Zaktualizowano wtyczkę
home-did-remove-plugin = Odinstalowano wtyczkę
home-did-update-daemon = Zaktualizowano gasho-daemon
home-did-open-terminal = Otwarto terminal
home-did-close-terminal = Zamknięto terminal
home-did-end-terminal = Zakończono pracę terminala
home-did-create-folder = Utworzono folder
home-did-start = Uruchomiono
home-did-trust-and-start = Zaufano i uruchomiono
home-did-clone = Sklonowano
home-did-add-repo = Dodano repozytorium
home-did-remove-repo = Usunięto repozytorium z listy
home-did-create-file = Utworzono plik
home-did-save-file = Zapisano plik
home-did-interrupt = Przerwano pracę
home-did-stop-task = Zatrzymano zadanie w tle
home-did-stop-tasks = Zatrzymano wszystkie zadania w tle
home-did-rename = Zmieniono nazwę
home-did-rename-unnamed = Zmieniono nazwę sesji
home-did-fork = Utworzono fork
home-did-fork-unnamed = Utworzono fork sesji
home-did-delete = Usunięto
home-did-delete-unnamed = Usunięto sesję
home-did-pin = Przypięto kartę
home-did-unpin = Odpięto kartę
home-did-end-outside = Zakończono rozmowę poza Gasho
home-did-delete-worktree = Usunięto worktree
home-did-delete-worktree-force = Usunięto worktree (z odrzuceniem zmian)
home-operations = Ostatnie działania
home-operations-none = Nie ma jeszcze działań.
home-operation-of-plugin = Wtyczka
home-operation-of-ended = Zakończona sesja

## The working servers

home-machines = Serwery robocze
home-machines-none = Brak zarejestrowanych serwerów roboczych.
home-machine-sessions = { $count ->
    [one] { $count } sesja
    [few] { $count } sesje
    [many] { $count } sesji
   *[other] { $count } sesji
}
home-machine-can-update = { $facts } (dostępna aktualizacja)
home-machine-offline = Offline · Ostatnie połączenie: { $when }

## The memory

home-memory = Pamięć
home-memory-caution = Uwaga
home-memory-warning = Ostrzeżenie
home-memory-unsupported = Nieobsługiwane
