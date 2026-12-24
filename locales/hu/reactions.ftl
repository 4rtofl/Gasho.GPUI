# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatizálások
reactions-automations-list = Összes automatizálás
reactions-automations-none = Nincs automatizálás. Létrehozni egy munkamenetben lehet, például ezzel a kéréssel: „Ha egy PR-hez véleményezés érkezik, futtasd: /auto-review-triage”.
reactions-with-chrome = Chrome-mal
reactions-with-chrome-tip = Az általa indított munkamenetekben használható a Claude in Chrome
reactions-draft = Piszkozat (még nem dőlt el, mit tegyen és mikor)
reactions-conditions = Feltételek: { $conditions }
reactions-folder-undecided = Még nem dőlt el
reactions-prompt = Utasítás
reactions-working-server = Munkaszerver
reactions-last-run = Utoljára
reactions-never-ran = Még nem futott

## The list of the Reactions

reactions-new = Új Reaction
reactions-group-draft = Piszkozatok
reactions-group-enabled = Aktív
reactions-group-paused = Szünetel
reactions-enabled = Aktív
reactions-paused = Szünetel
reactions-none-yet = Még nincs Reaction
reactions-none-yet-how = A létrehozásához válasszon emojit és nevet, majd a hozzá tartozó beszélgetésben döntse el, mit tegyen és mikor.
reactions-older-daemon = Elavult a gasho-daemon itt: { $names }, ezért az ottani automatizálások itt nem látszanak. Frissítse, és Reactionként jelennek meg.

## A Reaction and its conversation

reactions-not-found = Ez a Reaction nem található. Törölték, vagy offline a munkaszervere.
reactions-chat-preparing = Beszélgetés előkészítése…
reactions-chat-failed = Nem sikerült előkészíteni a beszélgetést.
reactions-offline = { $server } offline. Ha újra csatlakozik, onnan folytathatja a beszélgetést, ahol abbahagyta.
reactions-intro-draft = Ebben a beszélgetésben döntse el, mit tegyen és mikor. Írja be például: „Ha a 4rtofl/Gasho.Epic egyik PR-jén a véleményező módosítást kér, futtasd a worktree-jében: /auto-review-triage”.
reactions-intro = Ebben a beszélgetésben módosíthatja a kiváltó eseményt, a feltételeket és az utasítást, vagy szüneteltetheti a futását. Minden futás után itt jelenik meg, mit végzett.
reactions-pause = Szüneteltetés
reactions-resume = Folytatás
reactions-resume-undecided = Akkor kapcsolható be, ha eldőlt, mit tegyen és mikor
reactions-run-now = Futtatás most
reactions-run-undecided = Akkor futtatható, ha eldőlt, mit tegyen és mikor
reactions-run-needs-pr = Ez a Reaction egy PR ágának worktree-jében fut, ezért PR nélkül most nem futtatható
reactions-run-needs-session = Ez a Reaction egy megállt munkamenet mappájában fut, ezért ilyen munkamenet nélkül most nem futtatható
reactions-edit = Név és emoji módosítása
reactions-delete-note = A beszélgetése is törlődik.

## Its dialog

reactions-new-note = Válassza ki az oldalsávon és a listán megjelenő emojit és nevet. Hogy mit tegyen és mikor, azt a létrehozás után, a hozzá tartozó beszélgetésben döntheti el.
reactions-edit-note = Módosítsa az oldalsávon és a listán megjelenő emojit és nevet.
reactions-emoji = Az ikon emojija
reactions-no-emoji = Nincs emoji (a név kezdőbetűi)
reactions-create = Létrehozás
reactions-creating = Létrehozás…
reactions-name-empty = Adjon meg egy nevet.
reactions-name-long = A név legfeljebb { $max } karakter lehet.
reactions-name-taken = Ezen a munkaszerveren már van ilyen nevű Reaction.
reactions-not-created = Nem sikerült létrehozni.
reactions-not-run = Nem sikerült futtatni.

## What starts it (src/automation.rs)

