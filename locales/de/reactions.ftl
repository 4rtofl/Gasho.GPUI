# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatisierungen
reactions-automations-list = Alle Automatisierungen
reactions-automations-none = Es gibt keine Automatisierungen. Bitten Sie in einer Sitzung darum, um eine zu erstellen, zum Beispiel: „Wenn ein PR ein Review erhält, führe /auto-review-triage aus.“
reactions-with-chrome = Mit Chrome
reactions-with-chrome-tip = Startet Sitzungen mit Claude in Chrome
reactions-draft = Entwurf (was sie wann tut, steht noch nicht fest)
reactions-conditions = Bedingungen: { $conditions }
reactions-folder-undecided = Noch nicht festgelegt
reactions-prompt = Prompt
reactions-working-server = Arbeitsserver
reactions-last-run = Zuletzt
reactions-never-ran = Noch nie

## The list of the Reactions

reactions-new = Neue Reaction
reactions-group-draft = Entwürfe
reactions-group-enabled = Aktiv
reactions-group-paused = Pausiert
reactions-enabled = Aktiv
reactions-paused = Pausiert
reactions-none-yet = Noch keine Reactions
reactions-none-yet-how = Wählen Sie ein Emoji und einen Namen, um eine zu erstellen. In ihrer Unterhaltung legen Sie dann fest, was sie wann tut.
reactions-older-daemon = gasho-daemon ist veraltet auf: { $names }. Die Automatisierungen dort werden hier nicht angezeigt. Nach einem Update erscheinen sie als Reactions.

## A Reaction and its conversation

reactions-not-found = Diese Reaction wurde nicht gefunden. Sie wurde gelöscht, oder ihr Arbeitsserver ist offline.
reactions-chat-preparing = Unterhaltung wird vorbereitet …
reactions-chat-failed = Die Unterhaltung konnte nicht vorbereitet werden.
reactions-offline = { $server } ist offline. Sobald die Verbindung wieder steht, können Sie die Unterhaltung fortsetzen.
reactions-intro-draft = Legen Sie in dieser Unterhaltung fest, was sie wann tut. Schreiben Sie zum Beispiel: „Wenn ein Review bei einem PR in 4rtofl/Gasho.Epic Änderungen anfordert, führe /auto-review-triage in dessen Worktree aus.“
reactions-intro = In dieser Unterhaltung können Sie Ereignis, Bedingungen und Prompt ändern oder die Reaction pausieren. Nach jeder Ausführung wird das Ergebnis hier gepostet.
reactions-pause = Pausieren
reactions-resume = Fortsetzen
reactions-resume-undecided = Kann eingeschaltet werden, sobald feststeht, was sie wann tut
reactions-run-now = Jetzt ausführen
reactions-run-undecided = Kann ausgeführt werden, sobald feststeht, was sie wann tut
reactions-run-needs-pr = Diese Reaction läuft im Worktree des Branches eines PRs und kann ohne PR nicht jetzt ausgeführt werden
reactions-run-needs-session = Diese Reaction läuft im Ordner einer angehaltenen Sitzung und kann ohne eine solche Sitzung nicht jetzt ausgeführt werden
reactions-edit = Namen und Emoji ändern
reactions-delete-note = Auch die Unterhaltung wird gelöscht.

## Its dialog

reactions-new-note = Wählen Sie das Emoji und den Namen für die Seitenleiste und die Liste. Nach dem Erstellen legen Sie in der Unterhaltung fest, was die Reaction wann tut.
reactions-edit-note = Ändert das Emoji und den Namen in der Seitenleiste und in der Liste.
reactions-emoji = Emoji als Symbol
reactions-no-emoji = Kein Emoji (Initialen des Namens)
reactions-create = Erstellen
reactions-creating = Wird erstellt …
reactions-name-empty = Bitte einen Namen eingeben.
reactions-name-long = Namen dürfen höchstens { $max } Zeichen lang sein.
reactions-name-taken = Auf diesem Arbeitsserver gibt es bereits eine Reaction mit diesem Namen.
reactions-not-created = Erstellen fehlgeschlagen.
reactions-not-run = Ausführung fehlgeschlagen.

## What starts it (src/automation.rs)

