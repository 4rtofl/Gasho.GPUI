# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Zur Nutzung bitte gasho-daemon auf { $name } auf 0.9.0 oder neuer aktualisieren.
dialogs-working-server = Arbeitsserver
dialogs-sessions = { $count ->
    [one] { $count } Sitzung
   *[other] { $count } Sitzungen
}
dialogs-rename-run = Umbenennen
dialogs-renaming = Wird umbenannt …
dialogs-not-renamed = Umbenennen fehlgeschlagen
dialogs-not-deleted = Löschen fehlgeschlagen
dialogs-not-removed = „{ $name }“: { $error }
dialogs-session-gone = Die Sitzung wurde nicht gefunden

## Registering repositories

dialogs-repos-title = Repositorys verwalten
dialogs-repos-note = Die Worktrees hinzugefügter Repositorys erscheinen auch ohne Unterhaltung in Gasho in der Seitenleiste. Jeder Arbeitsserver hat seine eigenen Repositorys.
dialogs-repos-no-server = Es gibt keine Arbeitsserver.
dialogs-repos-old = gasho-daemon auf diesem Arbeitsserver ist zu alt, um Repositorys hinzuzufügen. Bitte gasho-daemon aktualisieren.
dialogs-repos-offline = Hinzugefügte Repositorys erscheinen hier, sobald die Verbindung steht.
dialogs-repos-none = Es wurden keine Repositorys hinzugefügt.
dialogs-repos-worktrees = { $count ->
    [one] { $count } Worktree
   *[other] { $count } Worktrees
}
dialogs-repos-unregister = Entfernen
dialogs-repos-unregistering = Wird entfernt …
dialogs-repos-not-unregistered = Entfernen fehlgeschlagen.
dialogs-repos-offered = Repositorys zum Hinzufügen
dialogs-repos-search = Nach Name oder Pfad des Repositorys filtern
dialogs-repos-no-match = Keine passenden Repositorys.
dialogs-repos-offers-old = gasho-daemon auf diesem Arbeitsserver ist zu alt, um Repositorys vorzuschlagen. Bitte gasho-daemon aktualisieren, um Vorschläge zu sehen.
dialogs-repos-none-trusted = In den Ordnern, denen Claude Code vertraut, gibt es keine Git-Repositorys.
dialogs-repos-all-registered = Alle Repositorys in den Ordnern, denen Claude Code vertraut, sind bereits hinzugefügt.
dialogs-repos-other-folder = Einen nicht aufgeführten Ordner hinzufügen (bei einem Worktree oder einem Ordner mit Worktrees wird das zugehörige Repository hinzugefügt)
dialogs-repos-register = Hinzufügen
dialogs-repos-not-absolute = Bitte den absoluten Pfad des Ordners eingeben.
dialogs-repos-registered = Hinzugefügt: { $path }
dialogs-repos-not-registered = Hinzufügen fehlgeschlagen.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Dieses Repository entfernen?
dialogs-repo-unregister-does = Entfernt { $name } aus den Repositorys, die auf { $server } hinzugefügt wurden. Ordner und Dateien werden nicht gelöscht.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } Worktree mit Sitzungen ({ $sessions }) bleibt danach in der Liste.
   *[other] { $count } Worktrees mit Sitzungen ({ $sessions }) bleiben danach in der Liste.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } Worktree ohne Sitzungen verschwindet aus der Liste.
   *[other] { $count } Worktrees ohne Sitzungen verschwinden aus der Liste.
}
dialogs-repo-unregister-run = Entfernen
dialogs-repo-unregister-running = Wird entfernt …
dialogs-repo-unregister-failed = Das Repository konnte nicht entfernt werden.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Die Seitenleiste zeigt diesen Namen anstelle des Branches, und zwar auf allen Geräten. Löschen Sie den Namen, um wieder den Branch anzuzeigen.
dialogs-worktree-name-clear = Namen löschen
dialogs-worktree-names-title = { $count ->
    [one] { $count } Worktree umbenennen
   *[other] { $count } Worktrees umbenennen
}
dialogs-worktree-names-note = Ersetzt den gesuchten Text überall in den aktuellen Namen (oder im Branch, wenn es keinen Namen gibt).
dialogs-worktree-names-search = Suchen nach
dialogs-worktree-names-replace = Ersetzen durch
dialogs-worktree-names-cleared = { $branch } (Name gelöscht)
dialogs-worktree-names-unchanged = Keine Änderung
dialogs-worktree-names-run = { $count } umbenennen

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Diesen Worktree löschen?
dialogs-worktree-remove-does = Löscht die Dateien auf der Festplatte (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Beendet { $count } Sitzung darin und löscht die Dateien auf der Festplatte (git worktree remove).
   *[other] Beendet { $count } Sitzungen darin und löscht die Dateien auf der Festplatte (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Beendet Claude Code in { $count } Sitzung und löscht die Dateien auf der Festplatte (git worktree remove).
   *[other] Beendet Claude Code in { $count } Sitzungen und löscht die Dateien auf der Festplatte (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Sitzungen, die noch arbeiten, werden mittendrin gestoppt.
dialogs-worktree-remove-kept = Die Unterhaltungen bleiben auf { $server } erhalten.
dialogs-worktree-remove-branch = Auch den lokalen Branch { $branch } löschen
dialogs-worktree-remove-forced = Änderungen verwerfen und löschen
dialogs-worktree-no-branch = (keiner)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } nicht committete Änderung
   *[other] { $count } nicht committete Änderungen
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } nicht gepushter Commit
   *[other] { $count } nicht gepushte Commits
}
dialogs-worktree-kept = Der Worktree wurde nicht gelöscht. Beim Löschen ginge verloren: { $changes }.
dialogs-worktree-removing = Wird gerade gelöscht.
dialogs-worktree-server-gone = Der Arbeitsserver ist nicht mehr in der Liste.
dialogs-bulk-remove-title = { $count ->
    [one] { $count } Worktree löschen?
   *[other] { $count } Worktrees löschen?
}
dialogs-bulk-remove-kept = Die Unterhaltungen bleiben auf ihren Arbeitsservern erhalten.
dialogs-bulk-remove-left-out = Worktrees, die nicht gelöscht werden
dialogs-bulk-remove-branches = Auch ihre lokalen Branches löschen
dialogs-bulk-remove-has = Vorhanden: { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } Worktree wurde nicht gelöscht, weil er nicht committete Änderungen oder nicht gepushte Commits enthält. Beim Löschen gingen sie verloren.
   *[other] { $count } Worktrees wurden nicht gelöscht, weil sie nicht committete Änderungen oder nicht gepushte Commits enthalten. Beim Löschen gingen diese verloren.
}
dialogs-bulk-remove-done = Gelöscht
dialogs-bulk-remove-run = { $count ->
    [one] { $count } Worktree löschen
   *[other] { $count } Worktrees löschen
}
dialogs-bulk-remove-running = Wird gelöscht … ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Unterhaltungen dieses Worktrees in Gasho übernehmen?
dialogs-end-outside-note = Beendet Claude Code in diesen Unterhaltungen, die außerhalb von Gasho (in Orca oder einem Terminal) geöffnet sind.
dialogs-end-outside-working = Beendet Claude Code in diesen Unterhaltungen, die außerhalb von Gasho (in Orca oder einem Terminal) geöffnet sind. Unterhaltungen, in denen noch gearbeitet wird, werden mittendrin gestoppt.
dialogs-end-outside-kept = Die Unterhaltungen bleiben auf { $server } erhalten. Welche Sie fortsetzen möchten, können Sie in Gasho über die früheren Unterhaltungen links neben den Tabs wieder öffnen.
dialogs-end-outside-run = Claude Code beenden
dialogs-end-outside-running = Wird beendet …
dialogs-end-outside-failed = Claude Code konnte nicht beendet werden
dialogs-end-outside-changed = Die Unterhaltungen oder ihr Arbeitsstatus haben sich geändert. Prüfen Sie die Liste und klicken Sie erneut auf „Claude Code beenden“.
dialogs-end-outside-none-left = Außerhalb von Gasho gibt es keine Sitzungen mehr, die beendet werden können.
dialogs-end-outside-no-server = Der Arbeitsserver wurde nicht gefunden.
dialogs-end-outside-offline = Der Arbeitsserver ist offline.
dialogs-end-outside-old = Dieser Arbeitsserver kann Sitzungen außerhalb von Gasho nicht beenden.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Startet im selben Ordner eine neue Sitzung mit der bisherigen Unterhaltung. Die ursprüngliche Sitzung können Sie weiter verwenden.
dialogs-fork-name = Name der neuen Sitzung (erscheint auch in der offiziellen App)
dialogs-fork-name-codex = Name der neuen Sitzung (erscheint auch in Codex)
dialogs-fork-name-of = { $name } (Fork)
dialogs-fork-name-empty = Bitte einen Namen eingeben.
dialogs-fork-name-long = Der Name darf höchstens 60 Zeichen lang sein.
dialogs-fork-name-control = Der Name darf keine Zeilenumbrüche oder Steuerzeichen enthalten.
dialogs-fork-account-own = { $name } (wie die ursprüngliche Sitzung)
dialogs-fork-run = Forken
dialogs-fork-running = Wird gestartet …
dialogs-fork-failed = Die Sitzung konnte nicht geforkt werden.
dialogs-fork-opened = Der Fork ist geöffnet.