reactions-when-review = Ha véleményezés érkezik egy PR-hez itt: { $repo }
reactions-when-checks = Ha a CI végez egy PR-rel itt: { $repo }
reactions-when-comment-issue = Ha megjegyzés érkezik egy issue-hoz itt: { $repo }
reactions-when-comment-pr = Ha megjegyzés érkezik egy PR-hez itt: { $repo }
reactions-when-comment = Ha megjegyzés érkezik egy issue-hoz vagy PR-hez itt: { $repo }
reactions-when-review-request = Ha véleményezést kérnek egy PR-hez itt: { $repo }
reactions-when-days = Hetente ({ $days }), { $time }
reactions-when-every-day = Naponta, { $time }
reactions-when-stopped-question = Ha egy munkamenet kérdéssel megáll
reactions-when-stopped-ended = Ha egy munkamenet befejezi a fordulóját
reactions-when-stopped-either = Ha egy munkamenet kérdéssel megáll, vagy befejezi a fordulóját
reactions-when-stopped = Ha egy munkamenet megáll
reactions-when-unknown = A Gasho ezen verziója nem ismeri ezt a kiváltó eseményt
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = A PR ágának worktree-je
reactions-folder-of-stopped = A megállt munkamenet mappája

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = véleményezte: { $author }
reactions-if-approved = jóváhagyta
reactions-if-changes-requested = módosítást kért
reactions-if-commented = megjegyzést írt
reactions-if-verdict = döntés: { $state }
reactions-if-body = a szövegben szerepel: „{ $body }”
reactions-if-success = sikeres ellenőrzések
reactions-if-failure = sikertelen ellenőrzések
reactions-if-result = eredmény: { $state }
reactions-if-comment-by = megjegyzés szerzője: { $author }
reactions-requested-of = felkért véleményező: { $reviewer }
reactions-requested-of-me = Ön a felkért véleményező
reactions-pr-of = a PR szerzője: { $author }
reactions-if-session-in = munkamenet itt: { $folder }
reactions-if-question = a kérdésben szerepel: „{ $body }”
reactions-if-last-reply = az utolsó válaszban szerepel: „{ $body }”
reactions-if-question-or-reply = a kérdésben vagy az utolsó válaszban szerepel: „{ $body }”

## The event that ran it

reactions-event-review = Véleményezés
reactions-event-checks = CI vége
reactions-event-comment = Megjegyzés
reactions-event-review-request = Véleményezési kérés
reactions-event-question = Munkamenet kérdése
reactions-event-turn-ended = Forduló vége
reactions-event-stopped = Munkamenet megállása
reactions-event-schedule = Ütemezve: { $time }
reactions-event-manual = Kézi futtatás
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = jóváhagyta
reactions-verdict-changes-requested = módosítást kért
reactions-verdict-commented = megjegyzést írt
reactions-result-success = sikeres
reactions-result-failure = sikertelen

## What came of a run

reactions-skipped-no-worktree = Kihagyva, mert nincs worktree
reactions-skipped-daily-limit = Kihagyva, mert elérte a napi korlátot
reactions-not-started = Nem sikerült elindítani
reactions-running = Fut
reactions-no-reply = Nincs válaszszöveg
reactions-open-session = Munkamenet megnyitása
reactions-session-ended = Befejezett munkamenet

## The records of the runs

reactions-history = Előzmények
reactions-history-note = A Reactions korábbi futásai és eredményük
reactions-filter-automations = Szűrés név vagy esemény alapján
reactions-filter = Szűrés név vagy esemény alapján
reactions-runs = { $count } futás
reactions-no-runs = Még nem volt futás.
reactions-runs-shown = { $shown } / { $total } látható
reactions-runs-more = További { $count } megjelenítése
reactions-column-time = Időpont
reactions-column-automation = Automatizálás
reactions-column-event = Esemény
reactions-column-result = Eredmény
reactions-sort-none = Rendezés: alapértelmezett sorrend
reactions-sort-time = Rendezés: időpont
reactions-sort-automation = Rendezés: automatizálás
reactions-sort-reaction = Rendezés: Reaction
reactions-name-deleted = { $name } (törölve)
reactions-history-not-loaded = Nem sikerült betölteni az előzményeket.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Esemény:{ " " }
reactions-post-skipped = Kihagyva
reactions-post-done = Kész
reactions-post-working = Dolgozik…
reactions-post-no-reply = Nincs válaszszöveg.
