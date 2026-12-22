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
plugins-permissions = Autorisations : { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Échec sur au moins un serveur d’exécution.
plugins-old-daemon = Un gasho-daemon est trop ancien.
plugins-not-in-catalog = Il n’est pas dans le catalogue GashoPlugins.
plugins-absorbed = Désormais intégré à Gasho. Désinstallez-le.
plugins-two-themes = Plusieurs thèmes sont activés, et c’est { $theme } qui est utilisé. Désactivez ceux que vous n’utilisez pas.
plugins-version-needs-api = { $version } nécessite l’API { $api }.
plugins-needs-api = Incompatible avec ce Gasho (API { $api } requise).
plugins-disabled = Il est désactivé.
plugins-in-development = En développement (lié depuis un dossier)
plugins-web-part = Ses ajouts aux écrans ne fonctionnent que dans un navigateur, pas dans l’application de bureau.

## Its detail

plugins-asks-nothing = N’agit ni sur les sessions ni sur les worktrees
plugins-where = Où il s’exécute
plugins-where-everywhere = Dans l’application et sur tous les serveurs d’exécution
plugins-where-app = Dans l’application uniquement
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
plugins-waiting = Une autre modification est encore en cours.
plugins-is-missing = Le plugin n’est pas installé.
plugins-is-disabled = Le plugin est désactivé.
plugins-api-unsupported = Cette version de l’API de plugins n’est pas prise en charge.
plugins-result-unknown = La connexion au serveur Gasho a été perdue : le résultat est inconnu.
