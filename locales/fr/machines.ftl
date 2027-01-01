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
