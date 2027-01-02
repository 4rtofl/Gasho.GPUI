# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App peut être mise à jour
machines-can-update-both =
    { $count ->
        [one] Gasho App et { $count } machine peuvent être mises à jour
       *[other] Gasho App et { $count } machines peuvent être mises à jour
    }
machines-can-update =
    { $count ->
        [one] { $count } machine peut être mise à jour
       *[other] { $count } machines peuvent être mises à jour
    }
machines-update-all = Tout mettre à jour
machines-checking = Recherche des dernières versions
machines-all-latest = Tout est à jour
machines-updating = Mise à jour en cours
machines-restarting = Redémarrage en cours
machines-coming = Installation de Daemon

## The page of a machine

machines-not-reached = Si l’alimentation et le réseau fonctionnent, redémarrez Daemon.
machines-restart = Redémarrer Daemon
machines-software = Logiciels
machines-screen = Contrôle de l’écran
machines-connection = Connexion et versions
machines-edit = Modifier
machines-unregister-title = Dissocier « { $name } » ?

## The devices that are no machine

machines-devices = Autres appareils
machines-device-add = Ajouter un appareil
machines-devices-none = Aucun appareil n’est associé.
machines-device-add-title = Ajouter un appareil
machines-device-add-note = Ouvrez Gasho sur le nouvel appareil et saisissez l’adresse du serveur relais et ce code.
machines-device-address = Adresse
machines-device-code = Code d’association

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Mettre à jour vers { $version } ?
machines-update-one = Mettre à jour { $name } vers { $version } ?
machines-update-one-close = Mettre à jour { $name } vers { $version } ?
machines-update-lock = Gasho est inutilisable jusqu’à la fin (1 à 2 minutes).
machines-update-goes-on = Les sessions continuent.
machines-update-app-last = Gasho App est rouverte en dernier.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = machines mettre à jour mise à jour Gasho App Daemon Senju agents connexion code d’association
machines-shown-once-connected = S’affichera une fois la connexion au serveur relais établie.
machines-none = Aucune machine pour le moment
machines-count = { $count ->
    [one] { $count } machine
   *[other] { $count } machines
}
machines-lost-relay = Le serveur relais est injoignable
machines-offline = Non connecté au serveur relais
machines-db-failing = Le serveur relais ne peut pas écrire dans sa base de données
machines-does-not-check = Ce serveur relais ne recherche pas les dernières versions
machines-lost-note = Toujours injoignable plus de 2 minutes après le redémarrage. Consultez le journal de la machine.
machines-lost-relay-note = Toujours injoignable plus de 2 minutes après le redémarrage. Consultez le journal sur la machine du serveur relais.
machines-db-failed = L’écriture dans la base de données (hub.db) échoue depuis { $elapsed } (dernier échec : { $ago }). Les écrans restent à jour et utilisables, mais les événements, les notifications et les actions ne sont pas enregistrés pendant ce temps. Sur la machine du serveur relais, vérifiez l’espace disque libre et assurez-vous que l’écriture dans hub.db est possible.
machines-agy-needs-relay = Pour l’utiliser, mettez le serveur relais à jour vers { $version } ou une version ultérieure
machines-update-relay-title = Mettre à jour le serveur relais vers { $version } ?
machines-revert-relay-title = Rétablir la version { $version } du serveur relais ?
machines-restart-note = Les sessions continuent. Pendant le redémarrage (environ 10 secondes), Gasho ne reçoit rien de cette machine.

machines-gassho-on = Mode Gassho activé
machines-gassho-turn-off = Désactiver
machines-gassho-switched-on = Le mode Gassho est activé. 🙏 sera le seul emoji des réponses.
machines-gassho-switched-off = Le mode Gassho est désactivé.
machines-gassho-not-saved = Impossible d’enregistrer le paramètre du mode Gassho. { $error }