reactions-when-review = Wenn ein PR in { $repo } ein Review erhält
reactions-when-checks = Wenn die CI bei einem PR in { $repo } fertig ist
reactions-when-comment-issue = Wenn ein Issue in { $repo } einen Kommentar erhält
reactions-when-comment-pr = Wenn ein PR in { $repo } einen Kommentar erhält
reactions-when-comment = Wenn ein Issue oder PR in { $repo } einen Kommentar erhält
reactions-when-review-request = Wenn bei einem PR in { $repo } ein Review angefordert wird
reactions-when-days = Wöchentlich { $days } um { $time }
reactions-when-every-day = Täglich um { $time }
reactions-when-stopped-question = Wenn eine Sitzung mit einer Frage anhält
reactions-when-stopped-ended = Wenn eine Sitzung ihre Runde beendet
reactions-when-stopped-either = Wenn eine Sitzung mit einer Frage anhält oder ihre Runde beendet
reactions-when-stopped = Wenn eine Sitzung anhält
reactions-when-unknown = Ein Auslöser, den diese Version von Gasho nicht lesen kann
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Der Worktree des PR-Branches
reactions-folder-of-stopped = Der Ordner der angehaltenen Sitzung

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = Review von { $author }
reactions-if-approved = genehmigt
reactions-if-changes-requested = Änderungen angefordert
reactions-if-commented = kommentiert
reactions-if-verdict = Review-Ergebnis: { $state }
reactions-if-body = Text enthält „{ $body }“
reactions-if-success = Checks erfolgreich
reactions-if-failure = Checks fehlgeschlagen
reactions-if-result = Ergebnis: { $state }
reactions-if-comment-by = Kommentar von { $author }
reactions-requested-of = Anfrage an { $reviewer }
reactions-requested-of-me = Anfrage an Sie
reactions-pr-of = PR von { $author }
reactions-if-session-in = Sitzung in { $folder }
reactions-if-question = Frage enthält „{ $body }“
reactions-if-last-reply = letzte Antwort enthält „{ $body }“
reactions-if-question-or-reply = Frage oder letzte Antwort enthält „{ $body }“

## The event that ran it

reactions-event-review = Review
reactions-event-checks = CI fertig
reactions-event-comment = Kommentar
reactions-event-review-request = Review-Anfrage
reactions-event-question = Frage einer Sitzung
reactions-event-turn-ended = Runde beendet
reactions-event-stopped = Sitzung angehalten
reactions-event-schedule = Zeitplan: { $time }
reactions-event-manual = Manuell ausgeführt
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = genehmigt
reactions-verdict-changes-requested = Änderungen angefordert
reactions-verdict-commented = kommentiert
reactions-result-success = erfolgreich
reactions-result-failure = fehlgeschlagen

## What came of a run

reactions-skipped-no-worktree = Übersprungen, weil es keinen Worktree gibt
reactions-skipped-daily-limit = Übersprungen, weil das Tageslimit erreicht ist
reactions-not-started = Start fehlgeschlagen
reactions-running = Läuft
reactions-no-reply = Kein Antworttext
reactions-open-session = Sitzung öffnen
reactions-session-ended = Beendete Sitzung

## The records of the runs

reactions-history = Verlauf
reactions-history-note = Was die Reactions bei jeder Ausführung getan haben
reactions-filter-automations = Nach Name oder Ereignis filtern
reactions-filter = Nach Name oder Ereignis filtern
reactions-runs = { $count ->
    [one] { $count } Ausführung
   *[other] { $count } Ausführungen
}
reactions-no-runs = Noch keine Ausführungen.
reactions-runs-shown = { $shown } von { $total } angezeigt
reactions-runs-more = { $count } weitere anzeigen
reactions-column-time = Zeit
reactions-column-automation = Name
reactions-column-event = Ereignis
reactions-column-result = Ergebnis
reactions-sort-none = Sortierung: Standard
reactions-sort-time = Sortierung: Zeit
reactions-sort-automation = Sortierung: Name
reactions-sort-reaction = Sortierung: Reaction
reactions-name-deleted = { $name } (gelöscht)
reactions-history-not-loaded = Der Verlauf konnte nicht geladen werden.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Ereignis:{ " " }
reactions-post-skipped = Übersprungen
reactions-post-done = Fertig
reactions-post-working = Arbeitet …
reactions-post-no-reply = Es gibt keinen Antworttext.
