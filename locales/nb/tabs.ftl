# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } samtale er åpen utenfor Gasho
   *[other] { $count } samtaler er åpne utenfor Gasho
}
tabs-outside-move = Flytt til Gasho

## The tabs

tabs-header-hide = Skjul toppfeltet
tabs-header-show = Vis toppfeltet
tabs-launch = Start en ny økt i dette worktreet
tabs-delete-asks = Slett …
tabs-session-of-account = { $session } ({ $account })
tabs-account = Konto: { $account }
tabs-background = { $count ->
    [one] { $count } oppgave kjører i bakgrunnen
   *[other] { $count } oppgaver kjører i bakgrunnen
}
tabs-order-not-saved = Kunne ikke lagre rekkefølgen på fanene. { $error }
tabs-not-pinned = Kunne ikke feste fanen.
tabs-not-unpinned = Kunne ikke løsne fanen.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Åpne en tidligere samtale på nytt
tabs-history = Tidligere samtaler
tabs-history-agent-account = { $agent }-konto
tabs-history-own-account = Samme som før
tabs-history-loading = Laster inn …
tabs-history-untitled = (Samtale uten tittel)
tabs-history-empty = Det finnes ingen tidligere samtaler å åpne på nytt.
tabs-history-open = Åpne

## The header

tabs-home = Hjem
tabs-session-account = Kontoen til denne økten (ikke standardkontoen)
tabs-session-api = API-tilkoblingen til denne økten ({ $model })
tabs-header-account = Konto: { $account }
tabs-files = Filer
tabs-files-tip = Åpne filene i mappen til denne økten
tabs-last-active = Sist aktiv { $ago }
tabs-cost = Kostnad ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Flere repoer …
tabs-repos-tip = Velg et repo å åpne på GitHub
tabs-repos-count = Repoer ({ $count })
tabs-repo-on-github = Åpne på GitHub
tabs-repo-without-github = Ikke på GitHub
tabs-repo-without-github-tip = Det har ingen GitHub-remote (origin)
tabs-branches = Grener …
tabs-branches-tip = Åpne grengrafen og bytt mellom repoer
tabs-branch-tip = Åpne grengrafen
tabs-branch-on-github = Åpne på GitHub

tabs-island-more = Pluginpaneler
tabs-island-close = Fold sammen toppfeltet
