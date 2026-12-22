# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = Sesja { $session } skończyła odpowiadać
app-notification-error = Sesja { $session } zatrzymała się z powodu błędu
app-notification-question = Sesja { $session } ma do Ciebie pytanie
app-notification-plan = Sesja { $session } czeka na zatwierdzenie planu
app-notification-permission = Sesja { $session } czeka na Twoją zgodę
app-notification-idle = Sesja { $session } jest gotowa na prompt
app-notification-open = Otwórz

## Before the connection (src/ui/auth.rs)

app-connecting = Łączenie z gasho-hub…
app-connect-failed = Nie można połączyć się z gasho-hub
app-connect-failed-note = Sprawdź adres URL serwera i połącz się ponownie.
app-server-url = Adres URL serwera
app-reconnect = Połącz ponownie
app-register-again = Zarejestruj ponownie
app-register-title = Zarejestruj to urządzenie
app-register-note = Aby korzystać z Gasho, zarejestruj to urządzenie kodem rejestracyjnym.
app-registration-code = Kod rejestracyjny
app-device-name = Nazwa tego urządzenia
app-code-how = Kod rejestracyjny można uzyskać na jeden z tych sposobów. Kodu można użyć raz, w ciągu 10 minut.
app-code-by-command = Uruchom { $command } na serwerze Gasho
app-code-by-device = Na zarejestrowanym urządzeniu otwórz w Gasho ekran „Urządzenia”
app-connects-to = Serwer: { $url }
app-change-server = Zmień

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Serwer Gasho (gasho-hub) jest starszy niż ta aplikacja, więc niektóre funkcje nie będą działać prawidłowo. Zaktualizuj serwer Gasho na ekranie „Urządzenia”.
app-outdated = Aplikacja GPUI (gasho-gpui) jest starsza niż serwer Gasho, więc niektóre funkcje nie będą działać prawidłowo. Zaktualizuj aplikację GPUI.
app-open-devices = Otwórz ekran „Urządzenia”
app-open-releases = Otwórz wydania aplikacji GPUI

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Strona główna
app-worktree-not-listed = Tego worktree nie ma na pasku bocznym.
app-worktree-empty = W tym worktree nie ma sesji. Uruchom nową przyciskiem + po prawej stronie kart albo otwórz ponownie poprzednią rozmowę z historii po lewej.
app-worktree-of-registered = To worktree dodanego repozytorium, więc pozostaje na pasku bocznym, dopóki Git ma go na liście.
app-worktree-of-registered-named = To worktree dodanego repozytorium ({ $repo }), więc pozostaje na pasku bocznym, dopóki Git ma go na liście.
app-worktree-forget = Usuń z paska bocznego
app-session-starting = Trwa uruchamianie sesji. Zaraz się tu pojawi.
app-session-not-gasho = Ta sesja nie jest wyświetlana, ponieważ nie została uruchomiona z Gasho.
app-session-missing = Nie można znaleźć tej sesji. Zakończyła się albo gasho-daemon na tym serwerze roboczym nie jest połączony.
app-session-missing-on = Nie można znaleźć tej sesji. Zakończyła się albo gasho-daemon na { $server } nie jest połączony.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Szukaj worktree, sesji i działań
app-palette-none = Brak wyników dla „{ $query }”
app-palette-move = Nawigacja
app-palette-run = Wykonaj
app-palette-toggle = Otwórz lub zamknij
app-palette-actions = Działania
app-palette-pages = Strony
app-palette-worktrees = Worktree
app-palette-sessions = Sesje
app-palette-open-sidebar = Otwórz pasek boczny
app-palette-fold-sidebar = Zwiń pasek boczny
app-palette-next = Przejdź do następnego worktree
app-palette-no-next = To ostatni worktree na pasku bocznym.
app-palette-previous = Przejdź do poprzedniego worktree
app-palette-no-previous = To pierwszy worktree na pasku bocznym.
app-palette-delete-session = Usuń otwartą sesję…
app-palette-no-session = Dostępne, gdy sesja jest otwarta.
app-palette-new-session = Nowa sesja…
app-palette-repos = Zarządzaj repozytoriami…
app-palette-clone = Sklonuj repozytorium…
app-palette-settings = Ustawienia
app-palette-accounts = Konta
app-palette-branch = Gałąź { $branch }
app-palette-folder = Folder { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = Nowa nazwa
app-new-heading-name = Nazwa nowego nagłówka
app-heading-name = Nazwa nagłówka
app-filter-conversations = Filtruj według promptu lub pierwszego wiersza
app-search-settings = Szukaj w ustawieniach
app-login-code = Kod
app-api-name = Przykład: firmowy serwer inferencji
app-reaction-name = Przykład: epic-review
app-folder-name = Przykład: my-workspace
app-clone-repo = owner/name lub adres URL z GitHub
app-clone-folder = Jeśli puste, nazwa repozytorium
app-other-answer = Inna odpowiedź (własnymi słowami)
app-plan-feedback = Napisz, co zmienić, a Claude przygotuje nowy plan
app-screen-feedback = Napisz do { $agent }, dlaczego lub co zrobić zamiast tego (opcjonalnie)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Aby z niego korzystać, ustaw model i klucz API w ~/.qwen/ na { $server }.
app-agent-needs-login = Aby z niego korzystać, uruchom { $command } na { $server }.
app-agent-not-checked = Nie można sprawdzić { $agent } na { $server }.
app-launch-tip = { $action }: { $agent } (kliknij prawym przyciskiem lub przytrzymaj, aby wybrać agenta)
app-no-server-launches = Żaden serwer roboczy nie może uruchomić sesji.
app-folder-missing = Podaj folder.
app-launched = Uruchomiono
app-launched-warning = Uruchomiono ({ $warning })
app-launch-failed = Nie udało się uruchomić
app-launch-failed-why = Nie udało się uruchomić: { $error }
app-not-launched = Nie udało się uruchomić.
app-not-launched-in = Nowa sesja w „{ $worktree }”: { $why }
app-unknown-reason = nieznana przyczyna
app-register-folder-in-panel = Ten folder można dodać przyciskiem „Dodaj repozytorium” na pasku bocznym.
app-register-folder-in-menu = Ten folder można dodać poleceniem „Zarządzaj repozytoriami…” w menu filtra.

## The open session (src/ui/mod.rs)

app-result-lost = Utracono połączenie przed otrzymaniem wyniku. Jeśli wiadomość nie dotarła, wyślij ją ponownie.
app-refused = gasho-hub nie przyjął żądania: { $error }
app-send-failed = Nie udało się wysłać
app-send-failed-why = Nie udało się wysłać: { $error }
app-not-sent = Nie udało się wysłać.
app-sent-unknown = Utracono połączenie z serwerem Gasho, więc nie wiadomo, czy prompt został wysłany. Prompt, który dotrze, gdy Claude pracuje, pojawi się w rozmowie po zakończeniu pracy. Jeśli się nie pojawi, przywróć go do pola wiadomości i wyślij ponownie.
app-sent-unknown-unread = Utracono połączenie z serwerem Gasho, więc nie wiadomo, czy prompt został wysłany. Prompt, który dotrze, gdy Claude pracuje, pojawi się w rozmowie po zakończeniu pracy. Przewiń w górę, aby wczytać część rozmowy z czasu przerwy w połączeniu. Jeśli tam też go nie ma, przywróć go do pola wiadomości i wyślij ponownie.
app-hub-connection-lost = Utracono połączenie z gasho-hub.
app-resume-unknown = Utracono połączenie, więc nie wiadomo, czy sesja została wznowiona.
app-stopped = Przerwano
app-stop-failed = Nie udało się przerwać
app-task-not-stopped = Nie udało się zatrzymać.
app-task-stop-failed = Nie udało się zatrzymać
app-not-answered = Nie udało się wysłać odpowiedzi.
app-cancel-failed = Nie udało się anulować
app-background-not-kept = Nie udało się zapisać, czy lista zadań w tle jest otwarta. { $error }
app-skills-outdated = gasho-daemon na tym serwerze roboczym jest za stary, aby podpowiadać umiejętności. Zaktualizuj gasho-daemon.
app-skills-failed = Nie udało się wczytać umiejętności: { $error }
app-skills-not-loaded = nieznana przyczyna
app-skills-loading = Wczytywanie umiejętności…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = W tej sesji nie można dołączać plików.
app-attach-remove = W tej sesji nie można dołączać plików. Usuń załączniki.
app-attach-pick = Wybierz pliki do dołączenia
app-attach-pick-failed = Nie udało się otworzyć okna wyboru plików: { $error }
app-save-where-failed = Nie udało się otworzyć okna zapisywania: { $error }
app-file-saved = Zapisano: { $path }
app-file-not-saved = Nie udało się zapisać: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Nie udało się wczytać poprzednich rozmów.
app-history-not-reopened = Nie udało się ponownie otworzyć rozmowy.
app-history-read-failed = Nie udało się wczytać historii. { $error }
app-history-resume-failed = Nie udało się wznowić. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Nie udało się wylogować: { $error }
app-not-marked-read = Nie udało się oznaczyć jako przeczytane: { $error }
app-worktree-not-moved = Nie udało się przenieść „{ $worktree }” ({ $reason }).
app-sidebar-not-kept = Nie udało się zapisać stanu paska bocznego. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Dostępny
app-agent-logged-out = Nie zalogowano
app-agent-unknown = Nie udało się sprawdzić
app-agy-missing = Nie można znaleźć agy (umieść go w PATH lub wskaż w GASHO_AGY_BIN)
app-agy-hub-outdated = Aby z niego korzystać, zaktualizuj serwer Gasho do wersji { $version } lub nowszej

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Otwarte
app-ref-draft = Szkic
app-ref-done = Ukończono
app-ref-not-planned = Nieplanowane
app-ref-merged = Scalono
app-ref-closed = Zamknięto
app-ref-issue-opened = · otwarto { $date }
app-ref-pr-opened = · otwarto { $date }
app-ref-pr-merged = · zamknięto { $date }
app-ref-files = { $count ->
    [one] { $count } plik
    [few] { $count } pliki
    [many] { $count } plików
   *[other] { $count } plików
}
app-ref-no-changes = Brak zmian
app-ref-sub-issues = Podzgłoszenia { $done }/{ $total }
app-ref-no-sub-issues = Brak podzgłoszeń
app-ref-comments = { $count ->
    [one] { $count } komentarz
    [few] { $count } komentarze
    [many] { $count } komentarzy
   *[other] { $count } komentarzy
}
app-ref-closed-on = Zamknięto { $date }
app-ref-missing = Nie można znaleźć #{ $number }
app-ref-failed = Nie udało się wczytać z GitHub
app-ref-gh-logged-out = gh nie jest zalogowany na tej maszynie. Aby zobaczyć dane, uruchom gh auth login w terminalu.
app-ref-rate-limit = Osiągnięto limit API. Spróbuj ponownie za jakiś czas.
app-ref-gh-missing = Na tej maszynie nie zainstalowano gh.

## Small parts

app-resize-tip = Przeciągnij, aby zmienić szerokość (kliknij dwukrotnie, aby przywrócić)
app-undo = Cofnij
app-badge = { $count ->
    [one] { $count } sesja czeka na Ciebie
    [few] { $count } sesje czekają na Ciebie
    [many] { $count } sesji czeka na Ciebie
   *[other] { $count } sesji czeka na Ciebie
}
app-desktop-comment = Natywna aplikacja { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Nie można ustalić, gdzie ma być plik ustawień (ustaw { $variable })
app-config-failed = Nie można odczytać lub zapisać pliku ustawień: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Rejestracja tego urządzenia straciła ważność. Zarejestruj je ponownie.
app-hub-too-old = Ten gasho-hub jest za stary. Używa protokołu { $protocol }, a ta aplikacja obsługuje { $from }–{ $to }.
app-hub-too-new = Ta aplikacja GPUI jest za stara. gasho-hub używa protokołu { $protocol }, a ta aplikacja obsługuje { $from }–{ $to }.
app-hub-url = Adres URL musi zaczynać się od http:// lub https://: { $url }
app-hub-not-there = { $url } nie odpowiada jako gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, adres wskazany przez { $url }, nie odpowiada jako gasho-hub ({ $why })
app-hub-no-answer = Nie można się połączyć: { $error }
app-hub-unreachable = Nie można połączyć się z gasho-hub: { $error }
app-hub-status = { $what } zwraca { $status }
app-hub-status-why = gasho-hub zwrócił { $status }: { $why }
app-hub-odd-answer = Odpowiedź z { $path } nie pochodzi od gasho-hub
app-hub-not-ok = { $path } zwraca ok: false
app-hub-path-unread = Nie można odczytać { $path }: { $error }
app-hub-not-json = Odpowiedź z { $path } nie jest obiektem JSON z { "{" }"hub"{ "}" }
app-hub-not-url = Wartość hub w { $path } nie jest adresem URL: { $value }
app-hub-no-cookie = W odpowiedzi gasho-hub nie ma pliku cookie gasho_device
app-hub-answer-unread = Nie można odczytać odpowiedzi: { $error }
app-hub-file-unread = Nie udało się odczytać pliku ({ $status })
app-hub-file-unread-why = Nie udało się odczytać pliku ({ $status }): { $why }
app-hub-file-cut = Nie udało się odczytać całego pliku: { $error }
app-hub-file-too-large = Plik jest za duży (limit: { $limit } MiB)
app-hub-image-failed = Nie udało się odczytać obrazu: { $error }
app-hub-image-unread = Nie udało się odczytać obrazu ({ $status })
app-hub-download-failed = Nie udało się pobrać pliku ({ $status })
app-hub-download-failed-why = Nie udało się pobrać pliku ({ $status }): { $why }
app-hub-save-cut = Nie udało się zapisać całego pliku: { $error }
app-hub-save-not-placed = Nie udało się umieścić pliku w miejscu zapisu: { $error }
app-hub-no-temporary = Nie udało się utworzyć pliku tymczasowego
app-hub-no-temporary-why = Nie udało się utworzyć pliku tymczasowego: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Nie można połączyć się z { $url }: { $error }
app-ws-cookie = Nie można umieścić zapisanego tokenu w pliku cookie
app-ws-no-wait = Nie można przygotować oczekiwania na WebSocket: { $error }
app-ws-no-thread = Nie można uruchomić wątku WebSocket: { $error }
app-ws-over = Połączenie z gasho-hub jest zamknięte
app-ws-handshake = Upłynął limit czasu nawiązywania połączenia (handshake)
app-ws-ping = gasho-hub nie odpowiada na ping
app-ws-closed = gasho-hub zamknął połączenie
app-ws-closed-code = gasho-hub zamknął połączenie ({ $code })
app-ws-closed-why = gasho-hub zamknął połączenie ({ $code }: { $reason })
app-ws-kind = Na połączenie tego rodzaju nie można czekać
app-ws-address = Nie można znaleźć adresu dla { $host }
