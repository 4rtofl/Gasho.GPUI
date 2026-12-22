# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Appareils
devices-machines = Serveurs d’exécution
devices-browsers = Navigateurs
devices-add-machine = Associer un serveur d’exécution
devices-add-browser = Associer un navigateur
devices-shown-once-connected = S’affichera une fois la connexion au serveur Gasho établie.
devices-no-machines = Aucun serveur d’exécution pour le moment
devices-no-senju = Aucun Senju pour le moment

## The sentence at the top, and what it offers

devices-see-changes = Voir les changements
devices-update-all = Tout mettre à jour ({ $count })
devices-updating-all = Mise à jour ({ $index }/{ $total })
devices-updating-step = { $name } : { $step }
devices-updating-to = Mise à jour vers { $version }
devices-lost-machine = { $name } est injoignable
devices-lost-machine-latin = { $name } est injoignable
devices-lost-machine-since = Redémarrage effectué il y a plus de 2 minutes
devices-lost-hub = Le serveur Gasho est injoignable
devices-lost-hub-since = Redémarrage effectué il y a plus de 2 minutes
devices-offline = Non connecté au serveur Gasho
devices-offline-note = L’état actuel s’affichera une fois la connexion rétablie
devices-some-not-updated = Certaines mises à jour ont échoué
devices-some-not-updated-to = Certaines mises à jour vers { $version } ont échoué
devices-still-previous = { $count ->
    [one] { $count } élément est resté à la version précédente
   *[other] { $count } éléments sont restés à la version précédente
}
devices-not-logged-in = Non connecté à { $agent }
devices-not-logged-in-note = { $agent } n’est pas utilisable sur { $machine }
devices-db-failing = Le serveur Gasho ne peut pas écrire dans sa base de données
devices-db-failing-note = En attendant, les événements, les notifications et les actions ne sont pas enregistrés
devices-checking = Recherche des dernières versions
devices-update-out = { $version } est disponible
devices-can-update = Mise à jour possible : { $names }
devices-update-by-command = À mettre à jour avec une commande sur la machine même : { $names }
devices-machine-count = { $count ->
    [one] { $count } serveur d’exécution
   *[other] { $count } serveurs d’exécution
}
devices-updated-to = Mis à jour vers { $version }
devices-does-not-check = Ce serveur Gasho ne recherche pas les dernières versions
devices-check-failed = Impossible de rechercher les dernières versions
devices-latest-unknown = Les dernières versions ne sont pas encore connues
devices-all-latest = Tout est à jour
devices-checked = Vérifié { $ago }
devices-check-now = Vérifier maintenant

## The steps of an update

devices-step-install = Installation de la nouvelle version
devices-step-check = Vérification du démarrage
devices-step-wait = Attente de l’envoi des prompts en file
devices-step-restart = Changement de version et redémarrage
devices-step-trial = Essai de la nouvelle version
devices-step-unknown = En cours
devices-hub-step-check = Vérification du démarrage et de l’ouverture de la base de données
devices-hub-step-drain = Attente de la fin des commandes en cours
devices-hub-step-restart = Changement de version et redémarrage
devices-hub-step-trial = Essai de la nouvelle version (environ 1 minute ; si elle ne démarre pas, la version précédente est rétablie automatiquement)
devices-trial = Essai de la nouvelle version (si elle ne démarre pas, la version précédente est rétablie automatiquement)
devices-trial-for = Essai de la nouvelle version (environ { $length } ; si elle ne démarre pas, la version précédente est rétablie automatiquement)
devices-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
devices-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } secondes
}

## The cards

devices-hub-version-unknown = gasho-hub · version inconnue
devices-version-unknown = version inconnue
devices-not-connected-yet = Pas encore connecté
devices-this-device = Cet appareil
devices-last-seen = Dernière connexion
devices-queued = En file d’attente

## What a card says when something is to be done about it

