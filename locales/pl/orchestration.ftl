# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orkiestracja

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Ta sesja zostanie orkiestratorem: będzie zlecać pracę sesjom innych agentów i modeli oraz zbierać ich wyniki w całość.
orchestration-commander-model = Model orkiestratora
orchestration-launch = Uruchom z orkiestracją…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } w { $agent }
orchestration-limit-of-account = { $limit } w { $agent } ({ $account })
orchestration-limit-of-model = Limit { $model }
orchestration-reached = { $limit } został wyczerpany.
orchestration-used = { $limit } jest wykorzystany w { $percent }%.
orchestration-near = { $limit } jest prawie wyczerpany.
orchestration-as-reached = { $limit } został wyczerpany
orchestration-as-used = { $limit } był wykorzystany w { $percent }%
orchestration-as-near = { $limit } był prawie wyczerpany
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Został już zresetowany.
orchestration-stays-once-usable = Tę rozmowę będzie można kontynuować po przywróceniu dostępu
orchestration-stays-after-reset = Tę rozmowę będzie można kontynuować po zresetowaniu limitu
orchestration-stays = Można dalej pracować w tej rozmowie
orchestration-not-switched = „Nie przełączaj”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Przekazanie orkiestracji
orchestration-handoff-about = Przycisk „Przekaż” sprawia, że wybrany model staje się nowym orkiestratorem. Przejmuje on postęp kroków i trwającą pracę, a potem ją kontynuuje. Ta rozmowa pozostaje.
orchestration-handoff-none = Obecnie żaden model nie może przejąć orkiestracji: każdy jest niedostępny albo prawie wyczerpał swój limit. Ta rozmowa pozostaje.
orchestration-handoff-best = Zalecany
orchestration-handoff-keep = Nie przełączaj
orchestration-handoff-go = Przekaż
orchestration-handoff-going = Przekazywanie…
orchestration-handoff-failed = Nie udało się. Spróbuj ponownie.
orchestration-handoff-notice = Przekazywanie z sesji „{ $session }”: { $says }
orchestration-rerouted = Przełączono z { $from } na { $to }
orchestration-trust = Zaufanie do folderu
orchestration-trust-asks = Zaufać temu folderowi i uruchomić „{ $name }”?
orchestration-trust-about = Jeśli mu zaufasz, Claude Code będzie móc odczytywać i zapisywać pliki w tym folderze oraz uruchamiać polecenia. Ustawienia i hooki z folderu mogą działać bez pytania. Claude Code zapamięta ten wybór i nie zapyta ponownie.
orchestration-trust-changed = Ostrzeżenia od Claude Code się zmieniły, więc folder nie jest jeszcze zaufany. Sprawdź nowe ostrzeżenia i odpowiedz ponownie.
orchestration-trust-refusing = „Nie ufaj”: zadanie się nie uruchomi, a orkiestrator się o tym dowie
orchestration-trust-refuse = Nie ufaj
orchestration-trust-go = Zaufaj i uruchom
orchestration-trust-going = Uruchamianie…
orchestration-trust-notice = Zaufanie do folderu zadania „{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = Nie zainstalowano { $agent }
orchestration-logged-out = Nie zalogowano do { $agent }
orchestration-untold = Nie udało się sprawdzić stanu { $agent }
orchestration-no-account = Nie ma takiego połączenia API

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } rola · { $changed }
    [few] { $count } role · { $changed }
    [many] { $count } ról · { $changed }
   *[other] { $count } ról · { $changed }
}
orchestration-value-built-in = wbudowane ustawienia
orchestration-value-changed = zmieniono
orchestration-needs-update = Wymaga aktualizacji
orchestration-old-hub = Potrzebny jest serwer Gasho (gasho-hub), który potrafi przechowywać te ustawienia. Zaktualizuj gasho-hub, aby zmieniać je tutaj.
orchestration-old-daemon = Na żadnym serwerze roboczym nie ma gasho-daemon, który obsługuje te ustawienia. Zaktualizuj gasho-daemon, aby zmieniać je tutaj.
orchestration-not-saved-yet = To, co widać tutaj, nie zostało jeszcze zapisane. Inne Twoje urządzenia i gasho-daemon nadal używają poprzednich ustawień.
orchestration-not-kept = Nie udało się zapisać: { $why }
orchestration-discard = Odrzuć zmiany
orchestration-save-again = Zapisz ponownie
orchestration-reset = Przywróć domyślne
orchestration-reset-ask = Usunąć wszystkie ustawienia orkiestracji i przywrócić wbudowane? Dodane role i zmienione opisy mocnych stron modeli też zostaną usunięte.
orchestration-reset-confirm = Przywróć wbudowane ustawienia

