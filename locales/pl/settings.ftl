# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Ustawienia
settings-none-found = Brak pasujących ustawień.
settings-agents-heading = Domyślne dla nowych sesji
settings-agents = Agenci

## 一般

settings-general = Ogólne
settings-general-value-on = Wysyłanie Ctrl+Enter: włączone
settings-general-value-off = Wysyłanie Ctrl+Enter: wyłączone
settings-general-words = wysyłaj klawiszami Ctrl+Enter wysyłanie nowy wiersz podział wiersza Return

settings-ctrl-enter-send = Wysyłaj klawiszami Ctrl+Enter
settings-ctrl-enter-send-description = Gdy włączone, Enter zaczyna nowy wiersz w polu wiadomości, a Ctrl+Enter (w macOS ⌘+Enter) wysyła. Gdy wyłączone, Enter wysyła, a Shift+Enter zaczyna nowy wiersz. To ustawienie dotyczy tylko tego urządzenia.
settings-ctrl-enter-send-not-saved = Nie udało się zapisać sposobu wysyłania. { $error }

## 表示

settings-display = Wyświetlanie
settings-display-value = Tekst rozmowy: { $size }px
settings-display-words = rozmiar tekstu rozmowy wielkość liter czcionka przykład przywróć domyślny

settings-theme = Motyw
settings-theme-description = Kolory całego ekranu. Dopóki nie wybierzesz motywu, używane są kolory włączonej wtyczki z motywem. To ustawienie dotyczy tylko tego urządzenia.
settings-theme-gasho = Gasho (domyślny)
settings-theme-light = Jasny
settings-theme-not-saved = Nie udało się zapisać motywu. { $error }
settings-theme-plugin-note = Motyw możesz wybrać w ustawieniach, w sekcji „Wyświetlanie”.
settings-theme-words = motyw schemat kolorów kolory

settings-island-header = Pokaż nagłówek jako Dynamic Island
settings-island-header-description = Nagłówek na ekranie sesji unosi się nad rozmową jako Dynamic Island. Zwykle jest zwinięty i otwiera się po najechaniu wskaźnikiem. To ustawienie dotyczy tylko tego urządzenia.
settings-island-header-not-saved = Nie udało się zapisać ustawienia nagłówka. { $error }

settings-text-size = Rozmiar tekstu rozmowy
settings-text-size-description = Tekst rozmowy na ekranie sesji. Tekst w polu wiadomości pozostaje bez zmian. To ustawienie dotyczy tylko tego urządzenia.
settings-text-size-description-plugins = Tekst rozmowy na ekranie sesji i tekst czytany na ekranach wtyczek. Tekst w polu wiadomości i na przyciskach pozostaje bez zmian. To ustawienie dotyczy tylko tego urządzenia.
settings-text-size-standard = { " " }(domyślny)
settings-text-size-reset = Przywróć domyślny
settings-text-size-smaller = Mniejszy
settings-text-size-larger = Większy
settings-text-size-sample = Przykład
settings-text-size-not-saved = Nie udało się zapisać rozmiaru tekstu. { $error }

