# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Geräte
devices-machines = Arbeitsserver
devices-browsers = Browser
devices-add-machine = Arbeitsserver registrieren
devices-add-browser = Browser registrieren
devices-shown-once-connected = Erscheint, sobald der Gasho-Server verbunden ist.
devices-no-machines = Noch keine Arbeitsserver
devices-no-senju = Noch kein Senju

## The sentence at the top, and what it offers

devices-see-changes = Änderungen ansehen
devices-update-all = Alle aktualisieren ({ $count })
devices-updating-all = Wird aktualisiert ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Wird auf { $version } aktualisiert
devices-lost-machine = { $name } nicht erreichbar
devices-lost-machine-latin = { $name } nicht erreichbar
devices-lost-machine-since = Neustart vor über 2 Minuten
devices-lost-hub = Gasho-Server nicht erreichbar
devices-lost-hub-since = Neustart vor über 2 Minuten
devices-offline = Nicht mit dem Gasho-Server verbunden
devices-offline-note = Der aktuelle Zustand erscheint, sobald die Verbindung wieder steht
devices-some-not-updated = Einige konnten nicht aktualisiert werden
devices-some-not-updated-to = Einige konnten nicht auf { $version } aktualisiert werden
devices-still-previous = { $count ->
    [one] { $count } hat noch die vorherige Version
   *[other] { $count } haben noch die vorherige Version
}
devices-not-logged-in = Nicht bei { $agent } angemeldet
devices-not-logged-in-note = { $agent } kann auf { $machine } nicht verwendet werden
devices-db-failing = Der Gasho-Server kann nicht in seine Datenbank schreiben
devices-db-failing-note = Ereignisse, Benachrichtigungen und Aktionen werden währenddessen nicht aufgezeichnet
devices-checking = Suche nach den neuesten Versionen
devices-update-out = { $version } ist verfügbar
devices-can-update = Bereit zum Aktualisieren: { $names }
devices-update-by-command = Mit einem Befehl direkt auf dem Rechner aktualisieren: { $names }
devices-machine-count = { $count } Arbeitsserver
devices-updated-to = Auf { $version } aktualisiert
devices-does-not-check = Dieser Gasho-Server sucht nicht nach den neuesten Versionen
devices-check-failed = Die Suche nach den neuesten Versionen ist fehlgeschlagen
devices-latest-unknown = Die neuesten Versionen sind noch nicht bekannt
devices-all-latest = Alles ist auf dem neuesten Stand
devices-checked = Geprüft: { $ago }
devices-check-now = Jetzt prüfen

## The steps of an update

devices-step-install = Neue Version wird installiert
devices-step-check = Startfähigkeit wird geprüft
devices-step-wait = Warten, bis ausstehende Prompts gesendet sind
devices-step-restart = Wechsel zur neuen Version und Neustart
devices-step-trial = Neue Version wird erprobt
devices-step-unknown = In Bearbeitung
devices-hub-step-check = Start und Datenbankzugriff werden geprüft
devices-hub-step-drain = Warten auf den Abschluss laufender Befehle
devices-hub-step-restart = Wechsel zur neuen Version und Neustart
devices-hub-step-trial = Neue Version wird erprobt (etwa 1 Minute; startet sie nicht, kommt automatisch die vorherige zurück)
devices-trial = Neue Version wird erprobt (startet sie nicht, kommt automatisch die vorherige zurück)
devices-trial-for = Neue Version wird erprobt (etwa { $length }; startet sie nicht, kommt automatisch die vorherige zurück)
devices-minutes = { $count ->
    [one] { $count } Minute
   *[other] { $count } Minuten
}
devices-seconds = { $count ->
    [one] { $count } Sekunde
   *[other] { $count } Sekunden
}

## The cards

devices-hub-version-unknown = gasho-hub · Version unbekannt
devices-version-unknown = Version unbekannt
devices-not-connected-yet = Noch nicht verbunden
devices-this-device = Dieses Gerät
devices-last-seen = Zuletzt verbunden
devices-queued = Ausstehend

## What a card says when something is to be done about it

