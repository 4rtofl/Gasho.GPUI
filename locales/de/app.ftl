# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } ist fertig
app-notification-error = { $session } wurde durch einen Fehler gestoppt
app-notification-question = { $session } hat eine Frage an Sie
app-notification-plan = { $session } wartet auf die Genehmigung des Plans
app-notification-permission = { $session } wartet auf Ihre Erlaubnis
app-notification-idle = { $session } ist eingabebereit
app-notification-open = Öffnen

## Before the connection (src/ui/auth.rs)

app-connecting = Verbindung mit gasho-hub wird hergestellt …
app-connect-failed = Keine Verbindung zu gasho-hub möglich
app-connect-failed-note = Bitte die Server-URL prüfen und erneut verbinden.
app-server-url = Server-URL
app-reconnect = Neu verbinden
app-register-again = Neu registrieren
app-register-title = Dieses Gerät registrieren
app-register-note = Um Gasho zu verwenden, registrieren Sie dieses Gerät mit einem Registrierungscode.
app-registration-code = Registrierungscode
app-device-name = Name dieses Geräts
app-code-how = Einen Registrierungscode erhalten Sie auf einem dieser beiden Wege. Er gilt 10 Minuten und nur einmal.
app-code-by-command = { $command } auf dem Gasho-Server ausführen
app-code-by-device = Auf einem registrierten Gerät in Gasho die Seite „Geräte“ öffnen
app-connects-to = Server: { $url }
app-change-server = Ändern

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Der Gasho-Server (gasho-hub) ist älter als diese App. Deshalb funktioniert einiges nicht richtig. Bitte den Gasho-Server auf der Seite „Geräte“ aktualisieren.
app-outdated = Die GPUI-App (gasho-gpui) ist älter als der Gasho-Server. Deshalb funktioniert einiges nicht richtig. Bitte die GPUI-App aktualisieren.
app-open-devices = Geräte öffnen
app-open-releases = Releases der GPUI-App öffnen

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Startseite
app-worktree-not-listed = Dieser Worktree ist nicht in der Seitenleiste.
app-worktree-empty = Dieser Worktree hat keine Sitzungen. Mit dem + rechts neben den Tabs starten Sie eine neue, über den Verlauf links öffnen Sie eine frühere Unterhaltung wieder.
app-worktree-of-registered = Dieser Worktree gehört zu einem hinzugefügten Repository und bleibt in der Seitenleiste, solange Git ihn auflistet.
app-worktree-of-registered-named = Dieser Worktree gehört zu einem hinzugefügten Repository ({ $repo }) und bleibt in der Seitenleiste, solange Git ihn auflistet.
app-worktree-forget = Aus Seitenleiste entfernen
app-session-starting = Die Sitzung wird gestartet und erscheint gleich.
app-session-not-gasho = Diese Sitzung wird nicht angezeigt, weil sie nicht in Gasho gestartet wurde.
app-session-missing = Diese Sitzung wurde nicht gefunden. Sie ist beendet, oder gasho-daemon auf diesem Arbeitsserver ist nicht verbunden.
app-session-missing-on = Diese Sitzung wurde nicht gefunden. Sie ist beendet, oder gasho-daemon auf { $server } ist nicht verbunden.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Worktrees, Sitzungen und Aktionen suchen
app-palette-none = Keine Treffer für „{ $query }“
app-palette-move = Navigieren
app-palette-run = Ausführen
app-palette-toggle = Öffnen/Schließen
app-palette-actions = Aktionen
app-palette-pages = Seiten
app-palette-worktrees = Worktrees
app-palette-sessions = Sitzungen
app-palette-open-sidebar = Seitenleiste ausklappen
app-palette-fold-sidebar = Seitenleiste einklappen
app-palette-next = Zum nächsten Worktree
app-palette-no-next = Das ist der letzte Worktree in der Seitenleiste.
app-palette-previous = Zum vorherigen Worktree
app-palette-no-previous = Das ist der erste Worktree in der Seitenleiste.
app-palette-delete-session = Geöffnete Sitzung löschen …
app-palette-no-session = Nur verfügbar, wenn eine Sitzung geöffnet ist.
app-palette-new-session = Neue Sitzung …
app-palette-repos = Repositorys verwalten …
app-palette-clone = Repository klonen …
app-palette-settings = Einstellungen
app-palette-accounts = Konten
app-palette-branch = Branch { $branch }
app-palette-folder = Ordner { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = Neuer Name
app-new-heading-name = Name der neuen Überschrift
app-heading-name = Name der Überschrift
app-filter-conversations = Nach Prompt oder erster Zeile filtern
app-search-settings = Einstellung suchen
app-login-code = Code
app-api-name = Beispiel: Interner Inferenzserver
app-reaction-name = Beispiel: epic-review
app-folder-name = Beispiel: my-workspace
app-clone-repo = owner/name oder GitHub-URL
app-clone-folder = Leer: Name des Repositorys
app-other-answer = Andere Antwort (in eigenen Worten)
app-plan-feedback = Was soll geändert werden? Claude erstellt den Plan dann neu
app-screen-feedback = { $agent } den Grund oder eine Alternative mitteilen (optional)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Zur Nutzung bitte in ~/.qwen/ auf { $server } ein Modell und einen API-Schlüssel einrichten.
app-agent-needs-login = Zur Nutzung bitte { $command } auf { $server } ausführen.
app-agent-not-checked = Der Status von { $agent } auf { $server } kann nicht geprüft werden.
app-launch-tip = { $action }: { $agent } (Agent wählen: Rechtsklick oder langes Drücken)
app-no-server-launches = Kein Arbeitsserver kann eine Sitzung starten.
app-folder-missing = Bitte einen Ordner eingeben.
app-launched = Gestartet
app-launched-warning = Gestartet ({ $warning })
app-launch-failed = Start fehlgeschlagen
app-launch-failed-why = Start fehlgeschlagen: { $error }
app-not-launched = Start fehlgeschlagen.
app-not-launched-in = Neue Sitzung in „{ $worktree }“: { $why }
app-unknown-reason = Grund unbekannt
app-register-folder-in-panel = Sie können diesen Ordner über „Repository hinzufügen“ in der Seitenleiste hinzufügen.
app-register-folder-in-menu = Sie können diesen Ordner über „Repositorys verwalten …“ im Filtermenü hinzufügen.

## The open session (src/ui/mod.rs)

app-result-lost = Die Verbindung wurde unterbrochen, bevor das Ergebnis eintraf. Falls nichts angekommen ist, bitte erneut senden.
app-refused = gasho-hub hat die Anfrage nicht angenommen: { $error }
app-send-failed = Senden fehlgeschlagen
app-send-failed-why = Senden fehlgeschlagen: { $error }
app-not-sent = Senden fehlgeschlagen.
app-sent-unknown = Die Verbindung zum Gasho-Server wurde unterbrochen. Ihr Prompt wurde möglicherweise nicht gesendet. Ein Prompt, der eintrifft, während Claude arbeitet, erscheint erst in der Unterhaltung, wenn die Arbeit fertig ist. Falls er nicht erscheint, holen Sie ihn ins Eingabefeld zurück und senden Sie ihn erneut.
app-sent-unknown-unread = Die Verbindung zum Gasho-Server wurde unterbrochen. Ihr Prompt wurde möglicherweise nicht gesendet. Ein Prompt, der eintrifft, während Claude arbeitet, erscheint erst in der Unterhaltung, wenn die Arbeit fertig ist. Scrollen Sie nach oben, um zu laden, was während der Unterbrechung dazugekommen ist. Falls er auch dort fehlt, holen Sie ihn ins Eingabefeld zurück und senden Sie ihn erneut.
app-hub-connection-lost = Die Verbindung zu gasho-hub wurde unterbrochen.
app-resume-unknown = Die Verbindung wurde unterbrochen. Die Sitzung wurde möglicherweise nicht fortgesetzt.
app-stopped = Unterbrochen
app-stop-failed = Unterbrechen fehlgeschlagen
app-task-not-stopped = Stoppen fehlgeschlagen.
app-task-stop-failed = Stoppen fehlgeschlagen
app-not-answered = Die Antwort konnte nicht gesendet werden.
app-cancel-failed = Abbrechen fehlgeschlagen
app-background-not-kept = Es konnte nicht gespeichert werden, ob die Hintergrundliste ausgeklappt ist. { $error }
app-skills-outdated = gasho-daemon auf diesem Arbeitsserver ist zu alt, um Skills vorzuschlagen. Bitte gasho-daemon aktualisieren.
app-skills-failed = Die Skills konnten nicht geladen werden: { $error }
app-skills-not-loaded = Grund unbekannt
app-skills-loading = Skills werden geladen …

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = In dieser Sitzung können keine Dateien angehängt werden.
app-attach-remove = In dieser Sitzung können keine Dateien angehängt werden. Bitte die Anhänge entfernen.
app-attach-pick = Dateien zum Anhängen auswählen
app-attach-pick-failed = Die Dateiauswahl konnte nicht geöffnet werden: { $error }
app-save-where-failed = Der Dialog zum Speichern konnte nicht geöffnet werden: { $error }
app-file-saved = Gespeichert: { $path }
app-file-not-saved = Speichern fehlgeschlagen: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Die früheren Unterhaltungen konnten nicht geladen werden.
app-history-not-reopened = Die Unterhaltung konnte nicht wieder geöffnet werden.
app-history-read-failed = Der Verlauf konnte nicht geladen werden. { $error }
app-history-resume-failed = Fortsetzen fehlgeschlagen. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Abmelden fehlgeschlagen: { $error }
app-not-marked-read = Konnte nicht als gelesen markiert werden: { $error }
app-worktree-not-moved = „{ $worktree }“ konnte nicht verschoben werden ({ $reason }).
app-sidebar-not-kept = Der Zustand der Seitenleiste konnte nicht gespeichert werden. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Verfügbar
app-agent-logged-out = Nicht angemeldet
app-agent-unknown = Prüfung fehlgeschlagen
app-agy-missing = agy nicht gefunden (in den PATH legen oder mit GASHO_AGY_BIN angeben)
app-agy-hub-outdated = Zur Nutzung den Gasho-Server auf { $version } oder neuer aktualisieren

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Offen
app-ref-draft = Entwurf
app-ref-done = Erledigt
app-ref-not-planned = Nicht geplant
app-ref-merged = Gemergt
app-ref-closed = Geschlossen
app-ref-issue-opened = hat dies am { $date } geöffnet
app-ref-pr-opened = hat dies am { $date } geöffnet
app-ref-pr-merged = · geschlossen am { $date }
app-ref-files = { $count ->
    [one] { $count } Datei
   *[other] { $count } Dateien
}
app-ref-no-changes = Keine Änderungen
app-ref-sub-issues = Sub-Issues { $done }/{ $total }
app-ref-no-sub-issues = Keine Sub-Issues
app-ref-comments = { $count ->
    [one] { $count } Kommentar
   *[other] { $count } Kommentare
}
app-ref-closed-on = Geschlossen am { $date }
app-ref-missing = #{ $number } nicht gefunden
app-ref-failed = Konnte nicht von GitHub geladen werden
app-ref-gh-logged-out = gh ist auf diesem Rechner nicht angemeldet. Führen Sie gh auth login in einem Terminal aus, um den Inhalt zu sehen.
app-ref-rate-limit = Das API-Limit ist erreicht. Bitte später erneut versuchen.
app-ref-gh-missing = gh ist auf diesem Rechner nicht installiert.

## Small parts

app-resize-tip = Zum Ändern der Breite ziehen (Doppelklick setzt sie zurück)
app-undo = Rückgängig
app-badge = { $count ->
    [one] { $count } Sitzung wartet auf Sie
   *[other] { $count } Sitzungen warten auf Sie
}
app-desktop-comment = Die native App von { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Der Speicherort der Einstellungsdatei ist unklar (bitte { $variable } festlegen)
app-config-failed = Die Einstellungsdatei kann nicht gelesen oder geschrieben werden: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Die Registrierung dieses Geräts ist nicht mehr gültig. Bitte neu registrieren.
app-hub-too-old = Dieser gasho-hub ist zu alt. Er verwendet das Protokoll { $protocol }, diese App unterstützt { $from }–{ $to }.
app-hub-too-new = Diese GPUI-App ist zu alt. gasho-hub verwendet das Protokoll { $protocol }, diese App unterstützt { $from }–{ $to }.
app-hub-url = Die URL muss mit http:// oder https:// beginnen: { $url }
app-hub-not-there = { $url } antwortet nicht als gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, die von { $url } genannte Adresse, antwortet nicht als gasho-hub ({ $why })
app-hub-no-answer = Keine Verbindung möglich: { $error }
app-hub-unreachable = Keine Verbindung zu gasho-hub möglich: { $error }
app-hub-status = { $what } hat { $status } zurückgegeben
app-hub-status-why = gasho-hub hat { $status } zurückgegeben: { $why }
app-hub-odd-answer = Die Antwort von { $path } hat nicht das Format von gasho-hub
app-hub-not-ok = { $path } hat ok: false zurückgegeben
app-hub-path-unread = { $path } kann nicht gelesen werden: { $error }
app-hub-not-json = Die Antwort von { $path } ist kein JSON mit { "{" }"hub"{ "}" }
app-hub-not-url = Der Wert hub in { $path } ist keine URL: { $value }
app-hub-no-cookie = Die Antwort von gasho-hub enthält kein Cookie gasho_device
app-hub-answer-unread = Die Antwort kann nicht gelesen werden: { $error }
app-hub-file-unread = Die Datei konnte nicht gelesen werden ({ $status })
app-hub-file-unread-why = Die Datei konnte nicht gelesen werden ({ $status }): { $why }
app-hub-file-cut = Die Datei konnte nicht vollständig gelesen werden: { $error }
app-hub-file-too-large = Die Datei ist zu groß (Limit: { $limit } MiB)
app-hub-image-failed = Das Bild konnte nicht gelesen werden: { $error }
app-hub-image-unread = Das Bild konnte nicht gelesen werden ({ $status })
app-hub-download-failed = Die Datei konnte nicht heruntergeladen werden ({ $status })
app-hub-download-failed-why = Die Datei konnte nicht heruntergeladen werden ({ $status }): { $why }
app-hub-save-cut = Die Datei konnte nicht vollständig gespeichert werden: { $error }
app-hub-save-not-placed = Die Datei konnte nicht am Zielort abgelegt werden: { $error }
app-hub-no-temporary = Es konnte keine temporäre Datei erstellt werden
app-hub-no-temporary-why = Es konnte keine temporäre Datei erstellt werden: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Keine Verbindung zu { $url } möglich: { $error }
app-ws-cookie = Das gespeicherte Token kann nicht in ein Cookie geschrieben werden
app-ws-no-wait = Das Warten auf den WebSocket kann nicht eingerichtet werden: { $error }
app-ws-no-thread = Der Thread des WebSockets kann nicht gestartet werden: { $error }
app-ws-over = Die Verbindung zu gasho-hub ist geschlossen
app-ws-handshake = Zeitüberschreitung beim Handshake
app-ws-ping = gasho-hub antwortet nicht auf Pings
app-ws-closed = gasho-hub hat die Verbindung geschlossen
app-ws-closed-code = gasho-hub hat die Verbindung geschlossen ({ $code })
app-ws-closed-why = gasho-hub hat die Verbindung geschlossen ({ $code }: { $reason })
app-ws-kind = Auf diese Art von Verbindung kann nicht gewartet werden
app-ws-address = Keine Adresse für { $host } gefunden
