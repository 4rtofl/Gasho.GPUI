# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatyzacje
reactions-automations-list = Wszystkie automatyzacje
reactions-automations-none = Nie ma automatyzacji. Aby ją utworzyć, poproś o to w sesji, na przykład „Gdy PR otrzyma recenzję, uruchom /auto-review-triage”.
reactions-with-chrome = Z Chrome
reactions-with-chrome-tip = Sesje, które uruchamia, mają Claude in Chrome
reactions-draft = Szkic (nie ustalono jeszcze, co i kiedy robi)
reactions-conditions = Warunki: { $conditions }
reactions-folder-undecided = Jeszcze nie ustalono
reactions-prompt = Prompt
reactions-working-server = Działa na
reactions-last-run = Ostatnio
reactions-never-ran = Nigdy

## The list of the Reactions

reactions-new = Nowa Reaction
reactions-group-draft = Szkice
reactions-group-enabled = Aktywne
reactions-group-paused = Wstrzymane
reactions-enabled = Aktywna
reactions-paused = Wstrzymana
reactions-none-yet = Nie ma jeszcze Reactions
reactions-none-yet-how = Wybierz emoji i nazwę, aby utworzyć pierwszą, a potem ustal w jej rozmowie, co ma robić i kiedy.
reactions-older-daemon = Na { $names } działa stary gasho-daemon, więc tamtejszych automatyzacji tu nie widać. Zaktualizuj go, aby zobaczyć je jako Reactions.

## A Reaction and its conversation

reactions-not-found = Nie można znaleźć tej Reaction. Została usunięta albo jej serwer roboczy jest offline.
reactions-chat-preparing = Przygotowywanie rozmowy…
reactions-chat-failed = Nie udało się przygotować rozmowy.
reactions-offline = { $server } jest offline. Po ponownym połączeniu można kontynuować rozmowę.
reactions-intro-draft = W tej rozmowie ustal, co ma robić i kiedy. Napisz na przykład „Gdy recenzja PR w 4rtofl/Gasho.Epic wymaga zmian, uruchom /auto-review-triage w jego worktree”.
reactions-intro = W tej rozmowie możesz zmienić zdarzenie, warunki i prompt albo wstrzymać tę Reaction. Po każdym uruchomieniu pojawi się tu wynik.
reactions-pause = Wstrzymaj
reactions-resume = Wznów
reactions-resume-undecided = Można ją włączyć, gdy będzie ustalone, co ma robić i kiedy
reactions-run-now = Uruchom teraz
reactions-run-undecided = Można ją uruchomić, gdy będzie ustalone, co ma robić i kiedy
reactions-run-needs-pr = Ta Reaction działa w worktree gałęzi PR, więc nie można jej teraz uruchomić bez PR
reactions-run-needs-session = Ta Reaction działa w folderze zatrzymanej sesji, więc nie można jej teraz uruchomić bez takiej sesji
reactions-edit = Zmień nazwę i emoji
reactions-delete-note = Usuwa też rozmowę.

## Its dialog

reactions-new-note = Wybierz emoji i nazwę widoczne na pasku bocznym i na liście. Po utworzeniu ustalisz w rozmowie, co ma robić i kiedy.
reactions-edit-note = Zmień emoji i nazwę widoczne na pasku bocznym i na liście.
reactions-emoji = Emoji ikony
reactions-no-emoji = Bez emoji (inicjały nazwy)
reactions-create = Utwórz
reactions-creating = Tworzenie…
reactions-name-empty = Podaj nazwę.
reactions-name-long = Nazwa może mieć do { $max } znaków.
reactions-name-taken = Na tym serwerze roboczym jest już Reaction o tej nazwie.
reactions-not-created = Nie udało się utworzyć.
reactions-not-run = Nie udało się uruchomić.

## What starts it (src/automation.rs)

