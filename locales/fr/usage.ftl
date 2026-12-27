# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 h
usage-week = Hebdo
usage-model-week = Hebdo { $model }
usage-limit = Limite
usage-span-minutes = { $count } min
usage-span-hours = { $count } h
usage-span-days = { $count ->
    [one] { $count } jour
   *[other] { $count } jours
}

## The limits' names where there is room

usage-five-hour-limit = Limite de 5 h
usage-week-limit = Limite hebdomadaire
usage-week-limit-all = Limite hebdomadaire (tous les modèles)
usage-week-limit-of = Limite hebdomadaire ({ $name })
usage-five-hour-limit-of = Limite de 5 h ({ $name })
usage-plan-limit = Limite d’utilisation
usage-span-limit = Limite de { $span }
usage-span-limit-of = Limite de { $span } ({ $name })

## When a limit starts again

usage-reset-done = Réinitialisée
usage-reset-at = Réinitialisation à { $time }
usage-reset-on = Réinitialisation le { $weekday } { $date } à { $time }
usage-reset-in = dans { $time }
usage-reset-until = fin : { $time }
usage-week-day = Actuellement : jour { $day } sur 7

## The footer

usage-reconnecting = Reconnexion…
usage-connected-tip = Connecté au serveur Gasho
usage-reconnecting-tip = Reconnexion au serveur Gasho
usage-context = Contexte
usage-machine-memory = Mémoire { $machine }
usage-memory-unsupported = Non pris en charge

## The details the footer opens on

usage-memory-of = Mémoire sur { $machine }
usage-context-tokens = { $used } / { $size } tokens
usage-from-reply = Au moment de la dernière réponse ({ $when })
usage-from-claude = Valeurs lues sur Claude.ai ({ $when })
usage-from-agy = Valeurs lues avec agy usage ({ $when })
usage-from-codex = Valeurs reçues de Codex ({ $when })
usage-from-codex-plan = Valeurs reçues de Codex, forfait { $plan } ({ $when })
usage-offline = Le serveur d’exécution est hors ligne. Les dernières valeurs reçues sont affichées.
usage-reading = Lecture des limites d’utilisation…
usage-reading-models = Lecture de la limite hebdomadaire de chaque modèle…
usage-none-yet = Avec un forfait Claude.ai, les limites d’utilisation s’affichent après la première réponse.
usage-no-plan = Sur ce serveur d’exécution, Claude Code n’utilise pas de forfait Claude.ai : il n’y a pas de limites d’utilisation.
usage-models-by-login = La connexion de Claude Code sur ce serveur d’exécution ne permet pas de lire la limite hebdomadaire de chaque modèle.
usage-models-outdated = Le gasho-daemon de ce serveur d’exécution est trop ancien pour lire la limite hebdomadaire de chaque modèle.
usage-models-not-shown = { $problem } La limite hebdomadaire de chaque modèle ne peut pas être affichée.
usage-read-again = Réessayer

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = L’écriture dans la base de données (hub.db) échoue depuis { $since } (dernier échec : { $last }). Les écrans restent à jour et utilisables, mais les événements, les notifications et les actions ne sont pas enregistrés pendant ce temps. Sur la machine du serveur Gasho, vérifiez l’espace disque libre et assurez-vous que l’écriture dans hub.db est possible. { $error }
