# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatizace
reactions-automations-list = Všechny automatizace
reactions-automations-none = Nejsou žádné automatizace. Vytvoříte je tak, že o ně požádáte v relaci, například: „Když PR dostane review, spusť /auto-review-triage.“
reactions-with-chrome = S Chromem
reactions-with-chrome-tip = Relace, které spouští, mají Claude in Chrome
reactions-draft = Koncept (zatím není určeno, co a kdy má dělat)
reactions-conditions = Podmínky: { $conditions }
reactions-folder-undecided = Zatím neurčeno
reactions-prompt = Prompt
reactions-working-server = Běží na
reactions-last-run = Naposledy
reactions-never-ran = Nikdy

## The list of the Reactions

reactions-new = Nová Reaction
reactions-group-draft = Koncepty
reactions-group-enabled = Aktivní
reactions-group-paused = Pozastavené
reactions-enabled = Aktivní
reactions-paused = Pozastavená
reactions-none-yet = Zatím žádné Reactions
reactions-none-yet-how = Vyberte emoji a název a vytvořte ji. V její konverzaci pak určíte, co a kdy má dělat.
reactions-older-daemon = Na těchto pracovních serverech je gasho-daemon zastaralý, takže se jejich automatizace tady nezobrazují: { $names }. Po aktualizaci je uvidíte jako Reactions.

## A Reaction and its conversation

reactions-not-found = Tuto Reaction nelze najít. Buď byla smazána, nebo je její pracovní server offline.
reactions-chat-preparing = Připravuje se konverzace…
reactions-chat-failed = Konverzaci se nepodařilo připravit.
reactions-offline = Pracovní server { $server } je offline. Až se připojí, můžete v konverzaci pokračovat.
reactions-intro-draft = V této konverzaci určete, co a kdy má dělat. Napište třeba: „Když review u PR v 4rtofl/Gasho.Epic požaduje změny, spusť v jeho worktree /auto-review-triage.“
reactions-intro = V této konverzaci můžete změnit její událost, podmínky a prompt nebo ji pozastavit. Po každém spuštění se sem zapíše, co udělala.
reactions-pause = Pozastavit
reactions-resume = Obnovit
reactions-resume-undecided = Zapnout ji půjde, až bude určeno, co a kdy má dělat
reactions-run-now = Spustit teď
reactions-run-undecided = Spustit ji půjde, až bude určeno, co a kdy má dělat
reactions-run-needs-pr = Tato Reaction běží ve worktree větve PR, takže ji teď bez PR nelze spustit
reactions-run-needs-session = Tato Reaction běží ve složce zastavené relace, takže ji teď bez takové relace nelze spustit
reactions-edit = Změnit název a emoji
reactions-delete-note = Smaže se i její konverzace.

## Its dialog

reactions-new-note = Vyberte emoji a název, které se zobrazí v bočním panelu a v seznamu. Co a kdy má dělat, určíte po vytvoření v její konverzaci.
reactions-edit-note = Změňte emoji a název zobrazené v bočním panelu a v seznamu.
reactions-emoji = Emoji ikony
reactions-no-emoji = Bez emoji (iniciály názvu)
reactions-create = Vytvořit
reactions-creating = Vytváří se…
reactions-name-empty = Zadejte název.
reactions-name-long = Název může mít nejvýše { $max } znaků.
reactions-name-taken = Na tomto pracovním serveru už Reaction s tímto názvem je.
reactions-not-created = Vytvoření se nezdařilo.
reactions-not-run = Spuštění se nezdařilo.

## What starts it (src/automation.rs)

reactions-when-review = Když PR v { $repo } dostane review
reactions-when-checks = Když u PR v { $repo } skončí CI
reactions-when-comment-issue = Když issue v { $repo } dostane komentář
reactions-when-comment-pr = Když PR v { $repo } dostane komentář
reactions-when-comment = Když issue nebo PR v { $repo } dostane komentář
reactions-when-review-request = Když si někdo vyžádá review PR v { $repo }
reactions-when-days = Týdně ({ $days }) v čase { $time }
reactions-when-every-day = Každý den v čase { $time }
reactions-when-stopped-question = Když se relace zastaví s otázkou
reactions-when-stopped-ended = Když relace dokončí kolo
reactions-when-stopped-either = Když se relace zastaví s otázkou nebo dokončí kolo
reactions-when-stopped = Když se relace zastaví
reactions-when-unknown = Spouštěč, který tato verze Gasho neumí přečíst
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Worktree větve PR
reactions-folder-of-stopped = Složka zastavené relace

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = review od uživatele { $author }
reactions-if-approved = schváleno
reactions-if-changes-requested = požadovány změny
reactions-if-commented = okomentováno
reactions-if-verdict = verdikt: { $state }
reactions-if-body = text obsahuje „{ $body }“
reactions-if-success = kontroly prošly
reactions-if-failure = kontroly selhaly
reactions-if-result = výsledek: { $state }
reactions-if-comment-by = komentář od uživatele { $author }
reactions-requested-of = vyžádáno od uživatele { $reviewer }
reactions-requested-of-me = vyžádáno od vás
reactions-pr-of = PR uživatele { $author }
reactions-if-session-in = relace ve složce { $folder }
reactions-if-question = otázka obsahuje „{ $body }“
reactions-if-last-reply = poslední odpověď obsahuje „{ $body }“
reactions-if-question-or-reply = otázka nebo poslední odpověď obsahuje „{ $body }“

## The event that ran it

reactions-event-review = Review
reactions-event-checks = Dokončení CI
reactions-event-comment = Komentář
reactions-event-review-request = Žádost o review
reactions-event-question = Otázka v relaci
reactions-event-turn-ended = Dokončení kola
reactions-event-stopped = Zastavení relace
reactions-event-schedule = Naplánováno: { $time }
reactions-event-manual = Spuštěno ručně
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = schváleno
reactions-verdict-changes-requested = požadovány změny
reactions-verdict-commented = okomentováno
reactions-result-success = úspěch
reactions-result-failure = selhání

## What came of a run

reactions-skipped-no-worktree = Přeskočeno, protože chybí worktree
reactions-skipped-daily-limit = Přeskočeno, protože byl dosažen denní limit
reactions-not-started = Spuštění se nezdařilo
reactions-running = Běží
reactions-no-reply = Bez textu odpovědi
reactions-open-session = Otevřít relaci
reactions-session-ended = Relace skončila

## The records of the runs

reactions-history = Historie
reactions-history-note = Co Reactions udělaly při každém spuštění
reactions-filter-automations = Filtrovat podle názvu nebo události
reactions-filter = Filtrovat podle názvu nebo události
reactions-runs = { $count } spuštění
reactions-no-runs = Zatím žádná spuštění.
reactions-runs-shown = Zobrazeno { $shown } z { $total }
reactions-runs-more = Zobrazit další ({ $count })
reactions-column-time = Čas
reactions-column-automation = Automatizace
reactions-column-event = Událost
reactions-column-result = Výsledek
reactions-sort-none = Řazení: výchozí pořadí
reactions-sort-time = Řazení: čas
reactions-sort-automation = Řazení: automatizace
reactions-sort-reaction = Řazení: Reaction
reactions-name-deleted = { $name } (smazáno)
reactions-history-not-loaded = Historii se nepodařilo načíst.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Událost:{ " " }
reactions-post-skipped = Přeskočeno
reactions-post-done = Hotovo
reactions-post-working = Pracuje…
reactions-post-no-reply = Odpověď nemá žádný text.
