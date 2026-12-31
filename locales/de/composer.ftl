# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Standard ({ $model })
composer-model-default-note = Standardmodell von Claude Code (empfohlen)
composer-model-opus-note = Für komplexe Arbeit und alltägliche Aufgaben
composer-model-fable-note = Für die schwierigsten Probleme
composer-model-sonnet-note = Effizient bei einfachen Aufgaben
composer-model-haiku-note = Die schnellsten Antworten auf kurze Fragen
composer-model-now = Aktuelles Modell
composer-model-api-note = Modell der API-Verbindung (kann nicht gewechselt werden)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Andere Modelle
composer-switches-on-send = Wechselt beim Senden
composer-switches-on-send-simplify = Wechselt beim Senden (Antworten vereinfachen: an)
composer-switches-on-send-to = Wechselt beim Senden zu { $names }
composer-effort-low = Schnelligkeit geht vor
composer-effort-medium = Normal
composer-effort-high = Denkt gründlich nach
composer-effort-xhigh = Denkt noch gründlicher nach
composer-effort-max = Denkt so gründlich wie möglich nach
composer-effort-and-ultracode = Effort und Ultracode
composer-tools-heading = Tools
composer-tools-both = Ultracode und Fast
composer-tools-simplify = Antworten vereinfachen
composer-tools-simplify-on = Antworten vereinfachen (an)
composer-tools-goal = Ziel
composer-tools-goal-about = Macht die nächste Nachricht zum Ziel

## The message box

composer-placeholder = Prompt für den Agenten schreiben …
composer-chat-placeholder = Nachricht schreiben …
composer-read-only = Eingabe in Gasho nicht möglich
composer-shell = Shell
composer-shell-tip = Eingaben, die mit „!“ beginnen, werden im Shell-Modus von Claude Code direkt als Shell-Befehl ausgeführt
composer-send = Senden
composer-send-run = Ausführen
composer-send-schedule = Planen
composer-send-stop = Stoppen (Esc)
composer-session-starting = Warten auf den Start der Sitzung …
composer-session-ended = Diese Sitzung ist beendet

## The line under the message box

composer-hint-send = { $keys } zum Senden
composer-hint-run = { $keys } zum Ausführen des Shell-Befehls
composer-hint-break = { $keys } für neue Zeile
composer-hint-not-started-here = Diese Sitzung wurde nicht in Gasho gestartet, daher ist kein Senden möglich
composer-too-long = Ihre Nachricht ist zu lang. Bitte auf höchstens 20.000 Zeichen kürzen.
composer-waiting-to-send = { $count ->
    [one] { $count } Nachricht wartet. Sie wird gesendet, sobald die Arbeit fertig ist.
   *[other] { $count } Nachrichten warten. Sie werden der Reihe nach gesendet, sobald die Arbeit fertig ist.
}
composer-waiting-elsewhere = Diese Anfrage kann nicht in Gasho beantwortet werden. Bitte im Terminal oder in der offiziellen App antworten.
composer-unsent = Die Verbindung wurde unterbrochen. Ihr letzter Prompt ist möglicherweise nicht angekommen.
composer-unsent-put-back = Ins Eingabefeld zurückholen
composer-unsent-put-back-of = Ins Eingabefeld zurückholen (noch { $count })
composer-session-no-model = In dieser Sitzung kann das Modell nicht gewechselt werden.
composer-session-no-effort = In dieser Sitzung kann der Effort nicht geändert werden.
composer-session-no-ultracode = In dieser Sitzung kann Ultracode nicht verwendet werden.
composer-session-no-fast = In dieser Sitzung kann Fast nicht verwendet werden.
composer-model-no-model = Vom aktuellen Modell kann nicht zu einem anderen gewechselt werden.
composer-model-no-effort = Mit dem aktuellen Modell kann der Effort nicht geändert werden.
composer-model-no-ultracode = Mit dem aktuellen Modell kann Ultracode nicht verwendet werden.
composer-model-no-fast = Mit dem aktuellen Modell kann Fast nicht verwendet werden.

## Attachments (src/attachment.rs)

