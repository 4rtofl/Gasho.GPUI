# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Serveur Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } serveur d’exécution
   *[other] { $count } serveurs d’exécution
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } est disponible
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Mise à jour possible : { $names }
# …or does not.
together-summary-can-close = Mise à jour possible : { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] Mettre à jour { $count } élément vers { $version } ?
   *[other] Mettre à jour { $count } éléments vers { $version } ?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] Mettre à jour { $count } élément ?
   *[other] Mettre à jour { $count } éléments ?
}
together-ask-together = Les mises à jour se font en même temps. Gasho est inutilisable jusqu’à la fin (1 à 2 minutes). Les sessions continuent.
together-ask-back = Si un élément ne démarre pas correctement, sa version précédente est rétablie automatiquement.
# Only when this app is one of them.
together-ask-app-last = Cette application est rouverte en dernier. Si vous avez du texte non envoyé, une confirmation vous est demandée avant.
# The last line of the dialog of one card's update.
together-ask-lock = Gasho est inutilisable jusqu’à la fin.
together-ask-senju = Mettre à jour gasho-senju sur « { $name } » vers { $version } ?
together-ask-senju-does = Installe { $version }, l’active, puis redémarre gasho-senju. En cas d’échec, rien n’est modifié.
together-ask-senju-meanwhile = Pendant le redémarrage (quelques secondes), les sessions ne peuvent pas contrôler ce Senju.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } prompt attend d’être envoyé. Le changement de version se fera après son envoi. S’il attend encore après 5 minutes, la mise à jour de ce serveur d’exécution est annulée.
   *[other] { $count } prompts attendent d’être envoyés. Le changement de version se fera après leur envoi. S’il en reste après 5 minutes, la mise à jour de ce serveur d’exécution est annulée.
}
together-ask-requests = { $count ->
    [one] { $count } demande d’autorisation est en attente. Après le redémarrage, vous ne pourrez plus y répondre depuis Gasho : répondez-y dans le terminal ou l’application officielle.
   *[other] { $count } demandes d’autorisation sont en attente. Après le redémarrage, vous ne pourrez plus y répondre depuis Gasho : répondez-y dans le terminal ou l’application officielle.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Voir les changements sur GitHub
together-ask-run = Mettre à jour

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] Mise à jour de { $count } élément en cours
   *[other] Mise à jour de { $count } éléments en cours
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Mise à jour en cours : { $name }
# …or does not.
together-lock-title-one-close = Mise à jour en cours : { $name }
together-lock-sub = Gasho est inutilisable jusqu’à la fin. Les sessions continuent.
together-lock-leaving = Réouverture avec { $version }…
together-lock-failed = Certaines mises à jour vers { $version } ont échoué
together-lock-failed-sub = { $count ->
    [one] { $count } élément est resté à la version précédente
   *[other] { $count } éléments sont restés à la version précédente
}
together-lock-ready = { $version } est prête
together-lock-ready-sub = Si vous rouvrez l’application, le texte non envoyé sera perdu.
together-lock-ready-sub-files = Si vous rouvrez l’application, le texte non envoyé et les modifications de fichiers non enregistrées seront perdus.
together-lock-done = Mis à jour vers { $version }
together-lock-later = Plus tard
together-lock-reopen = Rouvrir
together-lock-close = Fermer

## A line of the panel: the step one update is at

together-step-starting = Lancement de la mise à jour
together-step-install = Installation de la nouvelle version
together-step-check = Vérification du démarrage
together-step-check-hub = Vérification du démarrage et de l’ouverture de la base de données
together-step-wait = Attente de l’envoi des prompts en file
together-step-drain = Attente de la fin des commandes en cours
together-step-restart = Changement de version et redémarrage
together-step-restart-hub = Changement de version et redémarrage
together-step-trial = Essai de la nouvelle version
# A step this version of the app does not know.
together-step-other = En cours
together-step-download = Téléchargement de { $version } ({ $percent } %)
together-step-checking = Vérification de { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Attente de la fin des autres mises à jour
together-step-ready = { $version } est prête
together-step-leaving = Réouverture avec { $version }…
together-step-done = Mise à jour terminée

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Échec de la mise à jour vers { $version } ({ $error }). Rien n’a été modifié.
together-failed-plain = Échec de la mise à jour vers { $version }. Rien n’a été modifié.
together-rolled-back = { $from } n’a pas démarré : { $to } a été rétablie automatiquement.
together-timed-out = La mise à jour vers { $version } n’était pas terminée après 10 minutes : Gasho a cessé de l’attendre.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Impossible de lancer la mise à jour vers { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } est maintenant disponible. Relancez la mise à jour.
together-not-answered = Aucune réponse reçue.
together-gone = Mise à jour impossible : l’association a été retirée.

## A Senju's card

# In its 「…」.
together-senju-update = Mettre à jour vers { $version }
together-senju-cannot = Mise à jour impossible depuis Gasho.
