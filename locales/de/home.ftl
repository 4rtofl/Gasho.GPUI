# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Startseite
home-server-count = { $count } Arbeitsserver
home-session-count = { $count ->
    [one] { $count } Sitzung
   *[other] { $count } Sitzungen
}
home-new-session = Neue Sitzung
home-reset-order = Layout zurücksetzen
home-reset-order-tip = Setzt die Kacheln auf ihre ursprüngliche Reihenfolge zurück
home-order-not-saved = Die Reihenfolge der Kacheln konnte nicht gespeichert werden. { $error }
home-tile-move = Zum Verschieben ziehen (auch mit den Pfeiltasten möglich)

## The numbers at the top

home-busy = Arbeitet
home-waiting = Wartet auf Sie
home-idle = Bereit
home-sent = Gesendete Prompts
home-tokens = Tokens
home-names-more = { $names } +{ $count } weitere
home-names-none = Keine
home-last-day = Letzte 24 h
home-last-day-both = Letzte 24 h (Claude Code und Codex)
home-last-day-subagents = Letzte 24 h (mit Subagenten)
home-day-before = Im Vergleich zu den 24 Stunden davor
home-time-range = { $from }–{ $to }
home-hour-range = { $from }–{ $to } Uhr

## The sessions

home-sessions = Sitzungen
home-sessions-none = Noch keine in Gasho gestarteten Sitzungen.
home-sessions-loading = Warten auf die Liste …
home-start-session = Sitzung starten
home-show-less = Weniger anzeigen
home-show-all = Alle anzeigen ({ $count })
home-queued = { $count } ausstehend
home-session-tokens = { $total } Tokens
home-session-tokens-with = Bisher in dieser Sitzung verbrauchte Tokens (einschließlich Subagenten)
home-session-tokens-without = Bisher in dieser Sitzung verbrauchte Tokens (ohne Subagenten)
home-cost = { $cost } $
home-needs-permission = Berechtigungsanfrage
home-needs-answer = Wartet auf Antwort
home-waits-for-answer = Wartet auf Ihre Antwort auf eine Frage
home-waits-for-plan = Wartet auf Ihre Genehmigung des Plans
home-waits = Wartet auf Sie

## The notifications

home-notifications = Benachrichtigungen
home-notifications-count = { " " }({ $count })
home-notifications-spread = Alle anzeigen
home-notifications-stack = Stapeln
home-notifications-read = Alle gelesen
home-notifications-none = Keine neuen Benachrichtigungen

## The tokens

home-breakdown = Tokens nach Art (letzte 24 Stunden)
home-breakdown-none = In den letzten 24 Stunden wurden keine Tokens verbraucht.
home-tokens-input = Eingabe
home-tokens-output = Ausgabe
home-tokens-cache-write = Cache geschrieben
home-tokens-cache-read = Cache gelesen
home-tokens-cache-read-note = „Cache gelesen“ ist die bisherige Unterhaltung, die jedes Mal neu gelesen wird.
home-heatmap = Token-Heatmap
home-heatmap-loading = Wird geladen …
home-heatmap-none = Noch keine Tokens verbraucht. Sobald eine in Gasho gestartete Sitzung welche verbraucht, erscheint hier die Menge für jeden Tag.
home-heatmap-outdated = Kein gasho-daemon sendet Tokens pro Tag. Bitte gasho-daemon aktualisieren, um sie hier zu sehen.
home-heatmap-note = Die Tage richten sich nach japanischer Zeit. Subagenten sind enthalten.
home-heatmap-note-both = Die Tage richten sich nach japanischer Zeit. Subagenten sind bei Claude Code enthalten, bei Codex nicht.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = Tokens
home-heatmap-less = Weniger
home-heatmap-more = Mehr
home-heatmap-best = Höchstwert: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } im letzten Jahr
home-heatmap-months = { $count ->
    [one] { $total } { $unit } in { $count } Monat
   *[other] { $total } { $unit } in den letzten { $count } Monaten
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } in { $count } Woche
   *[other] { $total } { $unit } in den letzten { $count } Wochen
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] { $count } Datei gesendet
   *[other] { $count } Dateien gesendet
}
home-did-send-prompt = Prompt gesendet
home-did-what = { $did }: { $what }
home-did-allow = Erlaubt
home-did-allow-always = Immer erlaubt
home-did-deny = Abgelehnt
home-did-answer = Frage beantwortet
home-did-approve = Plan genehmigt
home-did-revise = Änderungen am Plan angefordert
home-did-answer-permission = Berechtigungsanfrage beantwortet
home-did-stop-at-question = Gestoppt, ohne die Frage zu beantworten
home-did-stop-at-plan = Gestoppt, ohne den Plan zu genehmigen
home-did-screen = Bildschirmaktion
home-did-screen-times = { $count ->
    [one] { $count } Bildschirmaktion
   *[other] { $count } Bildschirmaktionen
}
home-did-screen-times-on = { $count ->
    [one] { $count } Bildschirmaktion · { $device }
   *[other] { $count } Bildschirmaktionen · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } Bildschirmaktion · { $device } und andere
   *[other] { $count } Bildschirmaktionen · { $device } und andere
}
home-did-enable-plugin = Plugin aktiviert
home-did-disable-plugin = Plugin deaktiviert
home-did-move-plugin = Arbeitsserver eines Plugins geändert
home-did-set-plugin = Plugin-Einstellung geändert
home-did-add-plugin = Plugin hinzugefügt
home-did-update-plugin = Plugin aktualisiert
home-did-remove-plugin = Plugin entfernt
home-did-update-daemon = gasho-daemon aktualisiert
home-did-open-terminal = Terminal geöffnet
home-did-close-terminal = Terminal geschlossen
home-did-end-terminal = Terminal beendet
home-did-create-folder = Ordner erstellt
home-did-start = Gestartet
home-did-trust-and-start = Vertraut und gestartet
home-did-clone = Geklont
home-did-add-repo = Repository hinzugefügt
home-did-remove-repo = Repository entfernt
home-did-create-file = Datei erstellt
home-did-save-file = Datei gespeichert
home-did-interrupt = Arbeit gestoppt
home-did-stop-task = Hintergrundaufgabe gestoppt
home-did-stop-tasks = Alle Hintergrundaufgaben gestoppt
home-did-rename = Umbenannt
home-did-rename-unnamed = Sitzung umbenannt
home-did-fork = Geforkt
home-did-fork-unnamed = Sitzung geforkt
home-did-delete = Gelöscht
home-did-delete-unnamed = Sitzung gelöscht
home-did-pin = Tab angeheftet
home-did-unpin = Tab gelöst
home-did-end-outside = Unterhaltung außerhalb von Gasho beendet
home-did-delete-worktree = Worktree gelöscht
home-did-delete-worktree-force = Worktree gelöscht (Änderungen verworfen)
home-operations = Letzte Aktionen
home-operations-none = Noch keine Aktionen.
home-operation-of-plugin = Plugin
home-operation-of-ended = Beendete Sitzung

## The working servers

home-machines = Arbeitsserver
home-machines-none = Keine Arbeitsserver registriert.
home-machine-sessions = { $count ->
    [one] { $count } Sitzung
   *[other] { $count } Sitzungen
}
home-machine-can-update = { $facts } (Update verfügbar)
home-machine-offline = Offline · Zuletzt verbunden: { $when }

## The memory

home-memory = Arbeitsspeicher
home-memory-caution = Achtung
home-memory-warning = Warnung
home-memory-unsupported = Nicht unterstützt