devices-lost-machine-note = Der Neustart war vor über 2 Minuten, und die Verbindung steht noch nicht wieder. Bitte das Protokoll des Arbeitsservers prüfen.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Der Neustart war vor über 2 Minuten, und die Verbindung steht noch nicht wieder. Bitte das Protokoll auf dem Rechner des Gasho-Servers prüfen.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Diese Version kann nicht in Gasho aktualisiert werden. Aktualisieren Sie sie einmal mit diesem Befehl. Danach sind Updates in Gasho möglich.
devices-machine-install-to = Diese Version kann nicht in Gasho auf { $version } aktualisiert werden. Aktualisieren Sie sie einmal mit diesem Befehl. Danach sind Updates in Gasho möglich.
devices-hub-install = Diese Version kann nicht in Gasho aktualisiert werden. Führen Sie einmal diesen Befehl aus. Danach sind Updates in Gasho möglich.
devices-cannot-update = Kann nicht in Gasho aktualisiert werden.
devices-update-failed = Das Update auf { $version } ist fehlgeschlagen ({ $ago }). Es wurde nichts geändert.
devices-rolled-back = { $from } ließ sich nicht starten, deshalb wurde automatisch { $to } wiederhergestellt ({ $ago }).
devices-db-failed = In die Datenbank (hub.db) kann schon { $elapsed } lang nicht geschrieben werden (letzter Fehler: { $ago }). Die Seiten werden weiter aktualisiert und bleiben bedienbar, aber Ereignisse, Benachrichtigungen und Aktionen werden währenddessen nicht aufgezeichnet. Bitte auf dem Rechner des Gasho-Servers prüfen, ob genug Speicherplatz frei ist und hub.db beschreibbar ist.
devices-codex-old = Älter als { $version }, die mit Gasho getestete Version
devices-agy-missing = agy nicht gefunden (in den PATH legen oder mit GASHO_AGY_BIN angeben)
devices-agy-needs-hub = Zur Nutzung den Gasho-Server auf { $version } oder neuer aktualisieren

## The menu of a card

devices-menu-update = Auf { $version } aktualisieren
devices-menu-revert = Auf { $version } zurücksetzen
devices-unregister = Registrierung aufheben

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = gasho-daemon auf „{ $name }“ auf { $version } aktualisieren?
devices-revert-machine-title = gasho-daemon auf „{ $name }“ auf { $version } zurücksetzen?
devices-update-hub-title = Gasho-Server auf { $version } aktualisieren?
devices-revert-hub-title = Gasho-Server auf { $version } zurücksetzen?
devices-update-all-title = { $count ->
    [one] { $count } Update installieren?
   *[other] { $count } Updates installieren?
}
devices-update-all-title-to = { $count ->
    [one] { $count } Update auf { $version } installieren?
   *[other] { $count } Updates auf { $version } installieren?
}
devices-update-run = Aktualisieren
devices-revert-run = Zurücksetzen
devices-update-starting = Wird gestartet …
devices-changes-since = Änderungen seit { $version } auf GitHub ansehen
devices-changes-tip = Änderungen auf GitHub ansehen
devices-machine-switches = Wechselt zur bereits installierten Version { $version } und startet gasho-daemon neu.
devices-machine-installs = Installiert { $version }, prüft, ob diese Version starten kann, wechselt dann zu ihr und startet gasho-daemon neu. Falls das fehlschlägt, wird nichts geändert.
devices-machine-restart = Sitzungen laufen weiter. Während des Neustarts (etwa 10 Sekunden) erhält Gasho keine Daten von diesem Arbeitsserver.
devices-machine-goes-back = Startet die neue Version nicht richtig (stoppt sie innerhalb von { $length }), kommt automatisch die vorherige Version zurück.
devices-inputs-wait = { $count ->
    [one] { $count } Prompt wartet auf das Senden. Der Wechsel erfolgt, nachdem er gesendet wurde. Wartet er nach 5 Minuten noch immer, wird das Update abgebrochen.
   *[other] { $count } Prompts warten auf das Senden. Der Wechsel erfolgt, nachdem sie gesendet wurden. Wartet nach 5 Minuten noch immer einer, wird das Update abgebrochen.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } Prompt wartet auf das Senden. Der Wechsel erfolgt, nachdem er gesendet wurde. Wartet er nach 5 Minuten noch immer, wird das Update dieses Arbeitsservers abgebrochen.
   *[other] { $count } Prompts warten auf das Senden. Der Wechsel erfolgt, nachdem sie gesendet wurden. Wartet nach 5 Minuten noch immer einer, wird das Update dieses Arbeitsservers abgebrochen.
}
devices-requests-wait = { $count ->
    [one] { $count } Berechtigungsanfrage ist offen. Nach dem Neustart kann sie nicht mehr in Gasho beantwortet werden. Bitte im Terminal oder in der offiziellen App antworten.
   *[other] { $count } Berechtigungsanfragen sind offen. Nach dem Neustart können sie nicht mehr in Gasho beantwortet werden. Bitte im Terminal oder in der offiziellen App antworten.
}
devices-hub-switches = Wechselt zur bereits installierten Version { $version } und startet den Gasho-Server neu.
devices-hub-installs = Installiert { $version }, prüft, ob diese Version starten und die Datenbank (eine Kopie davon) öffnen kann, wechselt dann zu ihr und startet den Gasho-Server neu. Falls das fehlschlägt, wird nichts geändert.
devices-hub-drains = Vor dem Neustart wird gewartet, bis laufende Befehle fertig sind (Senden an eine Sitzung, Starten einer Sitzung, Hinzufügen eines Plugins usw.). Neue Befehle werden währenddessen nicht angenommen. Sind die laufenden nach 2 Minuten nicht fertig, wird das Update abgebrochen.
devices-hub-restart = Während des Neustarts (einige Sekunden) ist keine Verbindung zu Gasho möglich. Sitzungen laufen auf den Arbeitsservern weiter.
devices-hub-goes-back = Startet die neue Version nicht richtig (stoppt sie innerhalb von 1 Minute), kommt automatisch die vorherige Version zurück.
devices-hub-reloads = Geöffnete Seiten werden neu geladen, sobald sie wieder verbunden sind, und zeigen dann die neue Oberfläche. Eine Seite mit einem nicht gesendeten Entwurf im Eingabefeld fragt vorher.
devices-update-all-note = Die Updates werden von oben nach unten installiert. Sitzungen laufen weiter. Wenn Sie diese Seite verlassen, werden die restlichen Updates nicht mehr installiert.

