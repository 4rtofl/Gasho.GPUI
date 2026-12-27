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
plugins-runs = Befehle, die es ausführt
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
plugins-may-process = Befehle ausführen
plugins-may-github-read = Von GitHub lesen
plugins-may-github-write = Auf GitHub schreiben
plugins-may-files-read = Dateien in Repositorys lesen
plugins-may-session-read = Unterhaltungen von Sitzungen lesen
plugins-may-session-ask = Fragen an die Kopie einer Sitzung stellen
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Berechtigungen: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Läuft auf einem Arbeitsserver nicht.
plugins-old-daemon = Ein Arbeitsserver hat einen alten gasho-daemon.
plugins-old-daemons = gasho-daemon auf { $servers } ist zu alt, deshalb läuft diese Version dort nicht. Bitte zuerst gasho-daemon aktualisieren.
plugins-old-daemons-of-all = gasho-daemon auf { $servers } ist zu alt, deshalb laufen die neuen Versionen dieser Plugins dort nicht: { $plugins }. Bitte zuerst gasho-daemon aktualisieren.
plugins-not-in-catalog = Nicht im GashoPlugins-Katalog enthalten.
plugins-absorbed = Jetzt Teil von Gasho. Bitte das Plugin entfernen.
plugins-two-themes = Es sind mehrere Themes aktiviert, verwendet wird { $theme }. Bitte nicht verwendete deaktivieren.
plugins-version-needs-api = { $version } benötigt die API { $api }.
plugins-needs-api = In diesem Gasho nicht nutzbar (benötigt Plugin-API { $api }).
plugins-disabled = Deaktiviert.
plugins-in-development = In Entwicklung (mit einem Ordner verknüpft)
plugins-web-part = Erweiterungen der Oberfläche laufen nur in Gasho im Browser, nicht in der Desktop-App.
plugins-component-views = Erweiterungen der Oberfläche laufen nicht in diesem Gasho, sondern nur in Gasho Canary.

## Its detail