settings-sample-request = Czasem nie da się kliknąć przycisku logowania. Znajdź przyczynę i napraw to
settings-sample-cause = Przyczyną był warunek wyłączający przycisk. Adres e-mail ze **spacjami** na początku lub na końcu był uznawany za nieprawidłowy.
settings-sample-trimmed = Spacje na początku i na końcu adresu są teraz usuwane przed sprawdzeniem
settings-sample-tested = Dodano test `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Opis: { $title }

## 通知

settings-notifications = Powiadomienia
settings-notifications-on = { $count ->
    [one] Włączone · { $count } rodzaj
    [few] Włączone · { $count } rodzaje
    [many] Włączone · { $count } rodzajów
   *[other] Włączone · { $count } rodzajów
}
settings-notifications-off = Wyłączone
settings-notifications-words = dzwonek powiadomienia systemowe powiadamiaj na tym urządzeniu powiadomienia na stronie głównej ukończono czeka na Ciebie gotowość na prompt błąd

settings-notify = Powiadamiaj na tym urządzeniu
settings-notify-description = Gdy Gasho działa, powiadomienia systemowe pokazują tylko nazwę sesji i rodzaj powiadomienia, nigdy treść rozmowy. To urządzenie nie dostaje powiadomień, gdy Gasho jest na pierwszym planie. To ustawienie dotyczy tylko tego urządzenia.
settings-notify-choose = Włącz, aby wybrać, o czym chcesz dostawać powiadomienia.
settings-notify-not-saved = Nie udało się zapisać ustawień powiadomień. { $error }
settings-notify-not-shown = Nie udało się pokazać powiadomienia na tym urządzeniu: { $why }

settings-home-notify = Powiadomienia na stronie głównej
settings-home-notify-description = Rodzaje widoczne na liście na stronie głównej, w liczbie obok „Strona główna” oraz przy dzwonkach na pasku bocznym i na kartach. Powiadomienia wyłączonych rodzajów też są przechowywane. O tym, które docierają na to urządzenie, decyduje „Powiadamiaj na tym urządzeniu”. Wspólne dla wszystkich urządzeń.

settings-notify-done = Ukończono
settings-notify-done-note = Gdy agent skończy odpowiadać
settings-notify-permission = Czeka na Ciebie
settings-notify-permission-note = Gdy prośba o zgodę, pytanie lub plan wymaga Twojej odpowiedzi
settings-notify-idle = Gotowość na prompt
settings-notify-idle-note = Gdy przez jakiś czas po odpowiedzi nie ma nowego promptu
settings-notify-error = Błąd
settings-notify-error-note = Gdy sesja zatrzyma się z powodu błędu

## The agents' defaults

settings-agent-default = Domyślne dla { $agent }
settings-no-effort = Bez Effort
settings-claude-words = domyślny agent domyślny model domyślny Effort Opus Fable Sonnet Haiku
settings-agent-words = domyślny agent model Effort
settings-qwen-words = domyślny agent model Effort bez myślenia
settings-defaults-words = domyślny agent model Effort ceny

settings-default-agent = Ustaw jako domyślnego agenta
settings-default-agent-claude = „+” uruchamia Claude Code. Ta opcja wyłącza się, gdy ustawisz innego domyślnego agenta. Wspólne dla wszystkich urządzeń.
settings-default-agent-other = „+” uruchamia { $agent }, a na serwerze roboczym, na którym nie można używać { $agent }, uruchamia Claude Code. Wyłącz tę opcję, aby wrócić do Claude Code. Wspólne dla wszystkich urządzeń.
settings-defaults-agent = Domyślny agent
settings-defaults-agent-description = Agent, którego uruchamia „+”. Na serwerze roboczym, na którym nie można używać wybranego agenta, uruchamia się Claude Code. Wspólne dla wszystkich urządzeń.
settings-defaults-claude-description = Model i Effort dla nowych sesji Claude Code, uruchamianych z ekranu, przez wtyczkę lub poleceniem gasho-daemon session launch. Jeśli model nie ma wybranego Effort, sesja uruchomi się z najbliższym dostępnym. Po uruchomieniu sesji można przełączyć jej model i Effort w polu wiadomości. Nie dotyczy ponownego otwierania ani forków sesji. Wspólne dla wszystkich urządzeń.
settings-defaults-pick-model = Wybierz model
settings-defaults-models = Modele { $agent }
settings-defaults-price = Wejście ${ $input } · wyjście ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Model dla nowych sesji Claude Code, uruchamianych z ekranu, przez wtyczkę lub poleceniem gasho-daemon session launch. Po uruchomieniu sesji można przełączyć jej model w polu wiadomości. Nie dotyczy ponownego otwierania ani forków sesji. Wspólne dla wszystkich urządzeń.
settings-claude-effort-description = Effort dla nowych sesji Claude Code. Jeśli model go nie ma, sesja uruchomi się z najbliższym dostępnym. Nie dotyczy ponownego otwierania ani forków sesji. Wspólne dla wszystkich urządzeń.
settings-agent-model-description = Model i Effort dla nowych sesji { $agent }, uruchamianych z ekranu, przez wtyczkę lub poleceniem gasho-daemon session launch. Jeśli { $agent } na serwerze roboczym nie ma któregoś z nich, sesja uruchomi się bez niego, a na ekranie pojawi się informacja o tym. Nie dotyczy ponownego otwierania ani forków sesji. Wspólne dla wszystkich urządzeń.
settings-agent-model-description-near = Model i Effort dla nowych sesji { $agent }, uruchamianych z ekranu, przez wtyczkę lub poleceniem gasho-daemon session launch. Jeśli { $agent } na serwerze roboczym nie ma tego modelu, sesja uruchomi się bez niego. Jeśli model nie ma wybranego Effort, zostanie użyty najbliższy. W obu przypadkach na ekranie pojawi się informacja o tym. Nie dotyczy ponownego otwierania ani forków sesji. Wspólne dla wszystkich urządzeń.

settings-model-own = Jak ustawiono w { $agent } na serwerze roboczym
settings-model-not-listed = Nie ma na liście
settings-model-not-anywhere = Nie występuje na liście żadnego serwera roboczego
settings-model-not-on-pro = Niedostępny w planie Pro
settings-more-models = Inne modele
settings-no-fable-on-pro = Na serwerze roboczym z planem Pro nie można używać Fable. Nawet jeśli Fable jest modelem domyślnym, sesje uruchamiają się tam z domyślnym modelem Claude Code.
settings-no-models-yet = Otwórz sesję { $agent }, a będzie tu można wybrać jeden z modeli { $agent }.

settings-claude-effort-own = Uruchamia się zgodnie z ustawieniem Claude Code na serwerze roboczym (effortLevel).
settings-agent-effort-own = Uruchamia się zgodnie z ustawieniem { $agent }.
settings-model-without-effort = { $model } nie ma poziomów Effort.
settings-effort-none = Bez myślenia
settings-effort-none-note = Odpowiada bez myślenia
settings-effort-minimal-note = Odpowiada prawie bez myślenia
settings-effort-ultra-note = Myśli najdłużej i samodzielnie dzieli pracę

settings-default-model-gone = Domyślnego modelu „{ $model }” nie ma na liście { $agent } na żadnym serwerze roboczym. Sesje uruchamiają się zamiast tego z domyślnym modelem { $agent }.
settings-default-effort-without = { $model } nie ma poziomów Effort. Sesje uruchamiają się bez domyślnego Effort „{ $effort }”.
settings-default-effort-near = { $model } nie ma domyślnego Effort „{ $effort }”. Sesje uruchamiają się z najbliższym dostępnym.
settings-default-effort-not-on-model = Domyślnego Effort „{ $effort }” nie można używać z { $model }. Sesje uruchamiają się zamiast tego z domyślnym Effort { $agent }.
settings-default-effort-not-on-any = Domyślnego Effort „{ $effort }” nie można używać z żadnym modelem { $agent }. Sesje uruchamiają się zamiast tego z domyślnym Effort { $agent }.

## サイドバー

settings-sidebar = Pasek boczny
settings-sidebar-value-no-headings = Brak nagłówków worktree
settings-sidebar-value-headings = { $count ->
    [one] { $count } nagłówek worktree
    [few] { $count } nagłówki worktree
    [many] { $count } nagłówków worktree
   *[other] { $count } nagłówków worktree
}
settings-sidebar-value-items = { $count ->
    [one] { $count } pozycja · ukryte: { $hidden }
    [few] { $count } pozycje · ukryte: { $hidden }
    [many] { $count } pozycji · ukryte: { $hidden }
   *[other] { $count } pozycji · ukryte: { $hidden }
}
settings-sidebar-words = nagłówki worktree własne statusy pozycje paska bocznego zmień kolejność więcej narzędzi przywróć pierwotną kolejność

settings-item-look = Wygląd pozycji paska bocznego
settings-item-look-description = Jak wyglądają pozycje u góry paska bocznego, od „Strona główna” do „Ustawienia”. To ustawienie dotyczy tylko tego urządzenia.
settings-item-look-names = Z nazwami
settings-item-look-standard = (domyślnie)
settings-item-look-tiles = Same ikony
settings-item-look-not-saved = Nie udało się zapisać wyglądu pozycji paska bocznego. { $error }
settings-item-look-words = wygląd pozycji paska bocznego z nazwami same ikony kafelki

settings-items = Pozycje paska bocznego
settings-items-description = Przeciągnij lub użyj ↑↓, aby zmienić kolejność. Wyłącz pozycję dodaną przez wtyczkę, aby ukryć ją na pasku bocznym. Nadal będzie dostępna w „Więcej narzędzi”, nad pozycją „Ustawienia”. Wspólne dla wszystkich urządzeń.
settings-items-reset = Przywróć pierwotną kolejność
settings-items-drag = Przeciągnij, aby zmienić kolejność
settings-items-show = Pokaż na pasku bocznym: { $item }
settings-items-of-gasho = Część Gasho
settings-items-of-plugin = Wtyczka { $plugin }
settings-items-of-plugin-hidden = Wtyczka { $plugin } · W „Więcej narzędzi”
settings-items-more = Więcej narzędzi
settings-items-more-holds = { $count ->
    [one] Zawiera { $count } ukrytą pozycję. Zawsze nad pozycją „Ustawienia”
    [few] Zawiera { $count } ukryte pozycje. Zawsze nad pozycją „Ustawienia”
    [many] Zawiera { $count } ukrytych pozycji. Zawsze nad pozycją „Ustawienia”
   *[other] Zawiera { $count } ukrytych pozycji. Zawsze nad pozycją „Ustawienia”
}
settings-items-more-empty = Pojawia się tylko wtedy, gdy są ukryte pozycje
settings-items-last = Zawsze na końcu

settings-headings = Nagłówki worktree
settings-headings-description = Nagłówki używane, gdy worktree na pasku bocznym są pogrupowane według opcji „Własne statusy”. Aby zobaczyć je w tej kolejności, otwórz menu ▤ listy worktree na pasku bocznym i wybierz grupowanie „Własne statusy”. Przeciągnij worktree na nagłówek, aby go tam umieścić. Worktree bez przypisanego nagłówka oraz te, których nagłówek usunięto, są na końcu, pod nagłówkiem „Inne”. Nagłówki i przypisane do nich worktree są wspólne dla wszystkich urządzeń.
settings-headings-count = { $count ->
    [one] { $count } nagłówek
    [few] { $count } nagłówki
    [many] { $count } nagłówków
   *[other] { $count } nagłówków
}
settings-headings-none = Nie ma jeszcze nagłówków. Wszystkie worktree są pod nagłówkiem „Inne”.
settings-headings-add = Dodaj nagłówek
settings-headings-delete = Usuń
settings-headings-too-long = Nazwa nagłówka może mieć do { $max } znaków.
settings-move-up = Przenieś w górę
settings-move-down = Przenieś w dół

## プラグイン

settings-plugins = Wtyczki
settings-plugins-words = ustawienia wtyczek
settings-orchestration-words = orkiestrator role modele dla ról kandydaci Effort dodaj rolę limit prawie wyczerpany limity mocne strony modeli przywróć domyślne

## バージョン

settings-versions = Wersje
settings-versions-words = wersje gasho-hub gasho-daemon gasho-gpui API wtyczek kopiuj aktualizacja
settings-versions-hub = Serwer Gasho (gasho-hub)
settings-versions-build = Kompilacja aplikacji
settings-versions-plugin-api = API wtyczek
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API wtyczek { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Kopiuj wersje
settings-versions-copied = Skopiowano
settings-versions-update = Zaktualizuj do { $version }
settings-versions-newer = Wydano { $version }
settings-versions-open-updates = Otwiera aktualizacje na ekranie „Urządzenia”

## ログ

settings-logs = Dzienniki
settings-logs-words = log dziennik zapis błąd ostrzeżenie eksport
settings-logs-source = Wyświetlany dziennik
settings-logs-level = Poziom
settings-logs-level-all = Wszystkie poziomy
settings-logs-level-info = Informacje i wyższe
settings-logs-level-warn = Ostrzeżenia i wyższe
settings-logs-level-error = Tylko błędy
settings-logs-since = Pierwszy dzień
settings-logs-since-all = Od początku
settings-logs-since-day = Od: { $day }
settings-logs-until = Ostatni dzień
settings-logs-until-all = Do najnowszych
settings-logs-until-day = Do: { $day }
settings-logs-search = Filtruj według słów
settings-logs-refresh = Wczytaj ponownie
settings-logs-export = Eksportuj
settings-logs-offline = Nie można odczytać dziennika, bo nie ma połączenia.
settings-logs-outdated = Aby odczytać dziennik, zaktualizuj: { $programs }
settings-logs-off = Zapisywanie dziennika jest wyłączone w ustawieniach.
settings-logs-unreadable = Nie udało się odczytać dziennika.
settings-logs-no-answer = Nie nadeszła odpowiedź.
settings-logs-none = Brak pasujących wierszy.
settings-logs-empty = Nie ma jeszcze dzienników.
settings-logs-end = Nie ma starszych wpisów.
settings-logs-searched = Jak dotąd brak pasujących wierszy.
settings-logs-search-on = Szukaj dalej
settings-logs-skipped = Wiersze, których nie udało się odczytać: { $count }
settings-logs-saved = Zapisano: { $file }
settings-logs-not-saved = Nie udało się zapisać: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = sprzęt monitor CPU GPU pamięć dysk sieć obciążenie użycie
settings-monitor-every = Aktualizacja co 2 sekundy
settings-monitor-outdated = Zaktualizuj gasho-daemon i serwer Gasho, aby zobaczyć wartości.
settings-monitor-outdated-direct = Zaktualizuj gasho-daemon, aby zobaczyć wartości.
settings-monitor-behind = Aktualizacja jest wstrzymana, gdy okno jest za innym oknem.
settings-monitor-stopped = Aktualizacja się zatrzymała.
settings-monitor-cores = { $count ->
    [one] { $count } rdzeń
    [few] { $count } rdzenie
    [many] { $count } rdzeni
   *[other] { $count } rdzeni
}
settings-monitor-load = Obciążenie { $load }
settings-monitor-disk = Dysk
settings-monitor-network = Sieć
settings-monitor-read = Odczyt { $speed }
settings-monitor-written = Zapis { $speed }
settings-monitor-received = Odebrane { $speed }
settings-monitor-sent = Wysłane { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Maksimum { $speed }
settings-monitor-graph = Ostatnie 5 minut: { $values }
settings-monitor-range = od { $low } do { $high }
settings-monitor-gpus-unreadable = Nie można odczytać wartości GPU
settings-monitor-no-gpu = Brak GPU
settings-monitor-gpu-driver = Nie można odczytać użycia, ponieważ nvidia-smi jest niedostępne
settings-monitor-gpu-permission = Nie można odczytać użycia bez uprawnień
settings-monitor-gpu-unsupported = Nie można odczytać użycia tego GPU
settings-monitor-unreadable = Nie można odczytać
settings-monitor-disk-space-unreadable = Nie można odczytać zajętego miejsca
settings-monitor-disk-speed-unreadable = Nie można odczytać szybkości odczytu i zapisu

## Errors

settings-file-missing = Nie znaleziono pliku ustawień.
settings-not-saved = Nie udało się zapisać: { $error }
settings-refused = Serwer Gasho odmówił.
settings-no-answer = Nie otrzymano odpowiedzi.
