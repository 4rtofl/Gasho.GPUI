# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App kann aktualisiert werden
machines-can-update-both =
    { $count ->
        [one] Gasho App und { $count } Rechner können aktualisiert werden
       *[other] Gasho App und { $count } Rechner können aktualisiert werden
    }
machines-can-update =
    { $count ->
        [one] { $count } Rechner kann aktualisiert werden
       *[other] { $count } Rechner können aktualisiert werden
    }
machines-update-all = Alle aktualisieren
machines-checking = Suche nach den neuesten Versionen
machines-all-latest = Alles ist auf dem neuesten Stand
machines-updating = Wird aktualisiert
machines-restarting = Wird neu gestartet
machines-coming = Daemon wird installiert

## The page of a machine

machines-not-reached = Wenn Strom und Netzwerk in Ordnung sind, starten Sie Daemon neu.
machines-restart = Daemon neu starten
machines-software = Software
machines-screen = Bildschirmsteuerung
machines-connection = Verbindung und Versionen
machines-edit = Bearbeiten
machines-unregister-title = Registrierung für „{ $name }“ aufheben?

## The devices that are no machine

machines-devices = Andere Geräte
machines-device-add = Gerät hinzufügen
machines-devices-none = Es sind keine Geräte registriert.
machines-device-add-title = Gerät hinzufügen
machines-device-add-note = Öffnen Sie Gasho auf dem neuen Gerät und geben Sie die Adresse des Relay-Servers und diesen Code ein.
machines-device-address = Adresse
machines-device-code = Registrierungscode

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Auf { $version } aktualisieren?
machines-update-one = { $name } auf { $version } aktualisieren?
machines-update-one-close = { $name } auf { $version } aktualisieren?
machines-update-lock = Bis zum Abschluss (1–2 Minuten) kann Gasho nicht bedient werden.
machines-update-goes-on = Sitzungen laufen weiter.
machines-update-app-last = Zuletzt wird Gasho App neu gestartet.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = Rechner Maschinen Update aktualisieren Gasho App Daemon Senju Agenten anmelden Anmeldung Registrierungscode
machines-shown-once-connected = Erscheint, sobald der Relay-Server verbunden ist.
machines-none = Noch keine Rechner
machines-count = { $count } Rechner
machines-lost-relay = Relay-Server nicht erreichbar
machines-offline = Nicht mit dem Relay-Server verbunden
machines-db-failing = Der Relay-Server kann nicht in seine Datenbank schreiben
machines-does-not-check = Dieser Relay-Server sucht nicht nach den neuesten Versionen
machines-lost-note = Der Neustart war vor über 2 Minuten, und die Verbindung steht noch nicht wieder. Bitte das Protokoll des Rechners prüfen.
machines-lost-relay-note = Der Neustart war vor über 2 Minuten, und die Verbindung steht noch nicht wieder. Bitte das Protokoll auf dem Rechner des Relay-Servers prüfen.
machines-db-failed = In die Datenbank (hub.db) kann schon { $elapsed } lang nicht geschrieben werden (letzter Fehler: { $ago }). Die Seiten werden weiter aktualisiert und bleiben bedienbar, aber Ereignisse, Benachrichtigungen und Aktionen werden währenddessen nicht aufgezeichnet. Bitte auf dem Rechner des Relay-Servers prüfen, ob genug Speicherplatz frei ist und hub.db beschreibbar ist.
machines-agy-needs-relay = Zur Nutzung den Relay-Server auf { $version } oder neuer aktualisieren
machines-update-relay-title = Relay-Server auf { $version } aktualisieren?
machines-revert-relay-title = Relay-Server auf { $version } zurücksetzen?
machines-restart-note = Sitzungen laufen weiter. Während des Neustarts (etwa 10 Sekunden) erhält Gasho keine Daten von diesem Rechner.

machines-gassho-on = Gassho-Modus an
machines-gassho-turn-off = Ausschalten
machines-gassho-switched-on = Der Gassho-Modus ist an. 🙏 ist das einzige Emoji in den Antworten.
machines-gassho-switched-off = Der Gassho-Modus ist aus.
machines-gassho-not-saved = Die Einstellung für den Gassho-Modus konnte nicht gespeichert werden. { $error }
