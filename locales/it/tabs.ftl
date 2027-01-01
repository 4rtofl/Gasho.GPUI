# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } conversazione è aperta fuori da Gasho
   *[other] { $count } conversazioni sono aperte fuori da Gasho
}
tabs-outside-move = Sposta in Gasho

## The tabs

tabs-header-hide = Nascondi intestazione
tabs-header-show = Mostra intestazione
tabs-launch = Avvia una nuova sessione in questo worktree
tabs-delete-asks = Elimina…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Account: { $account }
tabs-background = { $count } attività in esecuzione in background
tabs-order-not-saved = Impossibile salvare l’ordine delle schede. { $error }
tabs-not-pinned = Impossibile bloccare la scheda.
tabs-not-unpinned = Impossibile sbloccare la scheda.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Riapri una conversazione passata
tabs-history = Conversazioni passate
tabs-history-agent-account = Account { $agent }
tabs-history-own-account = Lo stesso di prima
tabs-history-loading = Caricamento…
tabs-history-untitled = (Conversazione senza titolo)
tabs-history-empty = Non ci sono conversazioni passate da riaprire.
tabs-history-open = Apri

## The header

tabs-home = Home
tabs-session-account = L’account di questa sessione (non quello predefinito)
tabs-session-api = Connessione API di questa sessione ({ $model })
tabs-header-account = Account: { $account }
tabs-files = File
tabs-files-tip = Apri i file nella cartella di questa sessione
tabs-last-active = Ultima attività: { $ago }
tabs-cost = Costo: ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Più repository…
tabs-repos-tip = Scegli un repository da aprire su GitHub
tabs-repos-count = Repository ({ $count })
tabs-repo-on-github = Apri su GitHub
tabs-repo-without-github = Non su GitHub
tabs-repo-without-github-tip = Non ha un remote GitHub (origin)
tabs-branches = Branch…
tabs-branches-tip = Apri il grafico dei branch e passa da un repository all’altro
tabs-branch-tip = Apri il grafico dei branch
tabs-branch-on-github = Apri su GitHub

tabs-island-more = Pannelli dei plugin
tabs-island-close = Comprimi intestazione
