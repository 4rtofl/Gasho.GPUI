# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Startseite
sidebar-devices = Geräte
sidebar-devices-update = Update
sidebar-plugins = Plugins
sidebar-automations = Automatisierungen
sidebar-more = Weitere Tools
sidebar-more-plugin = Plugin { $name }
sidebar-more-settings = Seitenleiste anpassen
sidebar-settings = Einstellungen
sidebar-accounts = Konten
sidebar-accounts-login = Anmelden
sidebar-mark-updates = { $count ->
    [one] { $count } Update verfügbar
   *[other] { $count } Updates verfügbar
}
sidebar-mark-notices = { $count ->
    [one] { $count } Benachrichtigung
   *[other] { $count } Benachrichtigungen
}
sidebar-mark-update = Update verfügbar
sidebar-reconnecting = Verbindet neu …

## The Reactions

sidebar-reactions-none = Noch keine Reactions
sidebar-reactions-unfold = Ausklappen
sidebar-reactions-fold = Einklappen
sidebar-reactions-by-run = Zuletzt ausgeführt
sidebar-reactions-not-run = Noch nie ausgeführt

## The list of worktrees

sidebar-worktrees = Worktrees
sidebar-worktrees-of = Worktrees · { $repos }
sidebar-clone = Repository klonen
sidebar-order-reset = Wieder nach letzter Verwendung sortieren
sidebar-list-not-started = Noch nicht gestartet
sidebar-list-not-shown = Hier stehen die Worktrees, weil die Liste von { $plugin } nicht angezeigt werden kann (Grund auf der Seite des Plugins).
sidebar-list-trouble = Sitzungsliste in der Seitenleiste: { $why }
sidebar-worktree-deleting = Wird gelöscht
sidebar-worktree-waiting = Wartet
sidebar-worktree-unfold = Ausklappen
sidebar-worktree-fold = Einklappen
sidebar-worktree-branch = Branch { $branch }
sidebar-worktree-folder = Ordner { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Nach Repository filtern
sidebar-filter-grouping = Gruppieren nach
sidebar-filter-flat = Nicht gruppieren
sidebar-filter-by-repo = Repository
sidebar-filter-by-status = Arbeitet oder bereit
sidebar-filter-by-hand = Eigene Status
sidebar-filter-view = Ansicht
sidebar-filter-nest = Worktrees verschachteln
sidebar-filter-manage = Repositorys verwalten …
sidebar-filter-button = Filtern und gruppieren
sidebar-filter-button-on = Filtern und gruppieren ({ $states })
sidebar-filter-on-repos = Filter: { $repos }
sidebar-filter-on-grouping = Gruppierung: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Wartet auf Sie
sidebar-group-waiting-tip = Worktrees mit einer Sitzung, die auf Ihre Antwort auf eine Berechtigungsanfrage oder Frage oder auf die Genehmigung eines Plans wartet
sidebar-group-busy = Arbeitet
sidebar-group-busy-tip = Worktrees mit einer Sitzung, in der Claude arbeitet
sidebar-group-idle = Bereit
sidebar-group-idle-tip = Worktrees, in denen Claude für Ihren nächsten Prompt bereit ist
sidebar-group-offline-tip = Worktrees mit Sitzungen auf einem Arbeitsserver, der nicht verbunden ist
sidebar-group-none = Keine Sitzungen
sidebar-group-none-tip = Worktrees ohne Sitzungen (deren Sitzungen beendet sind oder die zu hinzugefügten Repositorys gehören, auch auf nicht verbundenen Arbeitsservern)
sidebar-group-other = Andere
sidebar-group-outside = Außerhalb von Repositorys
sidebar-group-outside-tip = { $machine } · Ordner außerhalb von Repositorys
sidebar-group-folder-unknown = Unbekannter Ordner
sidebar-group-waiting-count = { $count } wartend

## Starting a session from a heading

sidebar-launch-in = Neue Sitzung in { $group } starten
sidebar-launch-with-agent = Agent wählen und starten
sidebar-launch-with-account = Agent und Konto wählen und starten
sidebar-launch-failed = Die Sitzung konnte nicht gestartet werden.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Wird fortgesetzt
sidebar-state-waiting = Wartet
sidebar-state-failed = Fehler
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } weitere

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Bitte einen Namen eingeben.
sidebar-name-too-long = Namen dürfen höchstens { $count } Zeichen lang sein.
sidebar-name-control = Namen dürfen keine Zeilenumbrüche oder Steuerzeichen enthalten.
sidebar-delete-outside = Ordner außerhalb eines Git-Repositorys können in Gasho nicht gelöscht werden.
sidebar-delete-main = Der Haupt-Worktree eines Repositorys (der Ordner des Repositorys selbst) kann nicht gelöscht werden.
sidebar-delete-outdated = gasho-daemon auf { $machine } ist zu alt, um Worktrees zu löschen. Bitte gasho-daemon aktualisieren.
sidebar-remove-outdated = gasho-daemon auf { $machine } ist zu alt, um Repositorys zu entfernen. Bitte gasho-daemon aktualisieren.
sidebar-remove-not-added = Dieses Repository wurde auf { $machine } nicht hinzugefügt.
