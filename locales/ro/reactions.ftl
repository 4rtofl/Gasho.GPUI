# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatizări
reactions-automations-list = Toate automatizările
reactions-automations-none = Nu există automatizări. Pentru a crea una, cereți-o într-o sesiune, de exemplu: „Când un PR primește o recenzie, rulează /auto-review-triage.”
reactions-with-chrome = Cu Chrome
reactions-with-chrome-tip = Sesiunile pe care le pornește includ Claude in Chrome
reactions-draft = Ciornă (încă nu s-a stabilit ce face și când)
reactions-conditions = Condiții: { $conditions }
reactions-folder-undecided = Încă nestabilit
reactions-prompt = Prompt
reactions-working-server = Server de lucru
reactions-last-run = Ultima dată
reactions-never-ran = Niciodată

## The list of the Reactions

reactions-new = Reaction nou
reactions-group-draft = Ciorne
reactions-group-enabled = Active
reactions-group-paused = În pauză
reactions-enabled = Activă
reactions-paused = În pauză
reactions-none-yet = Niciun Reaction deocamdată
reactions-none-yet-how = Alegeți un emoji și un nume pentru a crea unul, apoi stabiliți în conversația lui ce face și când.
reactions-older-daemon = gasho-daemon este învechit pe { $names }, așa că automatizările de acolo nu apar aici. Actualizați-l pentru a le vedea ca Reactions.

## A Reaction and its conversation

reactions-not-found = Acest Reaction nu a fost găsit. A fost șters sau serverul lui de lucru este offline.
reactions-chat-preparing = Se pregătește conversația…
reactions-chat-failed = Nu s-a putut pregăti conversația.
reactions-offline = { $server } este offline. Când revine, puteți continua conversația.
reactions-intro-draft = Stabiliți în această conversație ce face și când. De exemplu, scrieți „Când o recenzie cere modificări la un PR din 4rtofl/Gasho.Epic, rulează /auto-review-triage în worktree-ul lui.”
reactions-intro = În această conversație puteți modifica evenimentul, condițiile și promptul sau îl puteți pune în pauză. Rezultatul fiecărei rulări se publică aici.
reactions-pause = Pune în pauză
reactions-resume = Reia
reactions-resume-undecided = Îl puteți activa după ce stabiliți ce face și când
reactions-run-now = Rulează acum
reactions-run-undecided = Îl puteți rula după ce stabiliți ce face și când
reactions-run-needs-pr = Acest Reaction rulează în worktree-ul ramurii unui PR, așa că nu poate rula acum fără un PR
reactions-run-needs-session = Acest Reaction rulează în folderul unei sesiuni care s-a oprit, așa că nu poate rula acum fără o sesiune oprită
reactions-edit = Modifică numele și emoji-ul
reactions-delete-note = Se șterge și conversația lui.

## Its dialog

reactions-new-note = Alegeți emoji-ul și numele afișate în bara laterală și în listă. După creare, stabiliți în conversația lui ce face și când.
reactions-edit-note = Modificați emoji-ul și numele afișate în bara laterală și în listă.
reactions-emoji = Emoji pentru pictogramă
reactions-no-emoji = Fără emoji (inițialele numelui)
reactions-create = Creează
reactions-creating = Se creează…
reactions-name-empty = Introduceți un nume.
reactions-name-long = Numele poate avea cel mult { $max } de caractere.
reactions-name-taken = Pe acest server de lucru există deja un Reaction cu acest nume.
reactions-not-created = Nu s-a putut crea.
reactions-not-run = Nu s-a putut rula.

## What starts it (src/automation.rs)

reactions-when-review = Când un PR din { $repo } primește o recenzie
reactions-when-checks = Când se termină CI pentru un PR din { $repo }
reactions-when-comment-issue = Când un issue din { $repo } primește un comentariu
reactions-when-comment-pr = Când un PR din { $repo } primește un comentariu
reactions-when-comment = Când un issue sau un PR din { $repo } primește un comentariu
reactions-when-review-request = Când se cere o recenzie pentru un PR din { $repo }
reactions-when-days = În fiecare { $days } la { $time }
reactions-when-every-day = Zilnic la { $time }
reactions-when-stopped-question = Când o sesiune se oprește pentru a pune o întrebare
reactions-when-stopped-ended = Când o sesiune își termină runda
reactions-when-stopped-either = Când o sesiune se oprește pentru a pune o întrebare sau își termină runda
reactions-when-stopped = Când o sesiune se oprește
reactions-when-unknown = Un declanșator pe care această versiune Gasho nu îl poate citi
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Worktree-ul ramurii PR-ului
reactions-folder-of-stopped = Folderul sesiunii care s-a oprit

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = recenzie de la { $author }
reactions-if-approved = aprobat
reactions-if-changes-requested = modificări cerute
reactions-if-commented = comentat
reactions-if-verdict = verdict: { $state }
reactions-if-body = textul conține „{ $body }”
reactions-if-success = verificări reușite
reactions-if-failure = verificări eșuate
reactions-if-result = rezultat: { $state }
reactions-if-comment-by = comentariu de la { $author }
reactions-requested-of = cerere către { $reviewer }
reactions-requested-of-me = cerere către mine
reactions-pr-of = PR de la { $author }
reactions-if-session-in = sesiune din { $folder }
reactions-if-question = întrebarea conține „{ $body }”
reactions-if-last-reply = ultimul răspuns conține „{ $body }”
reactions-if-question-or-reply = întrebarea sau ultimul răspuns conține „{ $body }”

## The event that ran it

reactions-event-review = Recenzie
reactions-event-checks = CI terminat
reactions-event-comment = Comentariu
reactions-event-review-request = Cerere de recenzie
reactions-event-question = Întrebare de la o sesiune
reactions-event-turn-ended = Rundă terminată
reactions-event-stopped = Sesiune oprită
reactions-event-schedule = Program: { $time }
reactions-event-manual = Rulat manual
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = aprobat
reactions-verdict-changes-requested = modificări cerute
reactions-verdict-commented = comentat
reactions-result-success = reușit
reactions-result-failure = eșuat

## What came of a run

reactions-skipped-no-worktree = Omis, pentru că nu există un worktree
reactions-skipped-daily-limit = Omis, pentru că s-a atins limita zilnică
reactions-not-started = Nu s-a putut porni
reactions-running = Rulează
reactions-no-reply = Niciun text de răspuns
reactions-open-session = Deschide sesiunea
reactions-session-ended = Sesiune încheiată

## The records of the runs

reactions-history = Istoric
reactions-history-note = Ce au făcut Reactions la fiecare rulare
reactions-filter-automations = Filtrează după nume sau eveniment
reactions-filter = Filtrează după nume sau eveniment
reactions-runs = { $count ->
    [one] { $count } rulare
    [few] { $count } rulări
   *[other] { $count } de rulări
}
reactions-no-runs = Nicio rulare deocamdată.
reactions-runs-shown = Se afișează { $shown } din { $total }
reactions-runs-more = Afișează încă { $count }
reactions-column-time = Ora
reactions-column-automation = Automatizare
reactions-column-event = Eveniment
reactions-column-result = Rezultat
reactions-sort-none = Sortare: ordinea implicită
reactions-sort-time = Sortare: ora
reactions-sort-automation = Sortare: automatizare
reactions-sort-reaction = Sortare: Reaction
reactions-name-deleted = { $name } (șters)
reactions-history-not-loaded = Nu s-a putut încărca istoricul.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Eveniment:{ " " }
reactions-post-skipped = Omis
reactions-post-done = Finalizat
reactions-post-working = Lucrează…
reactions-post-no-reply = Nu există text de răspuns.
