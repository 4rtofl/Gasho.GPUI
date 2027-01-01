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
