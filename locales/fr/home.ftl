# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Accueil
home-server-count = { $count ->
    [one] { $count } serveur d’exécution
   *[other] { $count } serveurs d’exécution
}
home-session-count = { $count ->
    [one] { $count } session
   *[other] { $count } sessions
}
home-new-session = Nouvelle session
home-reset-order = Réinitialiser
home-reset-order-tip = Remet les tuiles dans leur ordre d’origine
home-order-not-saved = Impossible d’enregistrer l’ordre des tuiles. { $error }
home-tile-move = Faire glisser pour déplacer (ou utiliser les flèches du clavier)

## The numbers at the top

home-busy = En cours
home-waiting = Réponse attendue
home-idle = Inactives
home-sent = Prompts envoyés
home-tokens = Tokens
home-names-more = { $count ->
    [one] { $names } et { $count } autre
   *[other] { $names } et { $count } autres
}
home-names-none = Aucune
home-last-day = Dernières 24 h
home-last-day-both = Dernières 24 h (Claude Code et Codex)
home-last-day-subagents = Dernières 24 h (avec sous-agents)
home-day-before = Par rapport aux 24 heures précédentes
home-time-range = { $from }–{ $to }
home-hour-range = { $from } h – { $to } h

## The sessions

home-sessions = Sessions
home-sessions-none = Aucune session démarrée depuis Gasho pour le moment.
home-sessions-loading = En attente de la liste…
home-start-session = Démarrer une session
home-show-less = Afficher moins
home-show-all = Tout afficher ({ $count })
home-queued = { $count } à envoyer
home-session-tokens = { $total } tokens
home-session-tokens-with = Tokens utilisés jusqu’ici par cette session (sous-agents compris)
home-session-tokens-without = Tokens utilisés jusqu’ici par cette session (sans les sous-agents)
home-cost = { $cost } $
home-needs-permission = Demande d’autorisation
home-needs-answer = Question en attente
home-waits-for-answer = Attend votre réponse à une question
home-waits-for-plan = Attend que vous approuviez le plan
home-waits = Attend votre réponse

## The notifications

home-notifications = Notifications
home-notifications-count = { " " }({ $count })
home-notifications-spread = Déplier
home-notifications-stack = Empiler
home-notifications-read = Tout marquer lu
home-notifications-none = Aucune nouvelle notification

## The tokens

home-breakdown = Répartition des tokens (dernières 24 heures)
home-breakdown-none = Aucun token utilisé au cours des dernières 24 heures.
home-tokens-input = Entrée
home-tokens-output = Sortie
home-tokens-cache-write = Écritures en cache
home-tokens-cache-read = Lectures du cache
home-tokens-cache-read-note = Les lectures du cache correspondent à la conversation jusque-là, relue à chaque fois.
home-heatmap = Carte thermique des tokens
home-heatmap-loading = Chargement…
home-heatmap-none = Aucun token utilisé pour le moment. Dès qu’une session démarrée depuis Gasho en utilisera, la quantité de chaque jour s’affichera ici.
home-heatmap-outdated = Aucun gasho-daemon n’envoie le nombre de tokens par jour. Mettez gasho-daemon à jour pour le voir ici.
home-heatmap-note = Les jours suivent l’heure du Japon. Les sous-agents sont compris.
home-heatmap-note-both = Les jours suivent l’heure du Japon. Les sous-agents sont compris pour Claude Code, mais pas pour Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokens
home-heatmap-less = Moins
home-heatmap-more = Plus
home-heatmap-best = Pic : { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } sur un an
home-heatmap-months = { $total } { $unit } sur { $count } mois
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } sur { $count } semaine
   *[other] { $total } { $unit } sur { $count } semaines
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] { $count } fichier envoyé
   *[other] { $count } fichiers envoyés
}
home-did-send-prompt = Prompt envoyé
home-did-what = { $did } : { $what }
home-did-allow = Autorisé
home-did-allow-always = Toujours autorisé
home-did-deny = Refusé
home-did-answer = Réponse à une question
home-did-approve = Plan approuvé
home-did-revise = Modifications du plan demandées
home-did-answer-permission = Réponse à une demande d’autorisation
home-did-stop-at-question = Arrêt sans répondre à la question
home-did-stop-at-plan = Arrêt sans approuver le plan
home-did-screen = Action à l’écran
home-did-screen-times = { $count ->
    [one] { $count } action à l’écran
   *[other] { $count } actions à l’écran
}
home-did-screen-times-on = { $count ->
    [one] { $count } action à l’écran · { $device }
   *[other] { $count } actions à l’écran · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } action à l’écran · { $device } et autres
   *[other] { $count } actions à l’écran · { $device } et autres
}
home-did-enable-plugin = Plugin activé
home-did-disable-plugin = Plugin désactivé
home-did-move-plugin = Serveurs d’exécution d’un plugin modifiés
home-did-set-plugin = Paramètre d’un plugin modifié
home-did-add-plugin = Plugin ajouté
home-did-update-plugin = Plugin mis à jour
home-did-remove-plugin = Plugin désinstallé
home-did-update-daemon = gasho-daemon mis à jour
home-did-open-terminal = Terminal ouvert
home-did-close-terminal = Terminal fermé
home-did-end-terminal = Terminal arrêté
home-did-create-folder = Dossier créé
home-did-start = Démarrage
home-did-trust-and-start = Confiance accordée et démarrage
home-did-clone = Clonage
home-did-add-repo = Dépôt ajouté
home-did-remove-repo = Dépôt retiré
home-did-create-file = Fichier créé
home-did-save-file = Fichier enregistré
home-did-interrupt = Travail arrêté
home-did-stop-task = Tâche en arrière-plan arrêtée
home-did-stop-tasks = Toutes les tâches en arrière-plan arrêtées
home-did-rename = Renommage
home-did-rename-unnamed = Session renommée
home-did-fork = Fork
home-did-fork-unnamed = Fork d’une session créé
home-did-delete = Suppression
home-did-delete-unnamed = Session supprimée
home-did-pin = Onglet épinglé
home-did-unpin = Onglet désépinglé
home-did-end-outside = Conversation hors de Gasho terminée
home-did-delete-worktree = Worktree supprimé
home-did-delete-worktree-force = Worktree supprimé (modifications abandonnées)
home-operations = Actions récentes
home-operations-none = Aucune action pour le moment.
home-operation-of-plugin = Plugin
home-operation-of-ended = Session terminée

## The working servers

home-machines = Serveurs d’exécution
home-machines-none = Aucun serveur d’exécution associé.
home-machine-sessions = { $count ->
    [one] { $count } session
   *[other] { $count } sessions
}
home-machine-can-update = { $facts } (mise à jour disponible)
home-machine-offline = Hors ligne · Dernière connexion { $when }

## The memory

home-memory = Mémoire
home-memory-caution = Attention
home-memory-warning = Alerte
home-memory-unsupported = Non pris en charge
