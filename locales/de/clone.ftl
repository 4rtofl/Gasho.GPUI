# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Neue Sitzung starten
clone-launch-note = Startet eine Sitzung auf einem Arbeitsserver. Die Eingabe erfolgt in Gasho.
clone-launch-note-claude = Startet { $command } auf einem Arbeitsserver. Die Eingabe erfolgt in Gasho, die Bedienung ist auch in der offiziellen App möglich.
clone-launch-no-server = Kein Arbeitsserver kann eine Sitzung starten. Nötig ist ein verbundener Arbeitsserver, der Terminals für Sitzungen öffnen kann (siehe die Zeile zu Terminals in gasho-daemon doctor).
clone-launch-server = Arbeitsserver
clone-launch-name = Name (optional)
clone-launch-name-claude = Name (optional, auch in der offiziellen App)
clone-launch-name-by-codex = Leer: Codex vergibt den Namen
clone-launch-name-by-message = Leer: erste Nachricht als Name
clone-launch-name-example = Beispiel: Bobert-Recherche
clone-launch-agent = Agent
clone-launch-account-default = { $name } (Standard)
clone-launch-other-folder = Anderen Ordner eingeben …
clone-launch-folder-example = /home/rg/repos/… (absoluter Pfad)
clone-launch-folders-note = Die Liste enthält die Ordner, denen Claude Code vertraut, und ihre übergeordneten Ordner. Vertraut Claude Code einem Ordner noch nicht, werden Sie vor dem Start gefragt, ob ihm vertraut werden soll.
clone-launch-folders-note-old = Die Liste enthält die Ordner, denen Claude Code bereits vertraut. Um einen anderen Ordner zu verwenden, starten Sie dort einmal claude in einem Terminal und vertrauen Sie ihm.
clone-launch-start = Starten
clone-launch-starting = Wird gestartet … (bis zu 30 Sekunden)
clone-launch-started = Die Sitzung wurde gestartet.
clone-launch-open = Sitzung öffnen

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Zum Erstellen von Ordnern und Klonen von Repositorys bitte gasho-daemon auf { $server } auf 0.10.0 oder neuer aktualisieren.
clone-launch-new-folder = Neuer Ordner
clone-launch-from-github = Von GitHub klonen
clone-launch-new-folder-name = Name des Ordners, der im ausgewählten Ordner erstellt wird
clone-launch-make = Erstellen
clone-launch-making = Wird erstellt …
clone-launch-made = Ordner erstellt und ausgewählt
clone-launch-not-made = Der Ordner konnte nicht erstellt werden.
clone-launch-repo = Repository (owner/name oder GitHub-URL)
clone-launch-repo-example = Beispiel: owner/repo
clone-launch-clone-name = Ordnername (optional; wenn leer, Name des Repositorys)
clone-launch-clone-name-empty = Bitte einen Namen für den Ordner eingeben, in den geklont wird.
clone-launch-clone-note = Führt { $command } mit der GitHub CLI auf { $server } aus. gh muss angemeldet sein. Bei großen Repositorys dauert es einige Minuten.
clone-launch-clone = Klonen
clone-launch-cloning = Wird geklont …
clone-launch-cloned = { $repo } geklont
clone-launch-pick-made = Diesen Ordner verwenden

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code vertraut diesem Ordner noch nicht
clone-trust-note = Wenn Sie dem Ordner vertrauen, kann Claude Code darin Dateien lesen und schreiben und Befehle ausführen. Auch die Einstellungen im Ordner werden verwendet (etwa die Berechtigungen und Hooks in .claude/settings.json). Vertrauen Sie nur Ordnern, die Sie selbst erstellt haben, und Repositorys, die Sie gut kennen. Claude Code merkt sich Ihre Entscheidung und fragt nicht erneut.
clone-trust-warnings = Warnungen von Claude Code
clone-trust-mcp = Enthält die .mcp.json des Ordners MCP-Server, aktiviert Gasho sie nicht (die Sitzung startet ohne sie).
clone-trust-start = Vertrauen und starten

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Bitte einen Ordnernamen eingeben.
clone-folder-name-spaces = Der Ordnername darf nicht mit einem Leerzeichen beginnen oder enden.
clone-folder-name-reserved = Dieser Name kann nicht verwendet werden.
clone-folder-name-slash = Ein Ordnername darf kein / enthalten.
clone-folder-name-control = Ein Ordnername darf keine Zeilenumbrüche oder Steuerzeichen enthalten.
clone-folder-name-dash = Der Name darf nicht mit „-“ beginnen.
clone-folder-name-long = Der Ordnername ist zu lang.
clone-repo-empty = Bitte ein Repository zum Klonen eingeben.
clone-repo-long = Der Name oder die URL des Repositorys ist zu lang.
clone-repo-form = Bitte das Repository als „owner/name“ oder mit seiner GitHub-URL angeben.
clone-parent-empty = Bitte einen Ordner eingeben, in den geklont wird.
clone-parent-not-absolute = Bitte den absoluten Pfad des Ordners eingeben, in den geklont wird.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Zu klonendes Repository (owner/name oder URL)
clone-search-place = Ordner suchen oder Pfad ab / eingeben
clone-search-name = Ordnername
clone-step-repo = Repository
clone-step-place = Speicherort
clone-step-name = Name
clone-step-clone = Klonen
clone-status-cloning = Wird geklont
clone-status-registering = Wird zur Seitenleiste hinzugefügt
clone-status-done = Fertig
clone-status-not-registered = Hinzufügen fehlgeschlagen

