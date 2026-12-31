# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Domyślny ({ $model })
composer-model-default-note = Domyślny (zalecany) model Claude Code
composer-model-opus-note = Do złożonej pracy i codziennych zadań
composer-model-fable-note = Do najtrudniejszych problemów
composer-model-sonnet-note = Wydajny w prostych zadaniach
composer-model-haiku-note = Najszybsze odpowiedzi na krótkie pytania
composer-model-now = Bieżący model
composer-model-api-note = Model połączenia API (nie można go przełączyć)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Inne modele
composer-switches-on-send = Przełączy się przy wysyłaniu
composer-switches-on-send-simplify = Przełączy się przy wysyłaniu (Uproszczone odpowiedzi: włączone)
composer-switches-on-send-to = Przy wysyłaniu przełączy się na { $names }
composer-effort-low = Stawia na szybkość
composer-effort-medium = Standardowy
composer-effort-high = Myśli uważnie
composer-effort-xhigh = Myśli jeszcze uważniej
composer-effort-max = Myśli najuważniej, jak potrafi
composer-effort-and-ultracode = Effort i Ultracode
composer-tools-heading = Narzędzia
composer-tools-both = Ultracode i Fast
composer-tools-simplify = Uproszczone odpowiedzi
composer-tools-simplify-on = Uproszczone odpowiedzi (włączone)
composer-tools-goal = Cel
composer-tools-goal-about = Następna wiadomość stanie się celem

## The message box

composer-placeholder = Napisz prompt dla agenta…
composer-chat-placeholder = Napisz wiadomość…
composer-read-only = Do tej sesji nie można pisać z Gasho
composer-shell = Powłoka
composer-shell-tip = Tekst zaczynający się od „!” jest wykonywany jako polecenie powłoki, w trybie powłoki Claude Code
composer-send = Wyślij
composer-send-run = Uruchom
composer-send-schedule = Zaplanuj
composer-send-stop = Zatrzymaj (Esc)
composer-session-starting = Oczekiwanie na uruchomienie sesji…
composer-session-ended = Ta sesja jest zakończona

## The line under the message box

composer-hint-send = { $keys }: wyślij
composer-hint-run = { $keys }: uruchom polecenie powłoki
composer-hint-break = { $keys }: nowy wiersz
composer-hint-not-started-here = Tej sesji nie uruchomiono z Gasho, więc nie można do niej pisać
composer-too-long = Wiadomość jest za długa. Może mieć do 20{ "\u00A0" }000 znaków.
composer-waiting-to-send = { $count ->
    [one] { $count } wiadomość czeka na wysłanie. Zostanie wysłana po zakończeniu pracy.
    [few] { $count } wiadomości czekają na wysłanie. Zostaną wysłane po kolei po zakończeniu pracy.
    [many] { $count } wiadomości czeka na wysłanie. Zostaną wysłane po kolei po zakończeniu pracy.
   *[other] { $count } wiadomości czeka na wysłanie. Zostaną wysłane po kolei po zakończeniu pracy.
}
composer-waiting-elsewhere = Na tę prośbę nie można odpowiedzieć z Gasho. Odpowiedz w terminalu lub oficjalnej aplikacji.
composer-unsent = Utracono połączenie, więc nie wiadomo, czy ostatni prompt dotarł.
composer-unsent-put-back = Przywróć do pola wiadomości
composer-unsent-put-back-of = Przywróć do pola wiadomości (pozostało: { $count })
composer-session-no-model = W tej sesji nie można przełączyć modelu.
composer-session-no-effort = W tej sesji nie można zmienić Effort.
composer-session-no-ultracode = W tej sesji nie można używać Ultracode.
composer-session-no-fast = W tej sesji nie można używać Fast.
composer-model-no-model = Bieżącego modelu nie można przełączyć.
composer-model-no-effort = W bieżącym modelu nie można zmienić Effort.
composer-model-no-ultracode = Z bieżącym modelem nie można używać Ultracode.
composer-model-no-fast = Z bieżącym modelem nie można używać Fast.

## Attachments (src/attachment.rs)

