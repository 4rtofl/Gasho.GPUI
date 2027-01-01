# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] Er is { $count } gesprek open buiten Gasho
   *[other] Er zijn { $count } gesprekken open buiten Gasho
}
tabs-outside-move = Naar Gasho verplaatsen

## The tabs

tabs-header-hide = Header verbergen
tabs-header-show = Header tonen
tabs-launch = Nieuwe sessie starten in deze worktree
tabs-delete-asks = Verwijderen…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Account: { $account }
tabs-background = { $count ->
    [one] { $count } taak actief op de achtergrond
   *[other] { $count } taken actief op de achtergrond
}
tabs-order-not-saved = Kon de volgorde van de tabbladen niet opslaan. { $error }
tabs-not-pinned = Kon het tabblad niet vastzetten.
tabs-not-unpinned = Kon het tabblad niet losmaken.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Een eerder gesprek heropenen
tabs-history = Eerdere gesprekken
tabs-history-agent-account = Account voor { $agent }
tabs-history-own-account = Zelfde account als toen
tabs-history-loading = Laden…
tabs-history-untitled = (Gesprek zonder titel)
tabs-history-empty = Er zijn geen eerdere gesprekken om te heropenen.
tabs-history-open = Openen

## The header

tabs-home = Home
tabs-session-account = Het account van deze sessie (niet de standaard)
tabs-session-api = API-verbinding van deze sessie ({ $model })
tabs-header-account = Account: { $account }
tabs-files = Bestanden
tabs-files-tip = De bestanden in de map van deze sessie openen
tabs-last-active = Laatst actief: { $ago }
tabs-cost = Kosten ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Meerdere repository’s…
tabs-repos-tip = Een repository kiezen om op GitHub te openen
tabs-repos-count = Repository’s ({ $count })
tabs-repo-on-github = Openen op GitHub
tabs-repo-without-github = Niet op GitHub
tabs-repo-without-github-tip = Deze repository heeft geen GitHub-remote (origin)
tabs-branches = Branches…
tabs-branches-tip = De branchgrafiek openen en tussen repository’s wisselen
tabs-branch-tip = De branchgrafiek openen
tabs-branch-on-github = Openen op GitHub

tabs-island-more = Panelen van plug-ins
tabs-island-close = Header inklappen
