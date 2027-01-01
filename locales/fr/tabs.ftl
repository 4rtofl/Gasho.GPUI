# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } conversation est ouverte hors de Gasho
   *[other] { $count } conversations sont ouvertes hors de Gasho
}
tabs-outside-move = Déplacer vers Gasho

## The tabs

tabs-header-hide = Masquer l’en-tête
tabs-header-show = Afficher l’en-tête
tabs-launch = Démarrer une nouvelle session dans ce worktree
tabs-delete-asks = Supprimer…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Compte : { $account }
tabs-background = { $count ->
    [one] { $count } tâche en arrière-plan
   *[other] { $count } tâches en arrière-plan
}
tabs-order-not-saved = Impossible d’enregistrer l’ordre des onglets. { $error }
tabs-not-pinned = Impossible d’épingler l’onglet.
tabs-not-unpinned = Impossible de désépingler l’onglet.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Rouvrir une conversation passée
tabs-history = Conversations passées
tabs-history-agent-account = Compte { $agent }
tabs-history-own-account = Compte d’origine
tabs-history-loading = Chargement…
tabs-history-untitled = (Conversation sans titre)
tabs-history-empty = Aucune conversation passée à rouvrir.
tabs-history-open = Ouvrir

## The header

tabs-home = Accueil
tabs-session-account = Compte de cette session (pas celui par défaut)
tabs-session-api = Connexion API de cette session ({ $model })
tabs-header-account = Compte : { $account }
tabs-files = Fichiers
tabs-files-tip = Ouvrir les fichiers du dossier de cette session
tabs-last-active = Dernière activité { $ago }
tabs-cost = Coût : { $cost } $

## The session's repositories and branches, in the header

tabs-repos = Plusieurs dépôts…
tabs-repos-tip = Choisir un dépôt à ouvrir sur GitHub
tabs-repos-count = Dépôts ({ $count })
tabs-repo-on-github = Ouvrir sur GitHub
tabs-repo-without-github = Pas sur GitHub
tabs-repo-without-github-tip = Aucun dépôt distant GitHub (origin)
tabs-branches = Branches…
tabs-branches-tip = Ouvrir le graphe des branches et passer d’un dépôt à l’autre
tabs-branch-tip = Ouvrir le graphe des branches
tabs-branch-on-github = Ouvrir sur GitHub

tabs-island-more = Panneaux des plugins
tabs-island-close = Replier l’en-tête