plugins-asks-nothing = Führt keine Aktionen an Sitzungen oder Worktrees aus
plugins-where = Wo es läuft
plugins-where-everywhere = In der App und auf allen Arbeitsservern
plugins-where-app = Nur in der App
plugins-where-hub = In der App und auf dem Gasho-Server
plugins-where-hub-and-everywhere = In der App, auf dem Gasho-Server und auf allen Arbeitsservern
plugins-where-unknown = Läuft möglicherweise auch außerhalb der App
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
plugins-is-missing = Das Plugin ist nicht installiert.
plugins-is-disabled = Das Plugin ist deaktiviert.
plugins-api-unsupported = Diese Version der Plugin-API wird nicht unterstützt.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Dieses Plugin hat keine Komponente, die in der App läuft (app).
plugins-part-newer-api = Dieses Gasho kann den app-Teil von Plugins bis Plugin-API { $api } ausführen (dieses Plugin benötigt { $wanted }).
plugins-part-disabled = { $name } ist deaktiviert.
plugins-part-unavailable = Auf diesem Rechner kann der app-Teil von Plugins nicht ausgeführt werden.
plugins-part-not-here = Auf dieser Seite kann der app-Teil von Plugins nicht ausgeführt werden.
plugins-part-no-wasmtime = wasmtime konnte nicht eingerichtet werden: { $error }
plugins-part-no-thread = Der Thread des Plugins kann nicht gestartet werden: { $error }
plugins-part-no-runtime = Die Laufzeitumgebung des Plugins kann nicht eingerichtet werden: { $error }
plugins-part-stopped = Das Plugin wurde gestoppt.
plugins-part-panicked = Das Plugin wurde gestoppt, weil Gasho beim Ausführen auf ein Problem gestoßen ist.
plugins-part-failed = Etwas ist schiefgelaufen. Einzelheiten stehen im Protokoll von Gasho.
plugins-component-wrong-shape = Die Komponente hat nicht das richtige Format: { $error }
plugins-component-too-large = Die Komponente ist zu groß ({ $size } Byte).
plugins-component-unread = Die Komponente konnte nicht gelesen werden: { $error }
plugins-call-no-answer = Der Gasho-Server hat nicht geantwortet.
plugins-call-not-sent = Senden an den Gasho-Server fehlgeschlagen.
plugins-call-bad-json = Der Wert ist kein JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Diese Ansicht gibt es nicht mehr. Bitte erneut öffnen.
plugins-view-unknown-part = Diese Version von Gasho kann dieses Element nicht anzeigen
plugins-view-bad-tree = Die Baumstruktur der Ansicht hat nicht das richtige Format.
plugins-view-no-part = Der Teil des Plugins, der diese Ansicht bereitstellt, läuft nicht.
plugins-view-starting = Wird gestartet …
plugins-view-old-daemon = gasho-daemon auf diesem Arbeitsserver ist zu alt, um dieses Plugin auszuführen. Bitte gasho-daemon aktualisieren.
plugins-view-part-failed = Das Plugin konnte nicht ausgeführt werden.
plugins-view-server-missing = Der Arbeitsserver für diese Ansicht wurde nicht gefunden.
plugins-view-server-offline = Diese Ansicht kann nicht angezeigt werden, weil keine Verbindung zu { $server } besteht.
plugins-view-unusable = Diese Ansicht kann nicht angezeigt werden, weil { $plugin } auf { $server } nicht verwendet werden kann ({ $why }).
plugins-view-why-old = die dort laufende Version unterstützt diese Ansicht nicht
plugins-view-why-not-there = dort nicht installiert
plugins-view-too-many = Es sind zu viele Ansichten von Plugins geöffnet. Bitte andere Ansichten schließen.
plugins-view-timed-out = Der Vorgang hat zu lange gedauert und wurde abgebrochen.
plugins-view-offline = Der Arbeitsserver ist offline. Sobald er verbunden ist, können Sie hier weitermachen.
plugins-view-still-loading = Die Ansicht wird noch geladen. Bitte kurz warten und dann erneut versuchen.
plugins-view-not-sent-why = Senden fehlgeschlagen. { $why }
plugins-view-hub-lost-unsent = Senden fehlgeschlagen, weil die Verbindung zum Gasho-Server unterbrochen wurde.
plugins-view-server-lost = Die Verbindung zum Arbeitsserver wurde unterbrochen. Das Ergebnis ist deshalb unbekannt.
plugins-view-server-lost-unsent = Senden fehlgeschlagen, weil die Verbindung zum Arbeitsserver unterbrochen wurde.
plugins-view-part-lost = Das Plugin wurde gestoppt. Das Ergebnis ist deshalb unbekannt.
plugins-view-part-lost-unsent = Senden fehlgeschlagen, weil das Plugin gestoppt wurde.
plugins-view-no-terminal = Das Terminal dieser Sitzung ist nicht geöffnet.
plugins-number-between = Bitte eine Zahl von { $min } bis { $max } eingeben.
plugins-number-at-least = Die Zahl muss mindestens { $min } sein.
plugins-number-at-most = Die Zahl darf höchstens { $max } sein.
plugins-view-board-keys = Mit den Pfeiltasten verschieben und mit Enter ablegen. Esc bringt die Karte zurück.
plugins-view-menu = Menü
plugins-view-details = Details
plugins-view-pick = Auswählen
plugins-view-choose = Bitte auswählen
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = { $name } entfernen
plugins-view-lines-before = { $count ->
    [one] { $count } frühere Zeile anzeigen
   *[other] { $count } frühere Zeilen anzeigen
}
plugins-view-lines-after = { $count ->
    [one] { $count } weitere Zeile anzeigen
   *[other] { $count } weitere Zeilen anzeigen
}
plugins-view-bad-image = Format nicht lesbar
plugins-view-filter = Filtern
plugins-view-create = „{ $name }“ erstellen
plugins-view-picker-loading = Wird geladen …
plugins-view-picker-none = Keine Treffer.
plugins-view-picker-more = Es gibt weitere Treffer. Bitte den Namen weiter eingeben.
plugins-view-picker-apply = Übernehmen
plugins-view-unknown-server = Unbekannter Arbeitsserver: { $server }.
plugins-view-no-session = Diese Sitzung ({ $id }) wurde nicht gefunden. Sie ist beendet, oder gasho-daemon auf ihrem Arbeitsserver ist nicht verbunden.
plugins-view-no-worktree = Dieser Worktree ({ $path }) wurde nicht gefunden.
plugins-view-one-talk = Eine Ansicht kann nur eine Unterhaltung zeigen.
plugins-view-not-managed = Diese Sitzung wird nicht angezeigt, weil sie nicht in Gasho gestartet wurde.
plugins-view-may-not-send = { $plugin } hat keine Berechtigung, Nachrichten an Sitzungen zu senden (permissions in gasho-plugin.json).
plugins-view-talk-unread = Die Unterhaltung konnte nicht gelesen werden: { $why }
plugins-view-talk-waits = Wartet auf Sie. Bitte auf der Seite der Sitzung antworten.
plugins-view-talk-works = Arbeitet …
plugins-no-page = Diese Seite gibt es nicht.
plugins-no-panel = Diesen Bereich gibt es nicht.
plugins-no-settings = Es gibt keine Einstellungsseite.
plugins-no-tile = Diese Kachel gibt es nicht.
plugins-no-view = Diese Ansicht gibt es nicht.
plugins-not-on-server = Dieses Plugin ist auf dem Gasho-Server nicht installiert.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = „{ $session }“ konnte nicht verschoben werden ({ $why }).
