# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Pour l’utiliser, mettez gasho-daemon à jour vers la version 0.9.0 ou ultérieure sur { $name }.
dialogs-working-server = Serveur d’exécution
dialogs-sessions = { $count ->
    [one] { $count } session
   *[other] { $count } sessions
}
dialogs-rename-run = Renommer
dialogs-renaming = Renommage…
dialogs-not-renamed = Échec du renommage
dialogs-not-deleted = Échec de la suppression
dialogs-not-removed = « { $name } » : { $error }
dialogs-session-gone = Session introuvable

## Registering repositories

dialogs-repos-title = Ajouter ou retirer des dépôts
dialogs-repos-note = Les worktrees d’un dépôt ajouté s’affichent dans la barre latérale même sans conversation dans Gasho. Chaque serveur d’exécution a ses propres dépôts.
dialogs-repos-no-server = Il n’y a aucun serveur d’exécution.
dialogs-repos-old = Le gasho-daemon de ce serveur d’exécution est trop ancien pour ajouter des dépôts. Mettez gasho-daemon à jour.
dialogs-repos-offline = Les dépôts que vous avez ajoutés s’afficheront ici une fois la connexion établie.
dialogs-repos-none = Aucun dépôt n’a été ajouté.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
   *[other] { $count } worktrees
}
dialogs-repos-unregister = Retirer
dialogs-repos-unregistering = Retrait…
dialogs-repos-not-unregistered = Échec du retrait.
dialogs-repos-offered = Dépôts à ajouter
dialogs-repos-search = Filtrer par nom ou chemin de dépôt
dialogs-repos-no-match = Aucun dépôt correspondant.
dialogs-repos-offers-old = Le gasho-daemon de ce serveur d’exécution est trop ancien pour suggérer des dépôts. Mettez gasho-daemon à jour pour voir des suggestions.
dialogs-repos-none-trusted = Aucun dépôt Git dans les dossiers auxquels Claude Code fait confiance.
dialogs-repos-all-registered = Tous les dépôts des dossiers auxquels Claude Code fait confiance ont déjà été ajoutés.
dialogs-repos-other-folder = Ajouter un dossier absent de la liste (pour un worktree ou un dossier de worktrees, c’est leur dépôt qui est ajouté)
dialogs-repos-register = Ajouter
dialogs-repos-not-absolute = Saisissez le chemin absolu du dossier.
dialogs-repos-registered = Ajouté : { $path }
dialogs-repos-not-registered = Échec de l’ajout.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Retirer ce dépôt ?
dialogs-repo-unregister-does = Retire { $name } des dépôts ajoutés sur { $server }. Ses dossiers et ses fichiers ne sont pas supprimés.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree avec des sessions ({ $sessions }) restera ensuite dans la liste.
   *[other] { $count } worktrees avec des sessions ({ $sessions }) resteront ensuite dans la liste.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree sans session disparaîtra de la liste.
   *[other] { $count } worktrees sans session disparaîtront de la liste.
}
dialogs-repo-unregister-run = Retirer
dialogs-repo-unregister-running = Retrait…
dialogs-repo-unregister-failed = Impossible de retirer le dépôt.

## Naming a worktree, and several at once

dialogs-worktree-name-note = La barre latérale affiche ce nom à la place de la branche, sur tous les appareils. Effacez le nom pour revenir à la branche.
dialogs-worktree-name-clear = Effacer le nom
dialogs-worktree-names-title = { $count ->
    [one] Renommer { $count } worktree
   *[other] Renommer { $count } worktrees
}
dialogs-worktree-names-note = Remplace le texte recherché partout dans les noms actuels (ou dans la branche, s’il n’y a pas de nom).
dialogs-worktree-names-search = Rechercher
dialogs-worktree-names-replace = Remplacer par
dialogs-worktree-names-cleared = { $branch } (nom effacé)
dialogs-worktree-names-unchanged = Aucun changement
dialogs-worktree-names-run = Renommer ({ $count })

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Supprimer ce worktree ?
dialogs-worktree-remove-does = Supprime les fichiers sur le disque (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Termine { $count } session et supprime les fichiers sur le disque (git worktree remove).
   *[other] Termine { $count } sessions et supprime les fichiers sur le disque (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Quitte Claude Code dans { $count } session et supprime les fichiers sur le disque (git worktree remove).
   *[other] Quitte Claude Code dans { $count } sessions et supprime les fichiers sur le disque (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Les sessions encore en cours s’arrêteront en plein travail.
dialogs-worktree-remove-kept = Les conversations restent sur { $server }.
dialogs-worktree-remove-branch = Supprimer aussi la branche locale { $branch }
dialogs-worktree-remove-forced = Abandonner les modifications et supprimer
dialogs-worktree-no-branch = (aucune)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } modification non commitée
   *[other] { $count } modifications non commitées
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } commit non poussé
   *[other] { $count } commits non poussés
}
dialogs-worktree-kept = Non supprimé, car il contient : { $changes }. La suppression les ferait perdre.
dialogs-worktree-removing = Suppression en cours.
dialogs-worktree-server-gone = Son serveur d’exécution n’est plus dans la liste.
dialogs-bulk-remove-title = { $count ->
    [one] Supprimer { $count } worktree ?
   *[other] Supprimer { $count } worktrees ?
}
dialogs-bulk-remove-kept = Les conversations restent sur leurs serveurs d’exécution.
dialogs-bulk-remove-left-out = Worktrees qui ne seront pas supprimés
dialogs-bulk-remove-branches = Supprimer aussi leurs branches locales
dialogs-bulk-remove-has = Contient : { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree n’a pas été supprimé, car il contient des modifications non commitées ou des commits non poussés. La suppression les ferait perdre.
   *[other] { $count } worktrees n’ont pas été supprimés, car ils contiennent des modifications non commitées ou des commits non poussés. La suppression les ferait perdre.
}
dialogs-bulk-remove-done = Supprimé
dialogs-bulk-remove-run = { $count ->
    [one] Supprimer { $count } worktree
   *[other] Supprimer { $count } worktrees
}
dialogs-bulk-remove-running = Suppression… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Déplacer les conversations de ce worktree vers Gasho ?
dialogs-end-outside-note = Quitte Claude Code dans ces conversations, ouvertes hors de Gasho (dans Orca ou un terminal).
dialogs-end-outside-working = Quitte Claude Code dans ces conversations, ouvertes hors de Gasho (dans Orca ou un terminal). Les conversations encore en cours s’arrêteront en plein travail.
dialogs-end-outside-kept = Les conversations restent sur { $server }. Vous pouvez rouvrir dans Gasho celles que vous voulez poursuivre, depuis les conversations passées à gauche des onglets.
dialogs-end-outside-run = Quitter Claude Code
dialogs-end-outside-running = Fermeture…
dialogs-end-outside-failed = Impossible de quitter Claude Code
dialogs-end-outside-changed = Les conversations, ou leur état, ont changé. Vérifiez la liste, puis cliquez à nouveau sur « Quitter Claude Code ».
dialogs-end-outside-none-left = Il n’y a plus de session à terminer hors de Gasho.
dialogs-end-outside-no-server = Le serveur d’exécution est introuvable.
dialogs-end-outside-offline = Le serveur d’exécution est hors ligne.
dialogs-end-outside-old = Ce serveur d’exécution ne permet pas de terminer les sessions hors de Gasho.