devices-lost-machine-note = Toujours injoignable plus de 2 minutes après le redémarrage. Consultez le journal du serveur d’exécution.
devices-lost-machine-log = Ubuntu : journalctl --user -u gasho-daemon · Mac : ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Toujours injoignable plus de 2 minutes après le redémarrage. Consultez le journal sur la machine du serveur Gasho.
devices-lost-hub-log = Ubuntu : journalctl --user -u gasho-hub · Mac : ~/Library/Logs/gasho-hub.log
devices-machine-install = Cette version ne peut pas être mise à jour depuis Gasho. Mettez-la à jour une fois avec cette commande ; Gasho pourra ensuite s’en charger.
devices-machine-install-to = Cette version ne peut pas être mise à jour vers { $version } depuis Gasho. Mettez-la à jour une fois avec cette commande ; Gasho pourra ensuite s’en charger.
devices-hub-install = Cette version ne peut pas être mise à jour depuis Gasho. Exécutez une fois cette commande ; Gasho pourra ensuite s’en charger.
devices-cannot-update = Mise à jour impossible depuis Gasho.
devices-update-failed = Échec de la mise à jour vers { $version } ({ $ago }). Rien n’a été modifié.
devices-rolled-back = { $from } n’a pas démarré : { $to } a été rétablie automatiquement ({ $ago }).
devices-db-failed = L’écriture dans la base de données (hub.db) échoue depuis { $elapsed } (dernier échec : { $ago }). Les écrans restent à jour et utilisables, mais les événements, les notifications et les actions ne sont pas enregistrés pendant ce temps. Sur la machine du serveur Gasho, vérifiez l’espace disque libre et assurez-vous que l’écriture dans hub.db est possible.
devices-codex-old = Antérieur à { $version }, la version testée avec Gasho
devices-agy-missing = agy introuvable (placez-le dans le PATH, ou indiquez-le avec GASHO_AGY_BIN)
devices-agy-needs-hub = Pour l’utiliser, mettez le serveur Gasho à jour vers { $version } ou une version ultérieure

## The menu of a card

devices-menu-update = Mettre à jour vers { $version }
devices-menu-revert = Rétablir { $version }
devices-unregister = Dissocier

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Mettre à jour gasho-daemon sur « { $name } » vers { $version } ?
devices-revert-machine-title = Rétablir gasho-daemon { $version } sur « { $name } » ?
devices-update-hub-title = Mettre à jour le serveur Gasho vers { $version } ?
devices-revert-hub-title = Rétablir le serveur Gasho { $version } ?
devices-update-all-title = { $count ->
    [one] Mettre à jour { $count } élément ?
   *[other] Mettre à jour { $count } éléments ?
}
devices-update-all-title-to = { $count ->
    [one] Mettre à jour { $count } élément vers { $version } ?
   *[other] Mettre à jour { $count } éléments vers { $version } ?
}
devices-update-run = Mettre à jour
devices-revert-run = Rétablir
devices-update-starting = Lancement…
devices-changes-since = Voir les changements depuis { $version } sur GitHub
devices-changes-tip = Voir les changements sur GitHub
devices-machine-switches = Passe à { $version }, déjà installée, et redémarre gasho-daemon.
devices-machine-installs = Installe { $version }, vérifie qu’elle peut démarrer, puis l’active et redémarre gasho-daemon. En cas d’échec, rien n’est modifié.
devices-machine-restart = Les sessions continuent. Pendant le redémarrage (environ 10 secondes), Gasho ne reçoit rien de ce serveur d’exécution.
devices-machine-goes-back = Si la nouvelle version ne démarre pas correctement (arrêt en moins de { $length }), la version précédente est rétablie automatiquement.
devices-inputs-wait = { $count ->
    [one] { $count } prompt attend d’être envoyé. Le changement de version se fera après son envoi. S’il attend encore après 5 minutes, la mise à jour est annulée.
   *[other] { $count } prompts attendent d’être envoyés. Le changement de version se fera après leur envoi. S’il en reste après 5 minutes, la mise à jour est annulée.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } prompt attend d’être envoyé. Le changement de version se fera après son envoi. S’il attend encore après 5 minutes, la mise à jour de ce serveur d’exécution est annulée.
   *[other] { $count } prompts attendent d’être envoyés. Le changement de version se fera après leur envoi. S’il en reste après 5 minutes, la mise à jour de ce serveur d’exécution est annulée.
}
devices-requests-wait = { $count ->
    [one] { $count } demande d’autorisation est en attente. Après le redémarrage, vous ne pourrez plus y répondre depuis Gasho : répondez-y dans le terminal ou l’application officielle.
   *[other] { $count } demandes d’autorisation sont en attente. Après le redémarrage, vous ne pourrez plus y répondre depuis Gasho : répondez-y dans le terminal ou l’application officielle.
}
devices-hub-switches = Passe à { $version }, déjà installée, et redémarre le serveur Gasho.
devices-hub-installs = Installe { $version }, vérifie qu’elle peut démarrer et ouvrir la base de données (sur une copie), puis l’active et redémarre le serveur Gasho. En cas d’échec, rien n’est modifié.
devices-hub-drains = Avant le redémarrage, attend la fin des commandes en cours (envoi à une session, démarrage, ajout d’un plugin, etc.). Aucune nouvelle commande n’est acceptée pendant ce temps, et la mise à jour est annulée si elles ne sont pas terminées après 2 minutes.
devices-hub-restart = Pendant le redémarrage (quelques secondes), la connexion à Gasho est impossible. Les sessions continuent sur les serveurs d’exécution.
devices-hub-goes-back = Si la nouvelle version ne démarre pas correctement (arrêt en moins de 1 minute), la version précédente est rétablie automatiquement.
devices-hub-reloads = Les pages ouvertes se rechargent avec les nouveaux écrans dès la reconnexion. Une page avec un brouillon non envoyé dans la zone de saisie demande votre accord avant de se recharger.
devices-update-all-note = Les mises à jour se font de haut en bas. Les sessions continuent. Si vous quittez cet écran, les mises à jour restantes ne sont pas faites.