## Why an update did not go

devices-already-starting = Das Update wird bereits gestartet
devices-start-unconfirmed = Der Start des Updates konnte nicht bestätigt werden.
devices-start-failed = Das Update konnte nicht gestartet werden.
devices-start-failed-why = Das Update konnte nicht gestartet werden
devices-not-started = Das Update auf { $version } konnte nicht gestartet werden. { $why }
devices-gave-up = Das Update auf { $version } war nach 10 Minuten nicht fertig. Die übrigen wurden fortgesetzt, ohne darauf zu warten.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Ändert den Namen in der Geräteliste und in der Seitenleiste. Alle Geräte zeigen denselben Namen.
devices-rename-note = Ändert den Namen in der Geräteliste. Alle Geräte zeigen denselben Namen.
devices-unregistering = Wird aufgehoben …
devices-unregister-this-title = Registrierung dieses Geräts aufheben?
devices-unregister-this-note = Das ist das Gerät, das Sie gerade verwenden („{ $name }“). Nach dem Aufheben kommen Sie zurück zur Registrierungsseite und können Gasho hier erst nach einer neuen Registrierung wieder verwenden.
devices-unregister-title = Registrierung für { $device } aufheben?
devices-unregister-note = Eine Nutzung ist erst nach einer neuen Registrierung wieder möglich.
devices-named = { $kind } „{ $name }“
devices-kind-machine = Arbeitsserver
devices-kind-browser = Browser

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Gerät registrieren
devices-tab-browser = Browser
devices-tab-machine = Arbeitsserver
devices-code-new = Code anfordern
devices-code-issuing = Code wird angefordert …
devices-code-failed = Es konnte kein Code angefordert werden.
devices-code-left = noch { $time }
devices-code-expired = Abgelaufen
devices-code-again = Neuen Code anfordern
devices-register-browser = Öffnen Sie Gasho auf dem neuen Gerät und geben Sie diesen Code ein.
devices-register-machine = Führen Sie diesen Befehl auf dem Rechner aus, den Sie registrieren möchten.
devices-register-copy = Registrierungscode kopieren

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code wurde in { $count } Unterhaltung beendet. Sie können sie in Gasho über die früheren Unterhaltungen links neben den Tabs wieder öffnen.
   *[other] Claude Code wurde in { $count } Unterhaltungen beendet. Sie können sie in Gasho über die früheren Unterhaltungen links neben den Tabs wieder öffnen.
}