reactions-when-review = Gdy PR w { $repo } otrzyma recenzję
reactions-when-checks = Gdy zakończy się CI dla PR w { $repo }
reactions-when-comment-issue = Gdy zgłoszenie w { $repo } otrzyma komentarz
reactions-when-comment-pr = Gdy PR w { $repo } otrzyma komentarz
reactions-when-comment = Gdy zgłoszenie lub PR w { $repo } otrzyma komentarz
reactions-when-review-request = Gdy pojawi się prośba o recenzję PR w { $repo }
reactions-when-days = Co tydzień: { $days } o { $time }
reactions-when-every-day = Codziennie o { $time }
reactions-when-stopped-question = Gdy sesja zatrzyma się z pytaniem
reactions-when-stopped-ended = Gdy sesja zakończy turę
reactions-when-stopped-either = Gdy sesja zatrzyma się z pytaniem lub zakończy turę
reactions-when-stopped = Gdy sesja się zatrzyma
reactions-when-unknown = Wyzwalacz, którego ta wersja Gasho nie potrafi odczytać
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Worktree gałęzi PR
reactions-folder-of-stopped = Folder zatrzymanej sesji

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = recenzja od { $author }
reactions-if-approved = zatwierdzono
reactions-if-changes-requested = poproszono o zmiany
reactions-if-commented = skomentowano
reactions-if-verdict = werdykt: { $state }
reactions-if-body = tekst zawiera „{ $body }”
reactions-if-success = CI zakończone powodzeniem
reactions-if-failure = CI zakończone niepowodzeniem
reactions-if-result = wynik: { $state }
reactions-if-comment-by = komentarz od { $author }
reactions-requested-of = prośba do { $reviewer }
reactions-requested-of-me = prośba do Ciebie
reactions-pr-of = PR od { $author }
reactions-if-session-in = sesja w { $folder }
reactions-if-question = pytanie zawiera „{ $body }”
reactions-if-last-reply = ostatnia odpowiedź zawiera „{ $body }”
reactions-if-question-or-reply = pytanie lub ostatnia odpowiedź zawiera „{ $body }”

## The event that ran it

reactions-event-review = Recenzja
reactions-event-checks = Koniec CI
reactions-event-comment = Komentarz
reactions-event-review-request = Prośba o recenzję
reactions-event-question = Pytanie w sesji
reactions-event-turn-ended = Koniec tury
reactions-event-stopped = Zatrzymanie sesji
reactions-event-schedule = Harmonogram: { $time }
reactions-event-manual = Uruchomiono ręcznie
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = zatwierdzono
reactions-verdict-changes-requested = poproszono o zmiany
reactions-verdict-commented = skomentowano
reactions-result-success = powodzenie
reactions-result-failure = niepowodzenie

## What came of a run

reactions-skipped-no-worktree = Pominięto, bo nie ma worktree
reactions-skipped-daily-limit = Pominięto, bo osiągnięto dzienny limit
reactions-not-started = Nie udało się uruchomić
reactions-running = Działa
reactions-no-reply = Brak tekstu odpowiedzi
reactions-open-session = Otwórz sesję
reactions-session-ended = Sesja zakończona

## The records of the runs

reactions-history = Historia
reactions-history-note = Co zrobiły Reactions przy każdym uruchomieniu
reactions-filter-automations = Filtruj według nazwy lub zdarzenia
reactions-filter = Filtruj według nazwy lub zdarzenia
reactions-runs = { $count ->
    [one] { $count } uruchomienie
    [few] { $count } uruchomienia
    [many] { $count } uruchomień
   *[other] { $count } uruchomień
}
reactions-no-runs = Nie ma jeszcze uruchomień.
reactions-runs-shown = Wyświetlono { $shown } z { $total }
reactions-runs-more = Pokaż jeszcze { $count }
reactions-column-time = Czas
reactions-column-automation = Automatyzacja
reactions-column-event = Zdarzenie
reactions-column-result = Wynik
reactions-sort-none = Sortowanie: domyślne
reactions-sort-time = Sortowanie: czas
reactions-sort-automation = Sortowanie: automatyzacja
reactions-sort-reaction = Sortowanie: Reaction
reactions-name-deleted = { $name } (usunięta)
reactions-history-not-loaded = Nie udało się wczytać historii.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Zdarzenie:{ " " }
reactions-post-skipped = Pominięto
reactions-post-done = Ukończono
reactions-post-working = Pracuje…
reactions-post-no-reply = Brak tekstu odpowiedzi.