composer-attach = Dołącz pliki
composer-plus-tip = Dołącz pliki i nie tylko
composer-drop = Upuść, aby dołączyć
composer-attach-not-to-shell = Do polecenia powłoki nie można dołączać plików
composer-attach-shell = Do polecenia powłoki nie można dołączać plików.
composer-attach-shell-remove = Do polecenia powłoki nie można dołączać plików. Usuń załączniki.
composer-attach-too-many = { $count ->
    [one] Można dołączyć tylko { $count } plik
    [few] Można dołączyć najwyżej { $count } pliki
    [many] Można dołączyć najwyżej { $count } plików
   *[other] Można dołączyć najwyżej { $count } plików
}
composer-attach-too-large = { $name } ma ponad { $size } MB
composer-attach-too-large-together = Załączniki mogą mieć łącznie do { $size } MB
composer-attach-too-large-to-send = Załączniki mogą mieć łącznie do { $size } MB.
composer-attach-unreadable = Nie udało się odczytać { $name }: { $error }
composer-attach-folder = Nie można dołączyć { $name }, ponieważ to folder
composer-attach-not-a-file = Nie można dołączyć { $name }, ponieważ to nie jest zwykły plik
composer-attach-problems = { $first } (i jeszcze { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] Wysłano { $count } prompt
    [few] Wysłano { $count } prompty
    [many] Wysłano { $count } promptów
   *[other] Wysłano { $count } promptów
}
composer-waiting-cancel = Anuluj
composer-waiting-sending = Wysyłanie…
composer-waiting-until-done = Zostanie wysłany po zakończeniu pracy
composer-waiting-until-done-turn = Zostanie wysłany po zakończeniu pracy · będzie turą { $turn }
composer-waiting-for-step = Dotrze po bieżącym kroku · nie można anulować
composer-waiting-until-step = Dotrze po bieżącym kroku
composer-waiting-for-answer = Dotrze, gdy odpowiesz na prośbę
composer-waiting-to-join = Dołączy do pracy nad poprzednim promptem

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Zaplanuj wiadomość
composer-schedule-at = { $date }, { $hour }:{ $minute }
composer-schedule-sending = Wysyłka: { $time } ({ $left })
composer-schedule-soon = lada chwila
composer-schedule-in-minutes = za { $count } min
composer-schedule-in-hours = za { $count } h
composer-schedule-in-hours-minutes = za { $hours } h { $minutes } min
composer-schedule-in-days = { $count ->
    [one] za { $count } dzień
    [few] za { $count } dni
    [many] za { $count } dni
   *[other] za { $count } dni
}
composer-schedule-in-days-hours = { $days ->
    [one] za { $days } dzień { $hours } h
    [few] za { $days } dni { $hours } h
    [many] za { $days } dni { $hours } h
   *[other] za { $days } dni { $hours } h
}
composer-schedule-sends-note = { $sending }. Nastąpi nawet wtedy, gdy ten ekran będzie zamknięty.
composer-schedule-failed = Nie udało się wysłać wiadomości zaplanowanej na { $time }
composer-schedule-change = Zmień
composer-schedule-cancel = Anuluj
composer-schedule-dismiss = Usuń
composer-schedule-no-files = Nie można zaplanować wiadomości z załącznikami. Usuń je albo nie planuj wysyłki.
composer-schedule-no-goal = Nie można zaplanować celu. Wyłącz Cel albo nie planuj wysyłki.
composer-schedule-past = Wybrany czas wysłania już minął. Wybierz inny.
composer-schedule-not-kept = Nie udało się zaplanować.
composer-schedule-not-canceled = Nie udało się anulować.
composer-schedule-heading = Zaplanuj wiadomość
composer-schedule-edit-heading = Zmień czas wysłania
composer-schedule-time = Godzina
composer-schedule-pick-later = Nie można wybrać czasu, który już minął.
composer-schedule-confirm = Potwierdź
composer-schedule-not-changed = Nie udało się zmienić czasu.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Tura { $turn } · { $heading }
composer-next-if-stopped = Jeśli zatrzymasz bez odpowiedzi, następny będzie pierwszy z wysłanych promptów
composer-next-if-denied = Jeśli odmówisz, następny będzie pierwszy z wysłanych promptów