composer-attach = Dateien anhängen
composer-plus-tip = Dateien anhängen und mehr
composer-drop = Zum Anhängen ablegen
composer-attach-not-to-shell = An einen Shell-Befehl können keine Dateien angehängt werden
composer-attach-shell = An einen Shell-Befehl können keine Dateien angehängt werden.
composer-attach-shell-remove = An einen Shell-Befehl können keine Dateien angehängt werden. Bitte die Anhänge entfernen.
composer-attach-too-many = { $count ->
    [one] Es kann nur { $count } Datei angehängt werden
   *[other] Es können höchstens { $count } Dateien angehängt werden
}
composer-attach-too-large = { $name } ist größer als { $size } MB
composer-attach-too-large-together = Anhänge dürfen zusammen höchstens { $size } MB groß sein
composer-attach-too-large-to-send = Anhänge dürfen zusammen höchstens { $size } MB groß sein.
composer-attach-unreadable = { $name } konnte nicht gelesen werden: { $error }
composer-attach-folder = { $name } ist ein Ordner und kann nicht angehängt werden
composer-attach-not-a-file = { $name } ist keine normale Datei und kann nicht angehängt werden
composer-attach-problems = { $first } (und { $count } weitere)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } Prompt gesendet
   *[other] { $count } Prompts gesendet
}
composer-waiting-cancel = Abbrechen
composer-waiting-sending = Wird gesendet …
composer-waiting-until-done = Wird gesendet, sobald die Arbeit fertig ist
composer-waiting-until-done-turn = Wird gesendet, sobald die Arbeit fertig ist · wird Runde { $turn }
composer-waiting-for-step = Kommt nach dem aktuellen Schritt an · kann nicht abgebrochen werden
composer-waiting-until-step = Kommt nach dem aktuellen Schritt an
composer-waiting-for-answer = Kommt an, sobald Sie die Anfrage beantworten
composer-waiting-to-join = Wird Teil der Arbeit am vorherigen Prompt

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Nachricht planen
composer-schedule-at = { $date } um { $hour }:{ $minute } Uhr
composer-schedule-sending = Wird am { $time } gesendet ({ $left })
composer-schedule-soon = in Kürze
composer-schedule-in-minutes = in { $count } min
composer-schedule-in-hours = in { $count } h
composer-schedule-in-hours-minutes = in { $hours } h { $minutes } min
composer-schedule-in-days = { $count ->
    [one] in { $count } Tag
   *[other] in { $count } Tagen
}
composer-schedule-in-days-hours = { $days ->
    [one] in { $days } Tag { $hours } h
   *[other] in { $days } Tagen { $hours } h
}
composer-schedule-sends-note = { $sending }, auch wenn Gasho geschlossen ist.
composer-schedule-failed = Geplante Nachricht fehlgeschlagen: { $time }
composer-schedule-change = Ändern
composer-schedule-cancel = Abbrechen
composer-schedule-dismiss = Verwerfen
composer-schedule-no-files = Eine Nachricht mit Anhängen kann nicht geplant werden. Bitte die Anhänge entfernen oder „Nicht planen“ wählen.
composer-schedule-no-goal = Ein Ziel kann nicht geplant werden. Bitte „Ziel“ ausschalten oder „Nicht planen“ wählen.
composer-schedule-past = Der Zeitpunkt zum Senden ist vorbei. Bitte einen anderen wählen.
composer-schedule-not-kept = Planen fehlgeschlagen.
composer-schedule-not-canceled = Abbrechen fehlgeschlagen.
composer-schedule-heading = Nachricht planen
composer-schedule-edit-heading = Sendezeit ändern
composer-schedule-time = Uhrzeit
composer-schedule-pick-later = Der Zeitpunkt darf nicht in der Vergangenheit liegen.
composer-schedule-confirm = Bestätigen
composer-schedule-not-changed = Die Sendezeit konnte nicht geändert werden.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Runde { $turn } · { $heading }
composer-next-if-stopped = Wenn Sie ohne Antwort stoppen, folgt der erste Ihrer gesendeten Prompts
composer-next-if-denied = Wenn Sie ablehnen, folgt der erste Ihrer gesendeten Prompts

## A permission request

