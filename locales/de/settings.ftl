# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Einstellungen
settings-none-found = Keine passenden Einstellungen.
settings-agents-heading = Standard für neue Sitzungen
settings-agents = Agenten

## 一般

settings-general = Allgemein
settings-general-value-on = Mit Ctrl+Enter senden: An
settings-general-value-off = Mit Ctrl+Enter senden: Aus
settings-general-words = mit Ctrl+Enter senden neue Zeile Zeilenumbruch Return Eingabetaste

settings-ctrl-enter-send = Mit Ctrl+Enter senden
settings-ctrl-enter-send-description = Eingeschaltet: Im Eingabefeld beginnt Enter eine neue Zeile, Ctrl+Enter (⌘+Enter unter macOS) sendet. Ausgeschaltet: Enter sendet, Shift+Enter beginnt eine neue Zeile. Diese Einstellung gilt nur für dieses Gerät.
settings-ctrl-enter-send-not-saved = Die Art des Sendens konnte nicht gespeichert werden. { $error }

## 表示

settings-display = Anzeige
settings-display-value = Text in Unterhaltungen { $size }px
settings-display-words = Textgröße Schriftgröße Unterhaltung Schrift Beispiel auf Standard zurücksetzen

settings-theme = Theme
settings-theme-description = Die Farben der gesamten Oberfläche. Solange Sie kein Theme auswählen, gelten die Farben des aktivierten Theme-Plugins. Diese Einstellung gilt nur für dieses Gerät.
settings-theme-gasho = Gasho (Standard)
settings-theme-light = Hell
settings-theme-not-saved = Das Theme konnte nicht gespeichert werden. { $error }
settings-theme-plugin-note = Ein Theme können Sie in den Einstellungen unter „Anzeige“ auswählen.
settings-theme-words = Theme Themes Design Farben Farbschema

settings-island-header = Kopfzeile als Dynamic Island anzeigen
settings-island-header-description = Die Kopfzeile einer Sitzung schwebt als Dynamic Island über der Unterhaltung. Sie ist normalerweise eingeklappt und öffnet sich, wenn Sie mit dem Mauszeiger darauf zeigen. Diese Einstellung gilt nur für dieses Gerät.
settings-island-header-not-saved = Die Einstellung für die Kopfzeile konnte nicht gespeichert werden. { $error }

settings-text-size = Textgröße in Unterhaltungen
settings-text-size-description = Der Text der Unterhaltung auf der Sitzungsseite. Das Eingabefeld bleibt unverändert. Diese Einstellung gilt nur für dieses Gerät.
settings-text-size-description-plugins = Der Text der Unterhaltung auf der Sitzungsseite und der Text, den Sie auf Plugin-Seiten lesen. Eingabefeld und Schaltflächen bleiben unverändert. Diese Einstellung gilt nur für dieses Gerät.
settings-text-size-standard = { " " }(Standard)
settings-text-size-reset = Auf Standard zurücksetzen
settings-text-size-smaller = Kleiner
settings-text-size-larger = Größer
settings-text-size-sample = Beispiel
settings-text-size-not-saved = Die Textgröße konnte nicht gespeichert werden. { $error }

settings-sample-request = Der Login-Button lässt sich manchmal nicht anklicken. Finde die Ursache und behebe das Problem
settings-sample-cause = Die Ursache war die Bedingung, die den Button deaktiviert. Eine E-Mail-Adresse mit **Leerzeichen** davor oder dahinter galt als ungültig.
settings-sample-trimmed = Leerzeichen vor und nach der Adresse werden jetzt vor der Prüfung entfernt
settings-sample-tested = Einen Test für `LoginForm` hinzugefügt

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Erklärung zu „{ $title }“

## 通知

settings-notifications = Benachrichtigungen
settings-notifications-on = { $count ->
    [one] An · { $count } Art
   *[other] An · { $count } Arten
}
settings-notifications-off = Aus
settings-notifications-words = Glocke Desktop-Benachrichtigungen auf diesem Gerät benachrichtigen Benachrichtigungen auf der Startseite fertig wartet auf Sie eingabebereit bereit für Eingabe Fehler

