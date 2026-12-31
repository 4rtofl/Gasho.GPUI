# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugins
plugins-search = Rechercher par nom ou fonction
plugins-tab-installed = Installés
plugins-tab-find = Parcourir
plugins-tab-updates = Mises à jour
plugins-none-match = Aucun plugin correspondant.
plugins-none-to-update = Aucun plugin à mettre à jour.
plugins-none-installed = Aucun plugin installé pour le moment.
plugins-no-catalog = Il n’y a pas de catalogue GashoPlugins.
plugins-catalog-loading = Chargement du catalogue…
plugins-catalog-empty = GashoPlugins ne contient aucun plugin.
plugins-catalog-not-loaded = Le catalogue n’a pas encore été chargé.
plugins-on-server = Les plugins installés sur le serveur Gasho.
plugins-catalog-failed = Impossible de charger le catalogue : { $why }

## Updating them all

plugins-update-all = Tout mettre à jour ({ $count })
plugins-updating-all = Mise à jour ({ $index }/{ $total }) : { $name }
plugins-update-all-ask = { $count ->
    [one] Mettre à jour { $count } plugin ?
   *[other] Mettre à jour { $count } plugins ?
}
plugins-update-all-how = Les nouvelles versions sont téléchargées depuis GashoPlugins et mises en place une par une. Chacune est utilisée immédiatement, sur les écrans ouverts et dans gasho-daemon.
plugins-update-all-failed-one = Un plugin dont la mise à jour échoue reste tel quel, et les autres se poursuivent.
plugins-update-all-leaving = Si vous quittez cet écran, la mise à jour du plugin en cours se termine, mais les suivants ne sont pas mis à jour.
plugins-confirm-update = Mettre à jour

## A card and its button

plugins-actions = { $count ->
    [one] { $count } action
   *[other] { $count } actions
}
plugins-asks = Ce qu’il demande à Gasho de faire
plugins-runs = Commandes qu’il exécute
plugins-install = Installer
plugins-installing = Installation…
plugins-installed = Installé
plugins-is-installed = Installé
plugins-update = Mettre à jour
plugins-updating = Mise à jour…
plugins-updated = Mis à jour

## What a plugin may do, one to a line

