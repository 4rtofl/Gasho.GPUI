# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Accueil
sidebar-devices = Appareils
sidebar-devices-update = Mise à jour
sidebar-plugins = Plugins
sidebar-automations = Automatisations
sidebar-more = Plus d’outils
sidebar-more-plugin = Plugin { $name }
sidebar-more-settings = Personnaliser la barre latérale
sidebar-settings = Paramètres
sidebar-accounts = Comptes
sidebar-accounts-login = Se connecter
sidebar-mark-updates = { $count ->
    [one] { $count } mise à jour disponible
   *[other] { $count } mises à jour disponibles
}
sidebar-mark-notices = { $count ->
    [one] { $count } notification
   *[other] { $count } notifications
}
sidebar-mark-update = Mise à jour disponible
sidebar-reconnecting = Reconnexion…

## The Reactions

sidebar-reactions-none = Aucune Reaction pour le moment
sidebar-reactions-unfold = Développer
sidebar-reactions-fold = Réduire
sidebar-reactions-by-run = Dernières exécutées en premier
sidebar-reactions-not-run = Pas encore exécutée

## The list of worktrees

sidebar-worktrees = Worktrees
sidebar-worktrees-of = Worktrees · { $repos }
sidebar-clone = Cloner un dépôt
sidebar-order-reset = Rétablir l’ordre de dernière utilisation
sidebar-list-not-started = N’a pas encore démarré
sidebar-list-not-shown = Les worktrees sont affichés, car la liste du plugin { $plugin } n’est pas disponible (raison indiquée sur l’écran du plugin).
sidebar-list-trouble = Liste des sessions de la barre latérale : { $why }
sidebar-worktree-deleting = Suppression
sidebar-worktree-waiting = En attente
sidebar-worktree-unfold = Développer
sidebar-worktree-fold = Réduire
sidebar-worktree-branch = Branche { $branch }
sidebar-worktree-folder = Dossier { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtrer par dépôt
sidebar-filter-grouping = Regrouper par
sidebar-filter-flat = Aucun groupe
sidebar-filter-by-repo = Dépôt
sidebar-filter-by-status = En cours ou inactifs
sidebar-filter-by-hand = Vos propres statuts
sidebar-filter-view = Affichage
sidebar-filter-nest = Imbriquer les worktrees
sidebar-filter-manage = Ajouter ou retirer des dépôts…
sidebar-filter-button = Filtrer et regrouper
sidebar-filter-button-on = Filtrer et regrouper ({ $states })
sidebar-filter-on-repos = filtre : { $repos }
sidebar-filter-on-grouping = regroupement : { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Réponse attendue
sidebar-group-waiting-tip = Worktrees dont une session attend votre réponse à une demande d’autorisation ou à une question, ou l’approbation d’un plan
sidebar-group-busy = En cours
sidebar-group-busy-tip = Worktrees avec une session où Claude travaille
sidebar-group-idle = Inactifs
sidebar-group-idle-tip = Worktrees où Claude est prêt pour votre prochain prompt
sidebar-group-offline-tip = Worktrees avec des sessions sur un serveur d’exécution non connecté
sidebar-group-none = Aucune session
sidebar-group-none-tip = Worktrees sans session (sessions terminées ou worktrees des dépôts ajoutés, y compris sur un serveur d’exécution non connecté)
sidebar-group-other = Autres
sidebar-group-outside = Hors dépôts
sidebar-group-outside-tip = { $machine } · Dossiers hors dépôts
sidebar-group-folder-unknown = Dossier inconnu
sidebar-group-waiting-count = { $count } en attente

## Starting a session from a heading

sidebar-launch-in = Démarrer une nouvelle session dans { $group }
sidebar-launch-with-agent = Démarrer avec un agent
sidebar-launch-with-account = Démarrer avec un agent et un compte
sidebar-launch-failed = Impossible de démarrer la session.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Reprise
sidebar-state-waiting = En attente
sidebar-state-failed = Erreur
sidebar-failed-tip-reason = { $name } : { $reason }
sidebar-failed-tip-more = { $count } de plus

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Saisissez un nom.
sidebar-name-too-long = Un nom peut contenir jusqu’à { $count } caractères.
sidebar-name-control = Un nom ne peut contenir ni saut de ligne ni caractère de contrôle.
sidebar-delete-outside = Les dossiers hors d’un dépôt Git ne peuvent pas être supprimés depuis Gasho.
sidebar-delete-main = Le worktree principal d’un dépôt (le dossier du dépôt lui-même) ne peut pas être supprimé.
sidebar-delete-outdated = Sur { $machine }, gasho-daemon est trop ancien pour supprimer des worktrees. Mettez gasho-daemon à jour.
sidebar-remove-outdated = Sur { $machine }, gasho-daemon est trop ancien pour retirer des dépôts. Mettez gasho-daemon à jour.
sidebar-remove-not-added = Ce dépôt n’a pas été ajouté sur { $machine }.