settings-notify = Auf diesem Gerät benachrichtigen
settings-notify-description = Solange Gasho läuft, zeigen Systembenachrichtigungen nur den Namen der Sitzung und die Art der Benachrichtigung, nie den Inhalt der Unterhaltung. Solange Gasho im Vordergrund ist, wird auf diesem Gerät nicht benachrichtigt. Diese Einstellung gilt nur für dieses Gerät.
settings-notify-choose = Einschalten, um die Arten der Benachrichtigung auszuwählen.
settings-notify-not-saved = Die Einstellungen für Benachrichtigungen konnten nicht gespeichert werden. { $error }
settings-notify-not-shown = Auf diesem Gerät konnte keine Benachrichtigung angezeigt werden: { $why }

settings-home-notify = Benachrichtigungen auf der Startseite
settings-home-notify-description = Die Arten, die in der Liste auf der Startseite, in der Zahl neben „Startseite“ und an den Glocken in der Seitenleiste und den Tabs erscheinen. Benachrichtigungen der ausgeschalteten Arten bleiben trotzdem erhalten. Welche dieses Gerät erreichen, legt „Auf diesem Gerät benachrichtigen“ fest. Gleich auf allen Geräten.

settings-notify-done = Fertig
settings-notify-done-note = Wenn der Agent seine Antwort abgeschlossen hat
settings-notify-permission = Wartet auf Sie
settings-notify-permission-note = Wenn eine Berechtigungsanfrage, eine Frage oder ein Plan Ihre Antwort braucht
settings-notify-idle = Eingabebereit
settings-notify-idle-note = Wenn nach einer Antwort eine Weile keine Eingabe erfolgt
settings-notify-error = Fehler
settings-notify-error-note = Wenn eine Sitzung durch einen Fehler gestoppt wird

## The agents' defaults

settings-agent-default = Standard von { $agent }
settings-no-effort = Ohne Effort
settings-claude-words = Standardagent Standardmodell Standard-Effort Opus Fable Sonnet Haiku
settings-agent-words = Standardagent Modell Effort
settings-qwen-words = Standardagent Modell Effort ohne Nachdenken
settings-defaults-words = Standardagent Modell Effort Preise

settings-default-agent = Als Standardagent festlegen
settings-default-agent-claude = „+“ startet Claude Code. Schaltet sich aus, wenn Sie einen anderen Agenten als Standard festlegen. Gleich auf allen Geräten.
settings-default-agent-other = „+“ startet { $agent }, auf Arbeitsservern ohne { $agent } dagegen Claude Code. Ausschalten, um zu Claude Code zurückzukehren. Gleich auf allen Geräten.
settings-defaults-agent = Standardagent
settings-defaults-agent-description = Der Agent, den „+“ startet. Arbeitsserver, die den gewählten Agenten nicht verwenden können, starten Claude Code. Gleich auf allen Geräten.
settings-defaults-claude-description = Modell und Effort für neue Sitzungen mit Claude Code, egal ob in der App, von einem Plugin oder mit gasho-daemon session launch gestartet. Hat das Modell diese Stufe nicht, startet die Sitzung mit der nächstliegenden Stufe des Modells. Nach dem Start können Sie beides für die Sitzung im Eingabefeld wechseln. Gilt nicht, wenn Sie eine Sitzung wieder öffnen oder forken. Gleich auf allen Geräten.
settings-defaults-pick-model = Modell auswählen
settings-defaults-models = Modelle von { $agent }
settings-defaults-price = Eingabe { $input } $ · Ausgabe { $output } $
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Das Modell für neue Sitzungen mit Claude Code, egal ob in der App, von einem Plugin oder mit gasho-daemon session launch gestartet. Nach dem Start können Sie das Modell der Sitzung im Eingabefeld wechseln. Gilt nicht, wenn Sie eine Sitzung wieder öffnen oder forken. Gleich auf allen Geräten.
settings-claude-effort-description = Der Effort für neue Sitzungen mit Claude Code. Hat das Modell diese Stufe nicht, startet die Sitzung mit der nächstliegenden Stufe des Modells. Gilt nicht, wenn Sie eine Sitzung wieder öffnen oder forken. Gleich auf allen Geräten.
settings-agent-model-description = Modell und Effort für neue Sitzungen mit { $agent }, egal ob in der App, von einem Plugin oder mit gasho-daemon session launch gestartet. Fehlt { $agent } auf dem Arbeitsserver eines davon, startet die Sitzung ohne diese Vorgabe, und die App weist darauf hin. Gilt nicht, wenn Sie eine Sitzung wieder öffnen oder forken. Gleich auf allen Geräten.
settings-agent-model-description-near = Modell und Effort für neue Sitzungen mit { $agent }, egal ob in der App, von einem Plugin oder mit gasho-daemon session launch gestartet. Fehlt { $agent } auf dem Arbeitsserver das Modell, startet die Sitzung ohne diese Vorgabe. Hat das Modell die Effort-Stufe nicht, wird die nächstliegende verwendet. In beiden Fällen weist die App darauf hin. Gilt nicht, wenn Sie eine Sitzung wieder öffnen oder forken. Gleich auf allen Geräten.