## Forking a session

dialogs-fork-title = Créer un fork
dialogs-fork-note = Démarre une nouvelle session dans le même dossier avec la conversation jusqu’ici. Vous pouvez continuer à utiliser la session d’origine.
dialogs-fork-name = Nom de la nouvelle session (affiché aussi dans l’application officielle)
dialogs-fork-name-codex = Nom de la nouvelle session (affiché aussi dans Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Saisissez un nom.
dialogs-fork-name-long = Le nom peut contenir jusqu’à 60 caractères.
dialogs-fork-name-control = Le nom ne peut contenir ni saut de ligne ni caractère de contrôle.
dialogs-fork-account-own = { $name } (comme la session d’origine)
dialogs-fork-run = Créer le fork
dialogs-fork-running = Démarrage…
dialogs-fork-failed = Impossible de créer le fork de la session.
dialogs-fork-opened = Le fork est ouvert.

## Renaming a session

dialogs-session-rename-claude = Modifie le nom dans Gasho et dans l’application officielle. Claude Code en est informé par /rename (s’il travaille, une fois qu’il a terminé).
dialogs-session-rename-codex = Modifie le nom dans Gasho et dans Codex.
dialogs-session-rename-antigravity = Modifie le nom dans Gasho. Le titre de la conversation dans Antigravity ne change pas.
dialogs-session-rename-qwen = Modifie le nom dans Gasho. Le titre de la conversation dans Qwen Code ne change pas.
dialogs-session-renamed = Le nom a été modifié.
dialogs-session-not-renamed = Impossible de modifier le nom.

## Deleting a session

dialogs-session-remove-title = Supprimer cette session ?
dialogs-session-remove-does = Retire la session « { $name } » de la liste de Gasho.
dialogs-session-remove-does-claude = Quitte Claude Code dans la session « { $name } » et la retire de la liste de Gasho.
dialogs-session-remove-stops = { " " }Elle s’arrête en plein travail.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } message en attente ne sera pas envoyé.
   *[other] { " " }{ $count } messages en attente ne seront pas envoyés.
}
dialogs-session-remove-kept = La conversation reste sur { $server }. Vous pouvez la rouvrir depuis les conversations passées, à gauche des onglets.
dialogs-session-remove-kept-terminal = La conversation reste sur { $server }. Vous pouvez la rouvrir avec { $command } dans un terminal.
dialogs-session-remove-kept-codex = La conversation reste dans Codex. Vous pouvez l’ouvrir avec codex resume sur { $server }.
dialogs-session-remove-kept-agent = La conversation reste dans { $agent } sur { $server }. Vous pouvez la rouvrir depuis les conversations passées, à gauche des onglets (sans les images envoyées).

## The menus a right click opens

dialogs-menu-rename = Renommer…
dialogs-menu-delete = Supprimer…
dialogs-menu-unregister = Retirer…
dialogs-menu-unregister-named = Retirer { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree sélectionné
   *[other] { $count } worktrees sélectionnés
}
dialogs-menu-worktrees-kept = Aucun des worktrees sélectionnés ne peut être supprimé.
dialogs-menu-fork = Créer un fork…
dialogs-menu-pin = Épingler l’onglet
dialogs-menu-unpin = Désépingler l’onglet
dialogs-menu-account-add = Ajouter sur { $server }
dialogs-menu-account-add-old = Mettez gasho-daemon à jour pour l’utiliser
dialogs-menu-account-default = Utiliser par défaut pour { $provider }
dialogs-menu-account-cvp = CVP activé
dialogs-menu-account-cvp-note = Affiche « CVP » à côté du nom du modèle dans les sessions Opus, Sonnet et Mythos
dialogs-menu-account-remove = Retirer…
dialogs-menu-account-logout = Déconnecter…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Confirmation
dialogs-plugin-button-yes = Continuer
