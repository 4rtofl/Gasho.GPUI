# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } konversation är öppen utanför Gasho
   *[other] { $count } konversationer är öppna utanför Gasho
}
tabs-outside-move = Flytta till Gasho

## The tabs

tabs-header-hide = Dölj sidhuvudet
tabs-header-show = Visa sidhuvudet
tabs-launch = Starta en ny session i den här worktreen
tabs-delete-asks = Radera…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Konto: { $account }
tabs-background = { $count ->
    [one] { $count } uppgift körs i bakgrunden
   *[other] { $count } uppgifter körs i bakgrunden
}
tabs-order-not-saved = Kunde inte spara flikarnas ordning. { $error }
tabs-not-pinned = Kunde inte fästa fliken.
tabs-not-unpinned = Kunde inte lossa fliken.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Öppna en tidigare konversation igen
tabs-history = Tidigare konversationer
tabs-history-agent-account = Konto för { $agent }
tabs-history-own-account = Samma som tidigare
tabs-history-loading = Laddar…
tabs-history-untitled = (Konversation utan titel)
tabs-history-empty = Det finns inga tidigare konversationer att öppna.
tabs-history-open = Öppna

## The header

tabs-home = Hem
tabs-session-account = Sessionens konto (inte standardkontot)
tabs-session-api = Sessionens API-anslutning ({ $model })
tabs-header-account = Konto: { $account }
tabs-files = Filer
tabs-files-tip = Öppna filerna i sessionens mapp
tabs-last-active = Senast aktiv { $ago }
tabs-cost = Kostnad ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Flera repon…
tabs-repos-tip = Välj ett repo att öppna på GitHub
tabs-repos-count = Repon ({ $count })
tabs-repo-on-github = Öppna på GitHub
tabs-repo-without-github = Inte på GitHub
tabs-repo-without-github-tip = Repot har ingen GitHub-remote (origin)
tabs-branches = Brancher…
tabs-branches-tip = Öppna branchgrafen och växla mellan repon
tabs-branch-tip = Öppna branchgrafen
tabs-branch-on-github = Öppna på GitHub

tabs-island-more = Tilläggspaneler
tabs-island-close = Fäll ihop sidhuvudet