settings-model-own = Wie in { $agent } auf dem Arbeitsserver eingestellt
settings-model-not-listed = Nicht in der Liste
settings-model-not-anywhere = Auf keinem Arbeitsserver in der Liste
settings-model-not-on-pro = Im Pro-Abo nicht verfügbar
settings-more-models = Andere Modelle
settings-no-fable-on-pro = Auf einem Arbeitsserver mit Pro-Abo kann Fable nicht verwendet werden. Auch wenn Fable das Standardmodell ist, starten Sitzungen dort mit dem Standardmodell von Claude Code.
settings-no-models-yet = Öffnen Sie eine Sitzung mit { $agent }, um hier aus den Modellen von { $agent } zu wählen.

settings-claude-effort-own = Startet wie in Claude Code auf dem Arbeitsserver eingestellt (effortLevel).
settings-agent-effort-own = Startet wie in { $agent } eingestellt.
settings-model-without-effort = { $model } hat keine Effort-Stufen.
settings-effort-none = Ohne Nachdenken
settings-effort-none-note = Antwortet, ohne nachzudenken
settings-effort-minimal-note = Antwortet fast ohne Nachdenken
settings-effort-ultra-note = Denkt am gründlichsten nach und teilt die Arbeit selbstständig auf

settings-default-model-gone = Das Standardmodell „{ $model }“ steht auf keinem Arbeitsserver in der Liste von { $agent }. Sitzungen starten stattdessen mit dem Standardmodell von { $agent }.
settings-default-effort-without = { $model } hat keine Effort-Stufen. Sitzungen starten ohne den Standard-Effort „{ $effort }“.
settings-default-effort-near = { $model } hat den Standard-Effort „{ $effort }“ nicht. Sitzungen starten mit der nächstliegenden Stufe.
settings-default-effort-not-on-model = Der Standard-Effort „{ $effort }“ ist mit { $model } nicht möglich. Sitzungen starten stattdessen mit dem Standard-Effort von { $agent }.
settings-default-effort-not-on-any = Der Standard-Effort „{ $effort }“ ist mit keinem Modell von { $agent } möglich. Sitzungen starten stattdessen mit dem Standard-Effort von { $agent }.

## サイドバー

settings-sidebar = Seitenleiste
settings-sidebar-value-no-headings = Keine Worktree-Überschriften
settings-sidebar-value-headings = { $count ->
    [one] { $count } Worktree-Überschrift
   *[other] { $count } Worktree-Überschriften
}
settings-sidebar-value-items = { $count ->
    [one] { $count } Element · { $hidden } ausgeblendet
   *[other] { $count } Elemente · { $hidden } ausgeblendet
}
settings-sidebar-words = Worktree-Überschriften Eigene Status Elemente der Seitenleiste neu anordnen Weitere Tools Reihenfolge zurücksetzen ursprüngliche Reihenfolge wiederherstellen