composer-permission-heading = Berechtigungsanfrage
composer-permission-input = Eingabe
composer-permission-allow = Erlauben
composer-permission-always = Immer erlauben ({ $what })
composer-permission-always-tip = Erlaubt dies künftig ohne Rückfrage: { $what }
composer-permission-deny = Ablehnen
composer-permission-deny-claude = Claude hört auf zu arbeiten und wartet auf Ihren nächsten Prompt
composer-permission-deny-agent = Teilt { $agent } mit, dass Sie abgelehnt haben. { $agent } reagiert dann darauf
composer-permission-old-daemon = In Gasho ist keine Antwort möglich, weil gasho-daemon auf diesem Arbeitsserver zu alt ist. Bitte im Terminal oder in der offiziellen App antworten.

## A question

composer-question-from = Frage von { $agent }
composer-question-many = Mehrfachauswahl möglich
composer-question-as-message = Diese Frage kann in Gasho nicht direkt beantwortet werden. Wenn Sie antworten, wird die Frage im Terminal geschlossen und Ihre Antwort als nächste Nachricht an Claude gesendet.
composer-question-answered = { $answered } von { $total } beantwortet
composer-question-sent = Gesendet
composer-question-answer = Antworten
composer-question-answer-all = Bitte alle Fragen beantworten
composer-question-stop = Ohne Antwort stoppen
composer-question-stop-claude = Stoppt Claude, ohne zu antworten. Claude wartet dann auf Ihren nächsten Prompt.
composer-question-stop-agent = Geht ohne Antwort an { $agent } zurück
composer-question-bubble = ✋ Frage

## A question to answer in the terminal

composer-terminal-badge = Im Terminal antworten
composer-terminal-expired = Die Zeit für die Frage ist abgelaufen, deshalb kann sie in Gasho nicht mehr beantwortet werden. Bitte im Terminal antworten.
composer-terminal-undelivered = Diese Frage hat Gasho nicht erreicht und kann hier nicht beantwortet werden. Bitte im Terminal antworten.
composer-terminal-unanswerable = Diese Frage kann in Gasho nicht mehr beantwortet werden. Bitte im Terminal antworten.
composer-terminal-attach = Dieser Befehl öffnet auf dem Arbeitsserver das Terminal dieser Sitzung (Ctrl+] zum Verlassen).
composer-terminal-list = Dieser Befehl listet auf dem Arbeitsserver die Terminals der Sitzungen auf.
composer-terminal-pick = Suchen Sie in der Liste den Namen zum Ordner dieser Sitzung ({ $folder }) und öffnen Sie das Terminal mit { $command } (Ctrl+] zum Verlassen).
composer-terminal-pick-command = gasho-daemon attach <Name>
composer-open-official-app = In der offiziellen App öffnen

## A plan to approve

composer-plan-heading = Plangenehmigung
composer-plan-question = { $agent } hat einen Plan erstellt. Damit fortfahren?
composer-plan-auto = Ja, im Auto-Modus
composer-plan-edits = Ja, jede Bearbeitung einzeln genehmigen
composer-plan-edits-tip = Fragt bei jeder Dateibearbeitung nach Ihrer Erlaubnis
composer-plan-revise = Änderungen angeben
composer-plan-send = Senden
composer-plan-stop = Stoppen
composer-plan-stop-tip = Stoppt Claude, ohne den Plan zu genehmigen. Claude wartet dann auf Ihren nächsten Prompt.

## The work running in the background

composer-background-heading = Läuft im Hintergrund
composer-background-show = Hintergrundaufgaben einblenden
composer-background-hide = Hintergrundaufgaben ausblenden
composer-background-stop = Stoppen
composer-background-stop-tip = Stoppt die Aufgabe in der Aufgabenliste von Claude Code. Claude wird darüber informiert.
composer-background-stop-all = Alle stoppen
composer-background-stop-all-tip = Stoppt alles, was im Hintergrund läuft
composer-background-stopping = Wird gestoppt …

## A paused session coming back

composer-resuming = { $agent } wird fortgesetzt.
composer-not-resumed = Fortsetzen fehlgeschlagen: { $error }
composer-resume-again = Wiederholen
