# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } Tool-Aufruf
   *[other] { $count } Tool-Aufrufe
}
conversation-tool-input = Eingabe
conversation-tool-result = Ergebnis ({ $count } Zeichen)
conversation-tool-error = Fehler ({ $count } Zeichen)
conversation-tool-result-label = Ergebnis
conversation-tool-no-result = (Noch keines)
conversation-tool-no-output = (Keine Ausgabe)
conversation-tool-failed = Fehler
conversation-tools-failed = { $count } Fehler
conversation-subagent = Subagent
conversation-copy = Kopieren
conversation-copied = Kopiert

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Der Arbeitsserver „{ $server }“ ist offline. Sobald er verbunden ist, wird der Rest geladen.
conversation-not-loaded = Die Unterhaltung konnte nicht geladen werden: { $error }
conversation-empty = Noch keine Nachrichten
conversation-loading-older = Frühere Nachrichten werden geladen …

## Lines of the conversation

conversation-unreadable = Diese Zeile kann nicht angezeigt werden
conversation-interrupted = Unterbrochen
conversation-summarized = Unterhaltung zusammengefasst
conversation-link-disabled = Link aus Sicherheitsgründen deaktiviert

## What the person sent

conversation-sent = Gesendete Nachrichten
conversation-image = Bild
conversation-pending-command = Wird ausgeführt, sobald die Arbeit fertig ist
conversation-pending-running = Wird ausgeführt …
conversation-pending-message = Wird gesendet, sobald die Arbeit fertig ist
conversation-pending-step = Wird nach dem aktuellen Schritt gesendet

## Files and images

conversation-press-to-show = { $name } (zum Anzeigen klicken)
conversation-press-to-save = { $name } (zum Speichern klicken)
conversation-press-to-enlarge = { $name } (zum Vergrößern klicken)
conversation-files-offline = Der Arbeitsserver ist offline. Dateien können nicht gespeichert werden.
conversation-media-offline = Der Arbeitsserver ist offline. Bilder und Videos können nicht angezeigt werden.
conversation-media-files-offline = Der Arbeitsserver ist offline. Bilder und Videos können nicht angezeigt und Dateien nicht gespeichert werden.
conversation-files-not-sent = Senden fehlgeschlagen: { $error }
conversation-no-reason = (kein Grund aufgezeichnet)
conversation-image-named = Bild: { $name }
conversation-image-unsupported = { $name }: Dieses Format kann nicht angezeigt werden ({ $type })
conversation-image-missing = { $name }: Kann nicht angezeigt werden (die Datei wurde möglicherweise gelöscht oder verschoben)
conversation-type-unknown = unbekannter Typ

## An image over the whole window

conversation-viewer-previous = Vorheriges (←)
conversation-viewer-next = Nächstes (→)
conversation-viewer-unsupported = Dieses Format kann nicht angezeigt werden ({ $type })
conversation-viewer-missing = Kann nicht angezeigt werden (die Datei wurde möglicherweise gelöscht oder verschoben)
conversation-viewer-unreadable = Das Bild konnte nicht gelesen werden. Möglicherweise ist die Datei nicht mehr da oder der Arbeitsserver nicht verbunden.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Einpassen
conversation-viewer-fit-tip = Ganzes Bild einpassen
conversation-subtasks = Delegierte Arbeit
conversation-subtask-open = Öffnen
conversation-subtask-stop = Stoppen
conversation-subtask-stopping = Wird gestoppt …
conversation-subtask-stop-tip = Unterbricht diese Arbeit. Die Unterhaltung bleibt und lässt sich später öffnen
conversation-subtask-not-stopped = Konnte nicht gestoppt werden
conversation-subtask-full = Im Vollbild öffnen
conversation-subtasks-given = Delegierte Aufgaben: { $count }
conversation-subtask-working = Arbeitet
conversation-subtask-done = Fertig
conversation-subtask-stopped = Gestoppt
conversation-subtask-unfinished = Nicht abgeschlossen
conversation-subtask-not-started = Konnte nicht gestartet werden: { $error }
conversation-subtasks-used = Beauftragte Agenten
conversation-subtasks-more = { $count ->
    [one] { $count } weiterer
   *[other] { $count } weitere
}