## A permission request

composer-permission-heading = Prośba o zgodę
composer-permission-input = Dane wejściowe
composer-permission-allow = Zezwól
composer-permission-always = Zawsze zezwalaj ({ $what })
composer-permission-always-tip = Od teraz zezwala bez pytania: { $what }
composer-permission-deny = Odmów
composer-permission-deny-claude = Claude przerywa pracę i czeka na następny prompt
composer-permission-deny-agent = Informuje { $agent } o odmowie, a { $agent } na nią reaguje
composer-permission-old-daemon = Nie można odpowiedzieć z Gasho, ponieważ gasho-daemon na tym serwerze roboczym jest za stary. Odpowiedz w terminalu lub oficjalnej aplikacji.

## A question

composer-question-from = Pytanie od { $agent }
composer-question-many = Możesz wybrać dowolną liczbę odpowiedzi
composer-question-as-message = Na to pytanie nie można odpowiedzieć bezpośrednio z Gasho. Gdy odpowiesz, pytanie w terminalu zostanie zamknięte, a odpowiedź trafi do Claude jako następna wiadomość.
composer-question-answered = Odpowiedzi: { $answered } z { $total }
composer-question-sent = Wysłano
composer-question-answer = Odpowiedz
composer-question-answer-all = Odpowiedz na wszystkie pytania
composer-question-stop = Zatrzymaj bez odpowiedzi
composer-question-stop-claude = Zatrzymuje pracę Claude bez odpowiadania na pytanie. Claude czeka na następny prompt.
composer-question-stop-agent = Wraca do { $agent } bez odpowiedzi
composer-question-bubble = ✋ Pytanie

## A question to answer in the terminal

composer-terminal-badge = Odpowiedz w terminalu
composer-terminal-expired = Upłynął czas na odpowiedź, więc na to pytanie nie można już odpowiedzieć z Gasho. Odpowiedz w terminalu.
composer-terminal-undelivered = To pytanie nie dotarło do Gasho, więc nie można stąd na nie odpowiedzieć. Odpowiedz w terminalu.
composer-terminal-unanswerable = Na to pytanie nie można już odpowiedzieć z Gasho. Odpowiedz w terminalu.
composer-terminal-attach = Uruchom to polecenie na serwerze roboczym, aby otworzyć terminal tej sesji (wyjście: Ctrl+]).
composer-terminal-list = Uruchom to polecenie na serwerze roboczym, aby wyświetlić listę terminali sesji.
composer-terminal-pick = Znajdź na liście nazwę odpowiadającą folderowi tej sesji ({ $folder }) i otwórz terminal poleceniem { $command } (wyjście: Ctrl+]).
composer-terminal-pick-command = gasho-daemon attach <nazwa>
composer-open-official-app = Otwórz w oficjalnej aplikacji

## A plan to approve

composer-plan-heading = Zatwierdzenie planu
composer-plan-question = { $agent } ma gotowy plan. Realizować go?
composer-plan-auto = Tak, w trybie auto
composer-plan-edits = Tak, z zatwierdzaniem każdej edycji
composer-plan-edits-tip = Prosi o zgodę przy każdej edycji pliku
composer-plan-revise = Napisz, co zmienić
composer-plan-send = Wyślij
composer-plan-stop = Zatrzymaj
composer-plan-stop-tip = Zatrzymuje pracę Claude bez zatwierdzania planu. Claude czeka na następny prompt.

## The work running in the background

composer-background-heading = Działa w tle
composer-background-show = Pokaż listę tego, co działa w tle
composer-background-hide = Ukryj listę tego, co działa w tle
composer-background-stop = Zatrzymaj
composer-background-stop-tip = Zatrzymuje to na liście zadań Claude Code. Claude dowie się o zatrzymaniu.
composer-background-stop-all = Zatrzymaj wszystko
composer-background-stop-all-tip = Zatrzymuje wszystko, co działa w tle
composer-background-stopping = Zatrzymywanie…

## A paused session coming back

composer-resuming = Wznawianie { $agent }.
composer-not-resumed = Nie udało się wznowić: { $error }
composer-resume-again = Spróbuj ponownie
