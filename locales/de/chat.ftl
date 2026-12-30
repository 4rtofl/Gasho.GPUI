# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Neuer Chat
chat-today = Heute
chat-yesterday = Gestern
chat-earlier = Früher
chat-none = Noch keine Chats.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Die integrierte Oberfläche von Just Chat ist nicht verfügbar.
chat-connecting = Warten auf die Verbindung zum Gasho-Server …
chat-missing = Dieser Chat wurde nicht gefunden. Er wurde gelöscht, oder sein Arbeitsserver ist offline.

## The first screen of a new chat

chat-start-with = Mit { $agent } chatten
chat-starting = Wird gestartet …
chat-runs-on = Läuft auf { $server } ·{ " " }
chat-change-server = In Einstellungen ändern

## The chat open

chat-saving-name = Wird gespeichert …
chat-rename-tip = Umbenennen
chat-delete-ends = Auch die Sitzung wird beendet.
chat-offline = { $server } ist offline. Sobald die Verbindung wieder steht, können Sie den Chat fortsetzen.
chat-not-started = Die Sitzung dieses Chats wurde noch nicht gestartet.
chat-start = Starten
chat-not-reopened = Die Unterhaltung dieses Chats konnte nicht wieder geöffnet werden.
chat-open-again = Erneut öffnen
chat-start-another = Neuen Chat starten
chat-waiting-session = Warten auf die Sitzung …
chat-reopening = Unterhaltung wird wieder geöffnet …
chat-keep-session = Sitzung in der Liste speichern

## Why no chat can be started

chat-server-outdated = gasho-daemon auf { $server } kann keine Chats starten. Bitte gasho-daemon aktualisieren.
chat-server-part-stopped = Just Chat läuft auf { $server } nicht.
chat-open-plugins = Plugins öffnen
chat-server-cannot = Auf diesem Arbeitsserver können keine Chats gestartet werden.
chat-no-server = Kein Arbeitsserver kann einen Chat starten. Bitte auf einen gasho-daemon aktualisieren, der Chats unterstützt.
chat-daemon-cannot = Dieser gasho-daemon kann keine Chats starten.
chat-part-stopped = Der Daemon-Teil von Just Chat läuft nicht.
chat-agent-outdated = gasho-daemon auf diesem Arbeitsserver kann diesen Agenten nicht starten.
chat-agent-not-installed = Auf diesem Arbeitsserver nicht installiert.
chat-agent-logged-out = Anmeldung erforderlich.
chat-agent-cannot = Kann auf diesem Arbeitsserver nicht gestartet werden.
chat-agent-no-chats = gasho-daemon auf diesem Arbeitsserver unterstützt keine Chats mit diesem Agenten.

## What went wrong

chat-unknown-reason = Der Grund ist unbekannt.
chat-no-session-id = Es wurde keine Sitzungs-ID zurückgegeben.
chat-session-missing = Die fortgesetzte Sitzung wurde nicht gefunden.
chat-session-ended = Die Sitzung des Chats wurde beendet.
chat-session-not-ended = Die Sitzung konnte nicht beendet werden: { $error }
chat-session-not-kept = Die Sitzung konnte nicht in der Liste der Chats gespeichert werden: { $error }
chat-launched-not-kept = Die Sitzung wurde gestartet, konnte aber nicht in der Liste der Chats gespeichert werden: { $error }
chat-resumed-not-kept = Die Unterhaltung wurde fortgesetzt, konnte aber nicht in der Liste der Chats gespeichert werden: { $error }
chat-setting-not-kept = Speichern fehlgeschlagen: { $why }
chat-value-not-saved = Der Wert konnte nicht gespeichert werden.
chat-answer-unread = Die Antwort von Just Chat konnte nicht gelesen werden. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Chat erstellen
chat-log-attach = Sitzung eines Chats speichern
chat-log-rename = Chat umbenennen
chat-log-delete = Chat löschen

## Just Chat's settings

chat-settings-server = Arbeitsserver
chat-settings-server-note = Neue Chats starten auf diesem Arbeitsserver. Vorhandene Chats laufen weiter auf dem Arbeitsserver, auf dem sie erstellt wurden.
chat-settings-offline = { $server } (offline)