## Renaming a session

dialogs-session-rename-claude = Ändert den Namen in Gasho und in der offiziellen App. Claude Code erfährt ihn über /rename (falls es gerade arbeitet, sobald es fertig ist).
dialogs-session-rename-codex = Ändert den Namen in Gasho und in Codex.
dialogs-session-rename-antigravity = Ändert den Namen in Gasho. Der Titel der Unterhaltung in Antigravity bleibt unverändert.
dialogs-session-rename-qwen = Ändert den Namen in Gasho. Der Titel der Unterhaltung in Qwen Code bleibt unverändert.
dialogs-session-renamed = Der Name wurde geändert.
dialogs-session-not-renamed = Der Name konnte nicht geändert werden.

## Deleting a session

dialogs-session-remove-title = Diese Sitzung löschen?
dialogs-session-remove-does = Entfernt „{ $name }“ aus der Liste in Gasho.
dialogs-session-remove-does-claude = Beendet Claude Code in „{ $name }“ und entfernt die Sitzung aus der Liste in Gasho.
dialogs-session-remove-stops = { " " }Die laufende Arbeit wird mittendrin gestoppt.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } wartende Nachricht wird nicht gesendet.
   *[other] { " " }{ $count } wartende Nachrichten werden nicht gesendet.
}
dialogs-session-remove-kept = Die Unterhaltung bleibt auf { $server } erhalten. Sie können sie über die früheren Unterhaltungen links neben den Tabs wieder öffnen.
dialogs-session-remove-kept-terminal = Die Unterhaltung bleibt auf { $server } erhalten. Sie können sie in einem Terminal mit { $command } wieder öffnen.
dialogs-session-remove-kept-codex = Die Unterhaltung bleibt in Codex erhalten. Sie können sie auf { $server } mit codex resume öffnen.
dialogs-session-remove-kept-agent = Die Unterhaltung bleibt in { $agent } auf { $server } erhalten. Sie können sie über die früheren Unterhaltungen links neben den Tabs wieder öffnen (ohne die gesendeten Bilder).

## The menus a right click opens

dialogs-menu-rename = Umbenennen …
dialogs-menu-delete = Löschen …
dialogs-menu-unregister = Entfernen …
dialogs-menu-unregister-named = { $name } entfernen …
dialogs-menu-worktrees = { $count ->
    [one] { $count } Worktree ausgewählt
   *[other] { $count } Worktrees ausgewählt
}
dialogs-menu-worktrees-kept = Keiner der ausgewählten Worktrees kann gelöscht werden.
dialogs-menu-fork = Forken …
dialogs-menu-pin = Tab anheften
dialogs-menu-unpin = Tab lösen
dialogs-menu-account-add = Zu { $server } hinzufügen
dialogs-menu-account-add-old = Zur Nutzung gasho-daemon aktualisieren
dialogs-menu-account-default = Als Standard für { $provider }
dialogs-menu-account-cvp = CVP aktiviert
dialogs-menu-account-cvp-note = „CVP“ neben dem Modellnamen in Sitzungen mit Opus, Sonnet und Mythos anzeigen
dialogs-menu-account-remove = Entfernen …
dialogs-menu-account-logout = Abmelden …

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Bestätigen
dialogs-plugin-button-yes = Fortfahren