settings-item-look = Darstellung der Elemente in der Seitenleiste
settings-item-look-description = So werden die Elemente oben in der Seitenleiste angezeigt, von „Startseite“ bis „Einstellungen“. Diese Einstellung gilt nur für dieses Gerät.
settings-item-look-names = Mit Namen
settings-item-look-standard = (Standard)
settings-item-look-tiles = Nur Symbole
settings-item-look-not-saved = Die Darstellung der Elemente in der Seitenleiste konnte nicht gespeichert werden. { $error }
settings-item-look-words = Darstellung der Elemente in der Seitenleiste mit Namen nur Symbole Icons Kacheln

settings-items = Elemente der Seitenleiste
settings-items-description = Zum Anordnen ziehen oder ↑↓ verwenden. Ein von einem Plugin hinzugefügtes Element können Sie ausschalten, um es in der Seitenleiste auszublenden. Es lässt sich dann über „Weitere Tools“ oberhalb von „Einstellungen“ öffnen. Gleich auf allen Geräten.
settings-items-reset = Reihenfolge zurücksetzen
settings-items-drag = Zum Anordnen ziehen
settings-items-show = { $item } in der Seitenleiste anzeigen
settings-items-of-gasho = Teil von Gasho
settings-items-of-plugin = Plugin { $plugin }
settings-items-of-plugin-hidden = Plugin { $plugin } · Unter „Weitere Tools“
settings-items-more = Weitere Tools
settings-items-more-holds = { $count ->
    [one] Enthält { $count } ausgeblendetes Element. Immer oberhalb von „Einstellungen“
   *[other] Enthält { $count } ausgeblendete Elemente. Immer oberhalb von „Einstellungen“
}
settings-items-more-empty = Erscheint nur, wenn Elemente ausgeblendet sind
settings-items-last = Immer am Ende

settings-headings = Worktree-Überschriften
settings-headings-description = Die Überschriften für die Gruppierung der Worktrees nach „Eigene Status“ in der Seitenleiste. Um die Überschriften in dieser Reihenfolge zu sehen, öffnen Sie in der Seitenleiste das Menü ▤ der Worktree-Liste und gruppieren Sie nach „Eigene Status“. Ziehen Sie einen Worktree auf eine Überschrift, um ihn dort einzuordnen. Worktrees, die keiner Überschrift zugeordnet sind oder deren Überschrift gelöscht wurde, stehen am Ende unter „Andere“. Die Überschriften und die zugeordneten Worktrees sind auf allen Geräten gleich.
settings-headings-count = { $count ->
    [one] { $count } Überschrift
   *[other] { $count } Überschriften
}
settings-headings-none = Noch keine Überschriften. Alle Worktrees stehen unter „Andere“.
settings-headings-add = Überschrift hinzufügen
settings-headings-delete = Löschen
settings-headings-too-long = Der Name einer Überschrift darf höchstens { $max } Zeichen lang sein.
settings-move-up = Nach oben
settings-move-down = Nach unten

## プラグイン

settings-plugins = Plugins
settings-plugins-words = Plugin-Einstellungen Einstellungen für Plugins
settings-orchestration-words = Orchestrator Modelle für die Rollen Kandidaten Effort Rolle hinzufügen Limit fast erreicht Nutzung Limits Stärken der Modelle auf Standard zurücksetzen

## バージョン

