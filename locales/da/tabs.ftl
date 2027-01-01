# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } samtale er åben uden for Gasho
   *[other] { $count } samtaler er åbne uden for Gasho
}
tabs-outside-move = Flyt til Gasho

## The tabs

tabs-header-hide = Skjul headeren
tabs-header-show = Vis headeren
tabs-launch = Start en ny session i dette worktree
tabs-delete-asks = Slet…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Konto: { $account }
tabs-background = { $count ->
    [one] { $count } opgave kører i baggrunden
   *[other] { $count } opgaver kører i baggrunden
}
tabs-order-not-saved = Kunne ikke gemme fanernes rækkefølge. { $error }
tabs-not-pinned = Kunne ikke fastgøre fanen.
tabs-not-unpinned = Kunne ikke frigøre fanen.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Genåbn en tidligere samtale
tabs-history = Tidligere samtaler
tabs-history-agent-account = { $agent }-konto
tabs-history-own-account = Samme som før
tabs-history-loading = Indlæser…
tabs-history-untitled = (Samtale uden titel)
tabs-history-empty = Der er ingen tidligere samtaler at genåbne.
tabs-history-open = Åbn

## The header

tabs-home = Hjem
tabs-session-account = Sessionens konto (ikke standardkontoen)
tabs-session-api = Sessionens API-forbindelse ({ $model })
tabs-header-account = Konto: { $account }
tabs-files = Filer
tabs-files-tip = Åbn filerne i sessionens mappe
tabs-last-active = Sidst aktiv { $ago }
tabs-cost = Pris ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Flere repositories…
tabs-repos-tip = Vælg et repository, der skal åbnes på GitHub
tabs-repos-count = Repositories ({ $count })
tabs-repo-on-github = Åbn på GitHub
tabs-repo-without-github = Ikke på GitHub
tabs-repo-without-github-tip = Det har ingen GitHub-remote (origin)
tabs-branches = Branches…
tabs-branches-tip = Åbn branchgrafen, og skift mellem repositories
tabs-branch-tip = Åbn branchgrafen
tabs-branch-on-github = Åbn på GitHub

tabs-island-more = Pluginpaneler
tabs-island-close = Fold headeren sammen
