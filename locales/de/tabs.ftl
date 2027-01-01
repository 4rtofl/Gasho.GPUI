# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } Unterhaltung ist außerhalb von Gasho geöffnet
   *[other] { $count } Unterhaltungen sind außerhalb von Gasho geöffnet
}
tabs-outside-move = In Gasho übernehmen

## The tabs

tabs-header-hide = Kopfzeile ausblenden
tabs-header-show = Kopfzeile einblenden
tabs-launch = Neue Sitzung in diesem Worktree starten
tabs-delete-asks = Löschen …
tabs-session-of-account = { $session } ({ $account })
tabs-account = Konto: { $account }
tabs-background = { $count ->
    [one] { $count } Aufgabe läuft im Hintergrund
   *[other] { $count } Aufgaben laufen im Hintergrund
}
tabs-order-not-saved = Die Reihenfolge der Tabs konnte nicht gespeichert werden. { $error }
tabs-not-pinned = Der Tab konnte nicht angeheftet werden.
tabs-not-unpinned = Der Tab konnte nicht gelöst werden.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Frühere Unterhaltung wieder öffnen
tabs-history = Frühere Unterhaltungen
tabs-history-agent-account = Konto für { $agent }
tabs-history-own-account = Wie zuvor
tabs-history-loading = Wird geladen …
tabs-history-untitled = (Unterhaltung ohne Titel)
tabs-history-empty = Es gibt keine früheren Unterhaltungen zum Öffnen.
tabs-history-open = Öffnen

## The header

tabs-home = Startseite
tabs-session-account = Konto dieser Sitzung (nicht das Standardkonto)
tabs-session-api = API-Verbindung dieser Sitzung ({ $model })
tabs-header-account = Konto: { $account }
tabs-files = Dateien
tabs-files-tip = Dateien im Ordner dieser Sitzung öffnen
tabs-last-active = Zuletzt aktiv: { $ago }
tabs-cost = Kosten: { $cost } $

## The session's repositories and branches, in the header

tabs-repos = Mehrere Repositorys …
tabs-repos-tip = Repository auswählen und auf GitHub öffnen
tabs-repos-count = Repositorys ({ $count })
tabs-repo-on-github = Auf GitHub öffnen
tabs-repo-without-github = Nicht auf GitHub
tabs-repo-without-github-tip = Kein GitHub-Remote (origin) vorhanden
tabs-branches = Branches …
tabs-branches-tip = Branch-Graph öffnen und zwischen Repositorys wechseln
tabs-branch-tip = Branch-Graph öffnen
tabs-branch-on-github = Auf GitHub öffnen

tabs-island-more = Plugin-Bereiche
tabs-island-close = Kopfzeile einklappen
