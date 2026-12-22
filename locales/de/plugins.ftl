# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugins
plugins-search = Nach Name oder Funktion suchen
plugins-tab-installed = Installiert
plugins-tab-find = Entdecken
plugins-tab-updates = Updates
plugins-none-match = Keine passenden Plugins.
plugins-none-to-update = Es gibt keine Plugins zum Aktualisieren.
plugins-none-installed = Es sind noch keine Plugins installiert.
plugins-no-catalog = Es gibt keinen GashoPlugins-Katalog.
plugins-catalog-loading = Katalog wird geladen …
plugins-catalog-empty = GashoPlugins enthält keine Plugins.
plugins-catalog-not-loaded = Der Katalog wurde noch nicht geladen.
plugins-on-server = Die auf dem Gasho-Server installierten Plugins.
plugins-catalog-failed = Der Katalog konnte nicht geladen werden: { $why }

## Updating them all

plugins-update-all = Alle aktualisieren ({ $count })
plugins-updating-all = Wird aktualisiert ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] { $count } Plugin aktualisieren?
   *[other] { $count } Plugins aktualisieren?
}
plugins-update-all-how = Die neuen Versionen werden einzeln nacheinander von GashoPlugins heruntergeladen und ausgetauscht. Jede läuft sofort, auf geöffneten Seiten und in gasho-daemon.
plugins-update-all-failed-one = Ein Plugin, das sich nicht aktualisieren lässt, bleibt unverändert, und die übrigen werden fortgesetzt.
plugins-update-all-leaving = Wenn Sie diese Seite verlassen, wird das laufende Update noch abgeschlossen, die folgenden Plugins werden nicht mehr aktualisiert.
plugins-confirm-update = Aktualisieren

## A card and its button

plugins-actions = { $count ->
    [one] { $count } Aktion
   *[other] { $count } Aktionen
}
plugins-asks = Aktionen, um die es Gasho bittet
plugins-install = Installieren
plugins-installing = Wird installiert …
plugins-installed = Installiert
plugins-is-installed = Installiert
plugins-update = Aktualisieren
plugins-updating = Update läuft …
plugins-updated = Aktualisiert

## What a plugin may do, one to a line

plugins-may-input = Nachrichten an Sitzungen senden
plugins-may-launch = Sitzungen starten
plugins-may-remove-session = Sitzungen löschen
plugins-may-remove-worktree = Worktrees löschen
plugins-may-notification = Benachrichtigungen von Sitzungen empfangen
plugins-may-terminal = Terminals öffnen
plugins-permissions = Berechtigungen: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Läuft auf einem Arbeitsserver nicht.
plugins-old-daemon = Ein Arbeitsserver hat einen alten gasho-daemon.
plugins-not-in-catalog = Nicht im GashoPlugins-Katalog enthalten.
plugins-absorbed = Jetzt Teil von Gasho. Bitte das Plugin entfernen.
plugins-two-themes = Es sind mehrere Themes aktiviert, verwendet wird { $theme }. Bitte nicht verwendete deaktivieren.
plugins-version-needs-api = { $version } benötigt die API { $api }.
plugins-needs-api = In diesem Gasho nicht nutzbar (benötigt Plugin-API { $api }).
plugins-disabled = Deaktiviert.
plugins-in-development = In Entwicklung (mit einem Ordner verknüpft)
plugins-web-part = Erweiterungen der Oberfläche laufen nur in Gasho im Browser, nicht in der Desktop-App.

## Its detail

plugins-asks-nothing = Führt keine Aktionen an Sitzungen oder Worktrees aus
plugins-where = Wo es läuft
plugins-where-everywhere = In der App und auf allen Arbeitsservern
plugins-where-app = Nur in der App
plugins-open-settings = Einstellungen dieses Plugins öffnen
plugins-enabled-at-once = Nach der Installation ist es sofort aktiviert.
plugins-detail-installing = Wird installiert …
plugins-detail-updating = Wird aktualisiert …
plugins-detail-changing = Wird geändert …
plugins-update-to = Auf v{ $version } aktualisieren
plugins-enable = Aktivieren
plugins-disable = Deaktivieren
plugins-remove = Entfernen
plugins-remove-link = Entfernen (Verknüpfung löschen)
plugins-disabled-everywhere = Es ist deaktiviert und läuft daher auf keinem Arbeitsserver.
plugins-no-working-servers = Es sind noch keine Arbeitsserver registriert.

## How its part on a working server stands

plugins-state-running = Läuft
plugins-state-stopped = Startet
plugins-state-off = Aus
plugins-state-old = gasho-daemon ist veraltet
plugins-state-failed = Fehlgeschlagen

## Before it is installed

plugins-install-ask = { $name } installieren?
plugins-version-description = { $version } · { $description }
plugins-install-note = Nach der Installation ist es sofort aktiviert. Plugins laufen mit denselben Berechtigungen wie die Oberfläche von Gasho.
plugins-install-servers = Der Teil für Arbeitsserver läuft auf allen Arbeitsservern, auch auf später registrierten.

## Removing it, with 元に戻す

plugins-removed = { $name } entfernt
plugins-restored = { $name } wiederhergestellt

## Its settings

plugins-setting-shared = Gilt für alle Geräte
plugins-not-a-number = Bitte eine Zahl eingeben.

## Errors

plugins-not-installed-now = Installation fehlgeschlagen.
plugins-not-updated = Aktualisierung fehlgeschlagen.
plugins-not-updated-to = Aktualisierung auf { $version } fehlgeschlagen.
plugins-not-removed = Entfernen fehlgeschlagen.
plugins-failed-why = { $failed } { $why }
plugins-waiting = Eine andere Änderung läuft noch.
plugins-is-missing = Das Plugin ist nicht installiert.
plugins-is-disabled = Das Plugin ist deaktiviert.
plugins-api-unsupported = Diese Version der Plugin-API wird nicht unterstützt.
plugins-result-unknown = Die Verbindung zum Gasho-Server wurde unterbrochen. Das Ergebnis ist unbekannt.