## Its list where no working server can clone

clone-no-server = Kein Arbeitsserver kann klonen
clone-no-server-note = Nötig ist ein verbundener Arbeitsserver mit gasho-daemon 0.10.0 oder neuer.
clone-servers = Arbeitsserver
clone-server-old = gasho-daemon ist älter als 0.10.0

## Its list of the repositories

clone-repos-mine = Ihre GitHub-Repositorys
clone-repos-loading = Wird geladen
clone-repos-matching = Passende Repositorys
clone-repos-no-match = Keine passenden Repositorys. Mit owner/name oder einer URL können Sie jedes Repository direkt klonen.
clone-repos-failed = Ihre Repositorys konnten nicht abgerufen werden
clone-repos-failed-hint = Mit owner/name oder einer URL können Sie jedes Repository direkt klonen.
clone-repo-typed = Wird genau wie eingegeben geklont

## Its list of the folders to clone into

clone-place-typed = Eingegebener Ordner
clone-place-repos = { $count ->
    [one] Enthält { $count } hinzugefügtes Repository
   *[other] Enthält { $count } hinzugefügte Repositorys
}
clone-place-holder = { $count ->
    [one] Enthält { $count } vertrauenswürdigen Ordner
   *[other] Enthält { $count } vertrauenswürdige Ordner
}
clone-place-trusted = Claude Code vertraut diesem Ordner
clone-place-no-match = Keine passenden Ordner. Um in einen anderen Ordner zu klonen, geben Sie einen Pfad ein, der mit / beginnt.
clone-place-server-offline = Offline, Klonen derzeit nicht möglich
clone-place-server-old = Klonen derzeit nicht möglich: gasho-daemon ist älter als 0.10.0

## Its folder's name

clone-name-at = Klonen nach
clone-name-does = Klont { $repo } auf { $server }
clone-name-taken = Diesen Ordner gibt es bereits. Bitte einen anderen Namen verwenden.
clone-name-server-offline = Auf { $server } ist Klonen derzeit nicht möglich (offline). Bitte einen anderen Speicherort wählen.
clone-name-server-old = Auf { $server } ist Klonen derzeit nicht möglich (gasho-daemon ist älter als 0.10.0). Bitte einen anderen Speicherort wählen.

## The clone as it goes, and how it ended