plugins-may-input = Envoyer des messages aux sessions
plugins-may-launch = Démarrer des sessions
plugins-may-remove-session = Supprimer des sessions
plugins-may-remove-worktree = Supprimer des worktrees
plugins-may-notification = Recevoir les notifications des sessions
plugins-may-terminal = Ouvrir des terminaux
plugins-may-process = Exécuter des commandes
plugins-may-github-read = Lire des données sur GitHub
plugins-may-github-write = Écrire sur GitHub
plugins-may-files-read = Lire les fichiers des dépôts
plugins-may-session-read = Lire les conversations des sessions
plugins-may-session-ask = Poser des questions à une copie d’une session
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Autorisations : { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Échec sur au moins un serveur d’exécution.
plugins-old-daemon = Un gasho-daemon est trop ancien.
plugins-old-daemons = gasho-daemon est trop ancien sur { $servers } : cette version du plugin ne s’y exécutera pas. Mettez d’abord gasho-daemon à jour.
plugins-old-daemons-of-all = gasho-daemon est trop ancien sur { $servers }, donc les nouvelles versions de ces plugins ne s’y exécuteront pas : { $plugins }. Mettez d’abord gasho-daemon à jour.
plugins-not-in-catalog = Il n’est pas dans le catalogue GashoPlugins.
plugins-absorbed = Désormais intégré à Gasho. Désinstallez-le.
plugins-two-themes = Plusieurs thèmes sont activés, et c’est { $theme } qui est utilisé. Désactivez ceux que vous n’utilisez pas.
plugins-version-needs-api = { $version } nécessite l’API { $api }.
plugins-needs-api = Incompatible avec ce Gasho (API { $api } requise).
plugins-disabled = Il est désactivé.
plugins-in-development = En développement (lié depuis un dossier)
plugins-web-part = Ses ajouts aux écrans ne fonctionnent que dans un navigateur, pas dans l’application de bureau.
plugins-component-views = Ses ajouts aux écrans ne fonctionnent pas dans ce Gasho (ils fonctionnent dans Gasho Canary).

## Its detail

plugins-asks-nothing = N’agit ni sur les sessions ni sur les worktrees
plugins-where = Où il s’exécute
plugins-where-everywhere = Dans l’application et sur tous les serveurs d’exécution
plugins-where-app = Dans l’application uniquement
plugins-where-hub = Dans l’application et sur le serveur Gasho
plugins-where-hub-and-everywhere = Dans l’application, sur le serveur Gasho et sur tous les serveurs d’exécution
plugins-where-unknown = Il peut aussi s’exécuter en dehors de l’application
plugins-open-settings = Ouvrir les paramètres de ce plugin
plugins-enabled-at-once = Il est activé dès son installation.
plugins-detail-installing = Installation…
plugins-detail-updating = Mise à jour…
plugins-detail-changing = Modification…
plugins-update-to = Mettre à jour vers v{ $version }
plugins-enable = Activer
plugins-disable = Désactiver
plugins-remove = Désinstaller
plugins-remove-link = Désinstaller (supprimer le lien)
plugins-disabled-everywhere = Il est désactivé : il ne s’exécute sur aucun serveur d’exécution.
plugins-no-working-servers = Aucun serveur d’exécution associé pour le moment.

## How its part on a working server stands

plugins-state-running = En marche
plugins-state-stopped = Démarrage
plugins-state-off = À l’arrêt
plugins-state-old = gasho-daemon est trop ancien
plugins-state-failed = Échec

## Before it is installed

plugins-install-ask = Installer { $name } ?
plugins-version-description = { $version } · { $description }
plugins-install-note = Il est activé dès son installation. Les plugins s’exécutent avec les mêmes autorisations que les écrans de Gasho.
plugins-install-servers = La partie destinée aux serveurs d’exécution fonctionne sur tous, y compris ceux que vous associerez plus tard.

## Removing it, with 元に戻す

plugins-removed = Plugin désinstallé : { $name }
plugins-restored = Plugin restauré : { $name }

## Its settings

plugins-setting-shared = Commun à tous les appareils
plugins-not-a-number = Saisissez un nombre.

## Errors

plugins-not-installed-now = Échec de l’installation.
plugins-not-updated = Échec de la mise à jour.
plugins-not-updated-to = Échec de la mise à jour vers { $version }.
plugins-not-removed = Échec de la désinstallation.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Le plugin n’est pas installé.
plugins-is-disabled = Le plugin est désactivé.
plugins-api-unsupported = Cette version de l’API de plugins n’est pas prise en charge.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Ce plugin n’a pas de composant qui s’exécute dans l’application (app).
plugins-part-newer-api = Ce Gasho peut exécuter la partie app des plugins jusqu’à l’API { $api } (ce plugin nécessite l’API { $wanted }).
plugins-part-disabled = { $name } est désactivé.
plugins-part-unavailable = La partie app des plugins ne peut pas s’exécuter sur cet ordinateur.
plugins-part-not-here = La partie app des plugins ne peut pas s’exécuter sur cet écran.
plugins-part-no-wasmtime = Impossible de préparer wasmtime : { $error }
plugins-part-no-thread = Impossible de lancer le thread du plugin : { $error }
plugins-part-no-runtime = Impossible de préparer l’environnement d’exécution du plugin : { $error }
plugins-part-stopped = Le plugin s’est arrêté.
plugins-part-panicked = Le plugin a été arrêté, car Gasho a rencontré un problème en l’exécutant.
plugins-part-failed = Une erreur s’est produite. Consultez le journal de Gasho pour en savoir plus.
plugins-component-wrong-shape = Le composant n’a pas la forme attendue : { $error }
plugins-component-too-large = Le composant est trop volumineux ({ $size } o).
plugins-component-unread = Impossible de lire le composant : { $error }
plugins-call-no-answer = Le serveur Gasho n’a pas répondu.
plugins-call-not-sent = Échec de l’envoi au serveur Gasho.
plugins-call-bad-json = La valeur n’est pas du JSON.
plugins-log-call = { $name } : { $method }
plugins-view-missing = Cette vue n’existe plus. Rouvrez-la.
plugins-view-unknown-part = Cette version de Gasho ne peut pas afficher cet élément
plugins-view-bad-tree = L’arborescence de la vue n’a pas la forme attendue.
plugins-view-no-part = La partie du plugin qui affiche cet écran n’est pas en cours d’exécution.
plugins-view-starting = Démarrage…
plugins-view-old-daemon = Le gasho-daemon de ce serveur d’exécution est trop ancien pour exécuter ce plugin. Mettez gasho-daemon à jour.
plugins-view-part-failed = Impossible d’exécuter le plugin.
plugins-view-server-missing = Le serveur d’exécution de cet écran est introuvable.
plugins-view-server-offline = Impossible d’afficher cet écran : { $server } n’est pas connecté.
plugins-view-unusable = Impossible d’afficher cet écran : { $plugin } n’est pas utilisable sur { $server } ({ $why }).
plugins-view-why-old = la version en cours d’exécution ne peut pas l’afficher
plugins-view-why-not-there = il n’y est pas installé
plugins-view-too-many = Trop d’écrans de plugins sont ouverts. Fermez les autres.
plugins-view-timed-out = L’opération a été arrêtée, car elle prenait trop de temps.
plugins-view-offline = Le serveur d’exécution est hors ligne. Vous pourrez reprendre où vous en étiez dès sa reconnexion.
plugins-view-still-loading = L’écran est en cours de chargement. Attendez un moment, puis réessayez.
plugins-view-not-sent-why = Échec de l’envoi. { $why }
plugins-view-hub-lost-unsent = Échec de l’envoi : la connexion au serveur Gasho a été perdue.
plugins-view-server-lost = La connexion au serveur d’exécution a été perdue : le résultat est inconnu.
plugins-view-server-lost-unsent = Échec de l’envoi : la connexion au serveur d’exécution a été perdue.
plugins-view-part-lost = Le plugin s’est arrêté : le résultat est inconnu.
plugins-view-part-lost-unsent = Échec de l’envoi : le plugin s’est arrêté.
plugins-view-no-terminal = Le terminal de cette session n’est pas ouvert.
plugins-number-between = Saisissez un nombre compris entre { $min } et { $max }.
plugins-number-at-least = Saisissez un nombre supérieur ou égal à { $min }.
plugins-number-at-most = Saisissez un nombre inférieur ou égal à { $max }.
plugins-view-board-keys = Déplacez la carte avec les flèches du clavier et déposez-la avec Enter. Esc la remet à sa place.
plugins-view-menu = Menu
plugins-view-details = Détails
plugins-view-pick = Choisir
plugins-view-choose = Faites un choix
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Retirer { $name }
plugins-view-lines-before = { $count ->
    [one] Afficher { $count } ligne précédente
   *[other] Afficher { $count } lignes précédentes
}
plugins-view-lines-after = { $count ->
    [one] Afficher { $count } ligne de plus
   *[other] Afficher { $count } lignes de plus
}
plugins-view-bad-image = Format illisible
plugins-view-filter = Filtrer
plugins-view-create = Créer « { $name } »
plugins-view-picker-loading = Chargement…
plugins-view-picker-none = Aucun résultat.
plugins-view-picker-more = Il y en a d’autres. Continuez à saisir le nom.
plugins-view-picker-apply = Appliquer
plugins-view-unknown-server = Serveur d’exécution inconnu : { $server }.
plugins-view-no-session = Cette session ({ $id }) est introuvable. Elle est terminée, ou gasho-daemon n’est pas connecté sur son serveur d’exécution.
plugins-view-no-worktree = Ce worktree ({ $path }) est introuvable.
plugins-view-one-talk = Un écran ne peut afficher qu’une seule conversation.
plugins-view-not-managed = Cette session n’est pas affichée, car elle n’a pas été démarrée depuis Gasho.
plugins-view-may-not-send = { $plugin } n’est pas autorisé à envoyer des messages aux sessions (permissions dans gasho-plugin.json).
plugins-view-talk-unread = Impossible de lire la conversation : { $why }
plugins-view-talk-waits = Réponse attendue. Répondez sur l’écran de la session.
plugins-view-talk-works = En cours…
plugins-no-page = Cette page n’existe pas.
plugins-no-panel = Ce panneau n’existe pas.
plugins-no-settings = Il n’y a pas d’écran de paramètres.
plugins-no-tile = Cette tuile n’existe pas.
plugins-no-view = Cet écran n’existe pas.
plugins-not-on-server = Ce plugin n’est pas installé sur le serveur Gasho.
plugins-says = { $plugin } : { $why }
plugins-list-not-moved = Impossible de déplacer « { $session } » ({ $why }).