settings-versions = Versionen
settings-versions-words = Versionen gasho-hub gasho-daemon gasho-gpui Plugin-API kopieren Update aktualisieren
settings-versions-hub = Gasho-Server (gasho-hub)
settings-versions-build = App-Build
settings-versions-plugin-api = Plugin-API
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = Plugin-API { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Versionen kopieren
settings-versions-copied = Kopiert
settings-versions-update = Update auf { $version }
settings-versions-newer = { $version } ist erschienen
settings-versions-open-updates = Updates auf der Seite „Geräte“ öffnen

## ログ

settings-logs = Protokolle
settings-logs-words = Log Protokoll Aufzeichnung Fehler Warnung Export
settings-logs-source = Angezeigtes Protokoll
settings-logs-level = Stufe
settings-logs-level-all = Alle Stufen
settings-logs-level-info = Info und höher
settings-logs-level-warn = Warnungen und höher
settings-logs-level-error = Nur Fehler
settings-logs-since = Erster Tag
settings-logs-since-all = Von Anfang an
settings-logs-since-day = Ab: { $day }
settings-logs-until = Letzter Tag
settings-logs-until-all = Bis zum neuesten Eintrag
settings-logs-until-day = Bis: { $day }
settings-logs-search = Nach Wörtern filtern
settings-logs-refresh = Neu laden
settings-logs-export = Exportieren
settings-logs-offline = Das Protokoll kann ohne Verbindung nicht gelesen werden.
settings-logs-outdated = Zum Lesen bitte aktualisieren: { $programs }
settings-logs-off = Das Protokoll ist in den Einstellungen ausgeschaltet.
settings-logs-unreadable = Das Protokoll konnte nicht gelesen werden.
settings-logs-no-answer = Es kam keine Antwort.
settings-logs-none = Keine passenden Zeilen.
settings-logs-empty = Noch keine Protokolle.
settings-logs-end = Keine älteren Einträge.
settings-logs-searched = Bis hierher keine passenden Zeilen.
settings-logs-search-on = Weitersuchen
settings-logs-skipped = Nicht lesbare Zeilen: { $count }
settings-logs-saved = Gespeichert: { $file }
settings-logs-not-saved = Speichern fehlgeschlagen: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = Hardware Monitor CPU GPU Arbeitsspeicher Datenträger Netzwerk Last Auslastung
settings-monitor-every = Alle 2 Sekunden aktualisiert
settings-monitor-outdated = Bitte gasho-daemon und den Gasho-Server aktualisieren, um die Werte zu sehen.
settings-monitor-outdated-direct = Bitte gasho-daemon aktualisieren, um die Werte zu sehen.
settings-monitor-behind = Solange das Fenster hinter einem anderen liegt, ist die Aktualisierung angehalten.
settings-monitor-stopped = Die Aktualisierung ist stehen geblieben.
settings-monitor-cores = { $count ->
    [one] { $count } Kern
   *[other] { $count } Kerne
}
settings-monitor-load = Last { $load }
settings-monitor-disk = Datenträger
settings-monitor-network = Netzwerk
settings-monitor-read = Lesen { $speed }
settings-monitor-written = Schreiben { $speed }
settings-monitor-received = Empfangen { $speed }
settings-monitor-sent = Gesendet { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Maximum { $speed }
settings-monitor-graph = Letzte 5 Minuten: { $values }
settings-monitor-range = { $low } bis { $high }
settings-monitor-gpus-unreadable = Die Werte der GPU können nicht gelesen werden
settings-monitor-no-gpu = Keine GPU
settings-monitor-gpu-driver = Die Auslastung kann nicht gelesen werden, da nvidia-smi nicht verfügbar ist
settings-monitor-gpu-permission = Die Auslastung kann ohne Berechtigung nicht gelesen werden
settings-monitor-gpu-unsupported = Die Auslastung dieser GPU kann nicht gelesen werden
settings-monitor-unreadable = Kann nicht gelesen werden
settings-monitor-disk-space-unreadable = Der belegte Speicherplatz kann nicht gelesen werden
settings-monitor-disk-speed-unreadable = Die Lese- und Schreibgeschwindigkeit kann nicht gelesen werden

## Errors

settings-file-missing = Die Einstellungsdatei wurde nicht gefunden.
settings-not-saved = Speichern fehlgeschlagen: { $error }
settings-refused = Der Gasho-Server hat es abgelehnt.
settings-no-answer = Es kam keine Antwort.