## Why an update did not go

devices-already-starting = La mise à jour est déjà en cours de lancement
devices-start-unconfirmed = Impossible de confirmer le lancement de la mise à jour.
devices-start-failed = Impossible de lancer la mise à jour.
devices-start-failed-why = Impossible de lancer la mise à jour
devices-not-started = Impossible de lancer la mise à jour vers { $version }. { $why }
devices-gave-up = La mise à jour vers { $version } n’était pas terminée après 10 minutes : les suivantes ont continué sans l’attendre.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Modifie le nom affiché dans la liste des appareils et la barre latérale. Ce nom est le même sur tous les appareils.
devices-rename-note = Modifie le nom affiché dans la liste des appareils. Ce nom est le même sur tous les appareils.
devices-unregistering = Dissociation…
devices-unregister-this-title = Dissocier cet appareil ?
devices-unregister-this-note = C’est l’appareil que vous utilisez en ce moment (« { $name } »). Si vous le dissociez, vous revenez à l’écran d’association et ne pouvez plus utiliser Gasho ici avant de l’associer à nouveau.
devices-unregister-title = Dissocier { $device } ?
devices-unregister-note = Il faudra l’associer à nouveau pour pouvoir l’utiliser.
devices-named = { $kind } « { $name } »
devices-kind-machine = le serveur d’exécution
devices-kind-browser = le navigateur

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Associer un appareil
devices-tab-browser = Navigateur
devices-tab-machine = Serveur d’exécution
devices-code-new = Obtenir un code
devices-code-issuing = Création du code…
devices-code-failed = Impossible d’obtenir un code.
devices-code-left = Reste { $time }
devices-code-expired = Expiré
devices-code-again = Obtenir un nouveau code
devices-register-browser = Ouvrez Gasho sur le nouvel appareil et saisissez ce code.
devices-register-machine = Exécutez cette commande sur la machine à associer.
devices-register-copy = Copier le code d’association

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code a été fermé dans { $count } conversation. Vous pouvez la rouvrir dans Gasho depuis les conversations passées, à gauche des onglets.
   *[other] Claude Code a été fermé dans { $count } conversations. Vous pouvez les rouvrir dans Gasho depuis les conversations passées, à gauche des onglets.
}
