# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } conversație este deschisă în afara Gasho
    [few] { $count } conversații sunt deschise în afara Gasho
   *[other] { $count } de conversații sunt deschise în afara Gasho
}
tabs-outside-move = Mută în Gasho

## The tabs

tabs-header-hide = Ascunde antetul
tabs-header-show = Afișează antetul
tabs-launch = Pornește o sesiune nouă în acest worktree
tabs-delete-asks = Șterge…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Cont: { $account }
tabs-background = { $count ->
    [one] { $count } sarcină rulează în fundal
    [few] { $count } sarcini rulează în fundal
   *[other] { $count } de sarcini rulează în fundal
}
tabs-order-not-saved = Nu s-a putut salva ordinea filelor. { $error }
tabs-not-pinned = Nu s-a putut fixa fila.
tabs-not-unpinned = Nu s-a putut anula fixarea filei.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Redeschide o conversație anterioară
tabs-history = Conversații anterioare
tabs-history-agent-account = Cont { $agent }
tabs-history-own-account = Același ca înainte
tabs-history-loading = Se încarcă…
tabs-history-untitled = (Conversație fără titlu)
tabs-history-empty = Nu există conversații anterioare de redeschis.
tabs-history-open = Deschide

## The header

tabs-home = Acasă
tabs-session-account = Contul acestei sesiuni (nu cel implicit)
tabs-session-api = Conexiunea API a acestei sesiuni ({ $model })
tabs-header-account = Cont: { $account }
tabs-files = Fișiere
tabs-files-tip = Deschide fișierele din folderul acestei sesiuni
tabs-last-active = Ultima activitate: { $ago }
tabs-cost = Cost ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Mai multe depozite…
tabs-repos-tip = Alege un depozit de deschis pe GitHub
tabs-repos-count = Depozite ({ $count })
tabs-repo-on-github = Deschide pe GitHub
tabs-repo-without-github = Nu este pe GitHub
tabs-repo-without-github-tip = Nu are un depozit la distanță pe GitHub (origin)
tabs-branches = Ramuri…
tabs-branches-tip = Deschide graful ramurilor și comută între depozite
tabs-branch-tip = Deschide graful ramurilor
tabs-branch-on-github = Deschide pe GitHub

tabs-island-more = Panourile pluginurilor
tabs-island-close = Restrânge antetul