clone-stage-register = Zur Seitenleiste hinzufügen
clone-stage-wait = Bei großen Repositorys dauert es bis zu 10 Minuten. Dieses Fenster lässt sich erst schließen, wenn der Vorgang fertig ist.
clone-done-start = Hier eine Sitzung starten
clone-failed = Klonen fehlgeschlagen
clone-failed-unknown = Klonen fehlgeschlagen.
clone-failed-again = Anderes Repository wählen
clone-not-registered = Geklont, aber nicht hinzugefügt
clone-not-registered-unknown = Der Grund ist unbekannt.
clone-not-registered-again = Erneut hinzufügen

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Unklar, ob das Klonen erfolgreich war
clone-lost-cloning-hub = Die Verbindung zum Gasho-Server wurde während des Klonens unterbrochen. Auf dem Arbeitsserver läuft das Klonen möglicherweise weiter.
clone-lost-cloning-server = Der Arbeitsserver hat während des Klonens die Verbindung zum Gasho-Server verloren. Dort läuft das Klonen möglicherweise weiter.
clone-lost-cloning-hint = Dieser Ordner ist da, sobald das Klonen abgeschlossen ist. { $register }
clone-lost-cloning-server-hint = Dieser Ordner ist da, sobald das Klonen abgeschlossen ist. Bitte warten, bis der Arbeitsserver wieder verbunden ist. { $register }
clone-lost-registering = Geklont, aber möglicherweise nicht hinzugefügt
clone-lost-registering-hub = Die Verbindung zum Gasho-Server wurde beim Hinzufügen unterbrochen.
clone-lost-registering-server = Der Arbeitsserver hat beim Hinzufügen die Verbindung zum Gasho-Server verloren.
clone-lost-registering-hint = Fehlt das Repository in der Seitenleiste? { $register }
clone-lost-registering-server-hint = Fehlt das Repository in der Seitenleiste, obwohl der Arbeitsserver wieder verbunden ist? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Ordner erstellt: { $path }
clone-left-folder-not-made = Der Ordner konnte nicht erstellt werden: { $why }
clone-left-cloned = Geklont nach { $path }
clone-left-not-cloned = Klonen fehlgeschlagen: { $why }
clone-left-needs-trust = Claude Code fragt, ob Sie dem Ordner vertrauen. Bitte die Sitzung erneut starten, um zu antworten.

## The panel that adds a repository, beside the worktrees' title

clone-add = Repository hinzufügen
clone-add-search = Suchen oder Pfad eingeben, der mit / beginnt
clone-add-from-github = Von GitHub klonen …
clone-add-offered = Repositorys zum Hinzufügen
clone-add-typed = Eingegebener Ordner
clone-add-unreadable = Nicht lesbare Repositorys
clone-add-unregister = Entfernen
clone-add-done = Hinzugefügt
clone-add-start = Sitzung starten
clone-add-registered = Bereits hinzugefügt
clone-add-failed = Hinzufügen fehlgeschlagen.
clone-add-refused = { $name } hinzufügen: { $why }

## What the panel says in place of repositories

clone-add-no-server = Es gibt keine Arbeitsserver.
clone-add-none-connected = Kein Arbeitsserver ist verbunden.
clone-add-server-offline = { $server } ist offline. Repositorys können hinzugefügt werden, sobald die Verbindung steht.
clone-add-server-old = gasho-daemon auf { $server } ist zu alt, um Repositorys hinzuzufügen. Bitte gasho-daemon aktualisieren.
clone-add-offers-old = gasho-daemon auf { $server } ist zu alt, um Repositorys vorzuschlagen. Bitte gasho-daemon aktualisieren, um Vorschläge zu sehen.
clone-add-no-match =
    Keine passenden Repositorys.
    Um einen nicht aufgeführten Ordner hinzuzufügen, geben Sie einen Pfad ein, der mit / beginnt.
clone-add-none-trusted =
    In den Ordnern, denen Claude Code vertraut, gibt es keine Git-Repositorys.
    Um einen anderen Ordner hinzuzufügen, geben Sie einen Pfad ein, der mit / beginnt.
clone-add-all-registered =
    Alle gefundenen Repositorys sind bereits hinzugefügt.
    Um einen anderen Ordner hinzuzufügen, geben Sie einen Pfad ein, der mit / beginnt.

## The sidebar's list while it is empty

clone-add-none-yet = Noch keine Repositorys.
clone-add-none-shown = Keine Repositorys zum Anzeigen.
