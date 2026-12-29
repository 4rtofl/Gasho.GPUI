# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Dateien
files-new = Neue Datei
files-new-tip = Neue Datei in diesem Ordner erstellen
files-edit = Bearbeiten
files-edit-tip = Diese Datei bearbeiten
files-edit-read-only = Diese Datei kann nicht geändert werden (schreibgeschützt)
files-stop-editing = Abbrechen
files-save-tip = Speichern (Ctrl+S, ⌘S)

## A new file

files-new-name = Name der neuen Datei (wird in diesem Ordner erstellt)
files-create = Erstellen
files-creating = Wird erstellt …
files-not-created = Die Datei konnte nicht erstellt werden.
files-name-missing = Bitte einen Namen für die Datei eingeben.
files-name-spaces = Ein Dateiname darf nicht mit einem Leerzeichen beginnen oder enden.
files-name-not-allowed = Dieser Name kann nicht verwendet werden.
files-name-slash = Ein Name darf kein / enthalten. Um die Datei in einem anderen Ordner zu erstellen, öffnen Sie zuerst diesen Ordner.
files-name-control = Ein Dateiname darf keine Zeilenumbrüche oder Steuerzeichen enthalten.
files-name-long = Der Dateiname ist zu lang.

## The files of a folder

files-empty-folder = Dieser Ordner ist leer.
files-truncated = Nach Namen sortiert werden die ersten { $count } angezeigt.
files-read-at = Geladen um { $time }
files-outside = Außerhalb
files-outside-tip = Links, die aus dem Ordner der Sitzung hinausführen, können nicht geöffnet werden.
files-broken-link = Defekter Link
files-cannot-open = Nicht zu öffnen
files-unsaved = Ungespeichert

## A file

files-changed = Geändert { $time }
files-lines = { $count ->
    [one] { $count } Zeile
   *[other] { $count } Zeilen
}
files-crlf = Die Zeilenumbrüche dieser Datei sind CRLF. Beim Speichern bleibt es bei CRLF.
files-read-only = Schreibgeschützt
files-unsaved-changes = Ungespeicherte Änderungen
files-saved = Gespeichert ({ $time })
files-view = Vorschau
files-source = Text
files-wrap = Umbrechen
files-wrap-tip = Lange Zeilen umbrechen
files-too-large = Diese Datei ist zu groß zum Anzeigen ({ $size }). Textdateien dürfen bis zu 1 MB, Bilder bis zu 5 MB groß sein.
files-not-text = Diese Datei wird nicht angezeigt, weil sie keine Textdatei ist (sie ist binär oder nicht in UTF-8 codiert).
files-empty-file = Diese Datei ist leer.
files-encoding-auto = Automatisch
files-view-only = Nur Ansicht
files-view-only-tip = Nur Dateien, die sich korrekt als UTF-8 lesen lassen, können bearbeitet und gespeichert werden
files-crlf-view-only = Diese Datei hat CRLF-Zeilenumbrüche.
files-loading = Wird geladen …
files-line-too-long = Eine Zeile ist zu lang, daher wird der Text nicht angezeigt. Falls die Codierung falsch ist, oben im Feld eine andere wählen.
files-not-text-in-encoding = Die Datei lässt sich nicht als Text lesen und wird daher nicht angezeigt. Vielleicht hilft es, oben im Feld eine andere Codierung zu wählen.

## Saving a file

files-not-saved = Die Datei konnte nicht gespeichert werden.
files-conflict = Diese Datei wurde geändert, seit Sie mit dem Bearbeiten begonnen haben (möglicherweise von Claude). Wenn Sie sie überschreiben, gehen diese Änderungen verloren.
files-conflict-refused = Die Datei wurde nicht gespeichert. Sie wurde geändert, seit Sie mit dem Bearbeiten begonnen haben (möglicherweise von Claude). Wenn Sie sie überschreiben, gehen diese Änderungen verloren.
files-overwrite = Überschreiben
files-discard-and-reload = Verwerfen und neu laden
files-discard-and-reload-question = Ihre Änderungen verwerfen und die aktuelle Datei neu laden?
files-discard-question = Ungespeicherte Änderungen verwerfen und das Bearbeiten beenden?
files-leave-title = Website verlassen?
files-leave-detail = Ihre Änderungen werden möglicherweise nicht gespeichert.
files-leave = Verlassen
files-view-not-kept = Die Art der Dateianzeige konnte nicht gespeichert werden. { $error }

## A picture

files-image-loading = Bild wird geladen …
files-image-format = Bilder in diesem Format können nicht angezeigt werden ({ $type }).
files-image-unreadable = Die Bilddaten konnten nicht gelesen werden.
files-image-not-decoded = Das Bild konnte nicht decodiert werden. { $error }
files-image-not-read = Die Datei konnte nicht als Bild gelesen werden und wird nicht angezeigt.
files-image-too-large = Dieses Bild ist zu groß zum Anzeigen ({ $size }). Bilder dürfen bis zu 5 MB groß sein.
files-image-previous = Vorheriges Bild (←)
files-image-next = Nächstes Bild (→)
files-image-scale = Zoom
files-image-fit = Einpassen
files-image-fit-tip = Zurück zur Größe, bei der das ganze Bild sichtbar ist

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Zurück zur Sitzung
files-panel-width-not-kept = Die Breite des Bereichs konnte nicht gespeichert werden. { $error }
files-session-not-found = Diese Sitzung wurde nicht gefunden. Sie ist beendet, oder gasho-daemon auf { $name } ist nicht verbunden.
files-session-not-found-unnamed = Diese Sitzung wurde nicht gefunden. Sie ist beendet, oder gasho-daemon auf diesem Arbeitsserver ist nicht verbunden.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Shell beenden
files-terminal-opening = Wird geöffnet …
files-terminal-reopen = Wieder öffnen
files-terminal-reconnecting = Verbindung zum Gasho-Server wird wiederhergestellt …
files-terminal-exited = Die Shell wurde beendet.
files-terminal-exited-code = Die Shell wurde beendet (Exit-Code { $code }).
files-terminal-exited-error = Das Terminal wurde beendet: { $error }
files-terminal-not-opened = Das Terminal konnte nicht geöffnet werden.
files-terminal-hub-old = Dieser gasho-hub unterstützt keine Terminals. Bitte gasho-hub aktualisieren.
files-terminal-not-permitted = { $plugin } hat keine Berechtigung, ein Terminal zu öffnen (permissions in gasho-plugin.json).
files-terminal-server-unknown = Dieser Arbeitsserver ist nicht bekannt.
files-terminal-daemon-old = gasho-daemon auf diesem Arbeitsserver ist zu alt, um ein Terminal zu öffnen. Bitte gasho-daemon aktualisieren.
files-terminal-no-session = Diese Sitzung gibt es auf dem Arbeitsserver nicht.
