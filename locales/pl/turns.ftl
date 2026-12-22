# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Ukończono
turns-state-ask = Pytanie
turns-state-wait = Czeka
turns-state-working = Pracuje
turns-state-progress = W toku
turns-state-post = Wpis

## What the message box says while it is empty

turns-placeholder-reaction = Napisz, co ma robić i kiedy
turns-placeholder-next = Wyślij kolejny prompt
turns-placeholder-next-number = Wysłanie rozpocznie turę { $turn } i przeniesie do najnowszej
turns-placeholder-interrupt = Wyślij prompt w trakcie pracy
turns-placeholder-interrupt-number = Prompt trafi do pracy trwającej w turze { $turn }
turns-placeholder-after-work = Prompt do wysłania po tej pracy
turns-placeholder-after-work-number = Wysłanie rozpocznie turę { $turn } po tej pracy

## The button to the latest turn, over the message box

turns-latest = Wróć do najnowszej (tura { $turn })
turns-latest-working = Trwa tura { $turn } · Pokaż
turns-latest-waiting = Tura { $turn } czeka na Ciebie · Pokaż
turns-latest-ask = Tura { $turn }: pytanie do Ciebie · Pokaż
turns-latest-done = Ukończono turę { $turn } · Pokaż

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count ->
    [one] { $count } wcześniejsza
    [few] { $count } wcześniejsze
    [many] { $count } wcześniejszych
   *[other] { $count } wcześniejszych
}
turns-preview = Tura { $turn } · { $from } → { $to }
turns-preview-state = Tura { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Ty: { $prompt }

## The list of the turns

turns-list = Lista
turns-list-all = { $count ->
    [one] { $count } tura, od najnowszej
    [few] { $count } tury, od najnowszej
    [many] { $count } tur, od najnowszej
   *[other] { $count } tur, od najnowszej
}
turns-list-found = { $count ->
    [one] { $count } tura
    [few] { $count } tury
    [many] { $count } tur
   *[other] { $count } tur
}
turns-list-none = Brak pasujących tur
turns-list-gap = — Przerwa od { $from } do { $to }

## A turn's page

turns-heading = Tura { $turn } · Ty
turns-heading-at = Tura { $turn } · Ty · { $time }
turns-heading-post = Tura { $turn } · Uruchomiono { $name } · { $time }
turns-post-event = Zdarzenie: { $event }
turns-post-ran = Uruchomiono { $name }
turns-answers-ask = Odpowiedź na pytanie z tury { $turn }
turns-answered-by = Twoja odpowiedź: „{ $prompt }” (tura { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Dodano
turns-added-at = Dodano · otrzymano o { $time }
turns-stop-hook = Kontynuacja przez hook Stop
turns-steps-hidden = Nie pokazano: { $said ->
    [one] { $said } wiadomość pośrednia
    [few] { $said } wiadomości pośrednie
    [many] { $said } wiadomości pośrednich
   *[other] { $said } wiadomości pośrednich
} i { $tools ->
    [one] { $tools } wywołanie narzędzia
    [few] { $tools } wywołania narzędzia
    [many] { $tools } wywołań narzędzia
   *[other] { $tools } wywołań narzędzia
}
turns-steps-show = Pokaż
turns-steps-hide = Ukryj

## A turn just sent, or under way

turns-sent-sending = Wysyłanie…
turns-sent-starting = Rozpoczynanie pracy…
turns-working-tool = Pracuje · wywołanie narzędzia nr { $call }
turns-answer-comes = Odpowiedź pojawi się tutaj po zakończeniu pracy.
turns-waiting = Czeka na Ciebie
turns-waiting-tip = Odpowiedz w polu wiadomości

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Zezwolono: { $what }
turns-answer-always = Zezwolono na stałe: { $what }
turns-answer-deny = Odmówiono: { $what }
turns-answer-question = Odpowiedziano na pytanie: { $what }
turns-answer-approve = Zatwierdzono plan
turns-answer-revise = Poproszono o zmiany w planie: { $what }

## Skills

turns-skill = Umiejętność
turns-skill-started = Uruchomiono { $skill }
turns-skills-used = Użyte umiejętności
turns-skill-by-person = Wpisana przez Ciebie
turns-skill-by-claude = Użyta przez Claude
turns-skill-args = Argumenty
turns-skill-tools = { $count ->
    [one] { $count } wywołanie narzędzia podczas jej działania
    [few] { $count } wywołania narzędzia podczas jej działania
    [many] { $count } wywołań narzędzia podczas jej działania
   *[other] { $count } wywołań narzędzia podczas jej działania
}
turns-skill-using = Używa { $skill }
turns-skill-using-since = Używa { $skill } · od { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Generowanie
turns-reply-complete = Ukończono
turns-reply-error = Błąd
turns-reply-cancelled = Przerwano
turns-working-since = Pracuje · od { $time }
turns-reply-haiku = Nagłówek napisany przez Haiku
turns-reply-regenerate = Wygeneruj ponownie
turns-reply-not-regenerated = Nie udało się ponownie wygenerować odpowiedzi: { $error }
turns-reply-not-sent = Nie udało się wysłać promptu.
turns-reply-maybe-sent = Nie wiadomo, czy prompt został wysłany. Jeśli nie ma go w rozmowie, spróbuj ponownie.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP jest włączone w ustawieniach konta
turns-cvp-on = CVP jest włączone

## What the agent does while it works

turns-now = Teraz
turns-awaiting-what = Na co czeka
turns-awaiting-then = Co potem
turns-told = Napisany tekst
turns-activity-empty = Jeszcze nic nie zrobiono
turns-activity-waiting = W gotowości
turns-activity-more = { $count ->
    [one] Jeszcze { $count } krok
    [few] Jeszcze { $count } kroki
    [many] Jeszcze { $count } kroków
   *[other] Jeszcze { $count } kroków
}
turns-activity-less = Pokaż mniej

## Its steps, and the tool calls in them

turns-steps = Kroki
turns-steps-done = Ukończono { $done } z { $count }
turns-waiting-steps = Kroki
turns-waiting-steps-at = Krok { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } wywołanie narzędzia
    [few] { $count } wywołania narzędzia
    [many] { $count } wywołań narzędzia
   *[other] { $count } wywołań narzędzia
}
turns-step-errors = { $count ->
    [one] { $count } błąd
    [few] { $count } błędy
    [many] { $count } błędów
   *[other] { $count } błędów
}
turns-step-running = W trakcie
turns-step-success = Powodzenie
turns-step-error = Błąd
turns-step-stopped = Zatrzymano
turns-step-no-result = Brak wyniku
turns-step-said = Wiadomość pośrednia
turns-step-args = Argumenty
turns-step-no-args = (Brak)

## What runs in the background

turns-background = Działa w tle
turns-background-still = Nadal działa
turns-task-monitor = Monitor
turns-task-agent = Subagent
turns-task-workflow = Przepływ pracy
turns-task-shell = Powłoka
turns-task-since = trwa { $time }
turns-task-stop = Zatrzymaj
turns-task-stopping = Zatrzymywanie…
turns-task-stop-tip = Zatrzymuje to na liście zadań Claude Code, a Claude dowie się o zatrzymaniu