## Its orchestrator

orchestration-commander = Orkiestrator
orchestration-commander-about = Model wstępnie wybrany po włączeniu opcji „Orkiestracja” na ekranie uruchamiania
orchestration-commander-none = Nie ustawiono (wybór na ekranie uruchamiania)
orchestration-own-model = Model domyślny
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (połączenie API)
orchestration-api-of = Połączenie API dla { $agent }

## Its roles

orchestration-roles = Modele dla ról
orchestration-roles-about = Role to rodzaje pracy, którą zleca orkiestrator. Rolę przejmuje pierwszy dostępny kandydat z listy, licząc od góry. Wspólne dla wszystkich urządzeń.
orchestration-role = Rola
orchestration-role-model = Model
orchestration-role-and-model = Rola i model
orchestration-role-own = Własna
orchestration-role-changed = Zmieniono
orchestration-role-no-model = Obecnie żaden model nie jest dostępny
orchestration-role-others = i jeszcze { $count }
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon odczytuje listę modeli { $agent }, gdy po raz pierwszy zleca mu pracę
orchestration-unread-short = Jeszcze nie wiadomo, czy jest dostępny
orchestration-role-reset = Zresetuj tę rolę
orchestration-role-delete = Usuń tę rolę
orchestration-candidate-add = Dodaj model…
orchestration-candidate-remove = Usuń z kandydatów
orchestration-role-new = Dodaj rolę
orchestration-role-new-name = Nazwa roli (np. Tłumaczenie)
orchestration-role-new-model = Model…
orchestration-role-new-add = Dodaj
orchestration-role-no-name = Podaj nazwę roli.
orchestration-role-there = Rola „{ $name }” już istnieje.
orchestration-role-pick-model = Wybierz model dla roli.
orchestration-role-too-many = Zmienionych i dodanych ról może być łącznie najwyżej { $max }.

## The Effort of a role

orchestration-effort-recommended = Zalecany
orchestration-effort-recommended-of = Zalecany ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Stały
orchestration-effort-as-role = Jak w roli
orchestration-effort-fixed-about = Zawsze używany jest ten poziom, niezależnie od decyzji orkiestratora, albo najbliższy, jeśli model go nie ma.
orchestration-effort-about = Orkiestrator dobiera poziom do trudności pracy.
orchestration-effort-usual-about = Zwykle { $usual }. Orkiestrator może dostosować poziom do pracy.
orchestration-effort-range-about = Zwykle { $usual }, a przy trudnej pracy { $hard }. Orkiestrator może zmienić poziom.

## What the models are good at

orchestration-models = Mocne strony modeli
orchestration-models-about = Orkiestrator czyta to, gdy wybiera model do pracy. Wspólne dla wszystkich urządzeń.
orchestration-models-others = Inne modele ({ $count })
orchestration-models-none = Nic jeszcze nie wpisano
orchestration-tags = Mocne strony (oddzielone przecinkami)
orchestration-tags-example = Przykład: szybkość, analiza
orchestration-tags-too-many = Mocnych stron może być najwyżej { $max }.
orchestration-tag-too-long = Każda mocna strona może mieć do { $max } znaków.
orchestration-note = Notatki
orchestration-note-example = Przykład: dobrze recenzuje kod w języku Rust
orchestration-model-reset = Przywróć wbudowane
orchestration-model-clear = Wyczyść

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Gdy limit jest prawie wyczerpany
orchestration-limits-about = Jaką część limitu można wykorzystać, zanim praca przejdzie do innego modelu, aby się nie zatrzymała. Zlecona praca przełącza się automatycznie, a w przypadku orkiestratora najpierw pojawia się prośba o potwierdzenie. Wspólne dla wszystkich urządzeń.
orchestration-limits-worker = Zlecona praca
orchestration-limits-worker-about = Po wykorzystaniu tej części praca automatycznie przechodzi do następnego kandydata do tej roli
orchestration-limits-commander-about = Po wykorzystaniu tej części w rozmowie pojawia się pytanie, czy przekazać orkiestrację innemu modelowi
orchestration-limits-default = { $share }% (domyślnie)
