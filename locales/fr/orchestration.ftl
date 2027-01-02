# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orchestration

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Cette session devient l’orchestrateur : elle confie du travail à des sessions d’autres agents et modèles, puis rassemble leurs résultats.
orchestration-commander-model = Modèle de l’orchestrateur
orchestration-launch = Démarrer avec l’orchestration…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } pour { $agent }
orchestration-limit-of-account = { $limit } pour { $agent } ({ $account })
orchestration-limit-of-model = Limite { $model }
orchestration-reached = { $limit } atteinte.
orchestration-used = { $limit } utilisée à { $percent } %.
orchestration-near = { $limit } presque atteinte.
orchestration-as-reached = { $limit } atteinte
orchestration-as-used = { $limit } utilisée à { $percent } %
orchestration-as-near = { $limit } presque atteinte
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Elle a déjà été réinitialisée.
orchestration-stays-once-usable = Vous pourrez poursuivre cette conversation dès que la limite le permettra à nouveau
orchestration-stays-after-reset = Vous pourrez poursuivre cette conversation après la réinitialisation
orchestration-stays = Vous pouvez poursuivre cette conversation telle quelle
orchestration-not-switched = « Ne pas changer » : { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Passage de relais de l’orchestrateur
orchestration-handoff-about = « Passer le relais » fait du modèle choisi le nouvel orchestrateur. Il reprend l’avancement des étapes et les travaux en cours, puis continue. Cette conversation est conservée.
orchestration-handoff-none = Aucun modèle ne peut prendre le relais pour le moment : chacun est indisponible ou proche de sa limite d’utilisation. Cette conversation est conservée.
orchestration-handoff-best = Recommandé
orchestration-handoff-keep = Ne pas changer
orchestration-handoff-go = Passer le relais
orchestration-handoff-going = Passage de relais…
orchestration-handoff-failed = Cela n’a pas fonctionné. Réessayez.
orchestration-handoff-notice = Passage de relais pour « { $session } » : { $says }
orchestration-rerouted = { $from } remplacé par { $to }
orchestration-trust = Confiance dans le dossier
orchestration-trust-asks = Faire confiance à ce dossier et démarrer « { $name } » ?
orchestration-trust-about = Si vous lui faites confiance, Claude Code pourra lire et modifier les fichiers de ce dossier et exécuter des commandes. Les paramètres et les hooks du dossier peuvent s’exécuter sans vous demander. Claude Code retient votre choix et ne vous le redemandera pas.
orchestration-trust-changed = Les avertissements de Claude Code ont changé : le dossier n’est donc pas encore approuvé. Vérifiez les nouveaux avertissements, puis répondez à nouveau.
orchestration-trust-refusing = « Ne pas faire confiance » : la tâche ne démarre pas et l’orchestrateur en est informé
orchestration-trust-refuse = Ne pas faire confiance
orchestration-trust-go = Faire confiance et démarrer
orchestration-trust-going = Démarrage…
orchestration-trust-notice = Confiance dans le dossier de « { $name } » : { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } n’est pas installé
orchestration-logged-out = Non connecté à { $agent }
orchestration-untold = Impossible de vérifier { $agent }
orchestration-no-account = Cette connexion API n’existe pas

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } rôle · { $changed }
   *[other] { $count } rôles · { $changed }
}
orchestration-value-built-in = sans modification
orchestration-value-changed = avec modifications
orchestration-needs-update = Mise à jour requise
orchestration-old-hub = Il faut une version du serveur Gasho (gasho-hub) capable d’enregistrer ces paramètres. Mettez gasho-hub à jour pour les modifier ici.
orchestration-old-daemon = Aucun serveur d’exécution n’a un gasho-daemon qui prend en charge ces paramètres. Mettez gasho-daemon à jour pour les modifier ici.
orchestration-not-saved-yet = Ce qui est affiché ici n’est pas encore enregistré. Vos autres appareils et gasho-daemon utilisent toujours les paramètres précédents.
orchestration-not-kept = Échec de l’enregistrement : { $why }
orchestration-discard = Abandonner les modifications
orchestration-save-again = Enregistrer à nouveau
orchestration-reset = Réinitialiser
orchestration-reset-ask = Effacer tous les paramètres d’orchestration et rétablir les valeurs par défaut intégrées ? Les rôles que vous avez ajoutés et les points forts que vous avez modifiés seront aussi effacés.
orchestration-reset-confirm = Rétablir les valeurs par défaut intégrées

## Its orchestrator

orchestration-commander = Orchestrateur
orchestration-commander-about = Le modèle sélectionné au départ quand vous activez « Orchestration » sur l’écran de nouvelle session
orchestration-commander-none = Non défini (à choisir sur l’écran de nouvelle session)
orchestration-own-model = Modèle par défaut
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (connexion API)
orchestration-api-of = Connexion API pour { $agent }

## Its roles

orchestration-roles = Modèles pour chaque rôle
orchestration-roles-about = Les rôles sont les types de travaux que l’orchestrateur confie. Chaque rôle revient au premier candidat utilisable, en partant du haut. Commun à tous les appareils.
orchestration-role = Rôle
orchestration-role-model = Modèle
orchestration-role-and-model = Rôle et modèle
orchestration-role-own = Personnalisé
orchestration-role-changed = Modifié
orchestration-role-no-model = Aucun modèle disponible pour le moment
orchestration-role-others = et { $count } de plus
orchestration-passed = { $model } : { $why }
orchestration-unread = gasho-daemon lit la liste des modèles { $agent } la première fois qu’il lui confie un travail
orchestration-unread-short = Disponibilité encore inconnue
orchestration-role-reset = Réinitialiser ce rôle
orchestration-role-delete = Supprimer ce rôle
orchestration-candidate-add = Ajouter un modèle…
orchestration-candidate-remove = Retirer des candidats
orchestration-role-new = Ajouter un rôle
orchestration-role-new-name = Nom du rôle (exemple : Traduction)
orchestration-role-new-model = Modèle…
orchestration-role-new-add = Ajouter
orchestration-role-no-name = Saisissez un nom pour le rôle.
orchestration-role-there = « { $name } » existe déjà.
orchestration-role-pick-model = Choisissez un modèle pour le rôle.
orchestration-role-too-many = Vous pouvez modifier ou ajouter jusqu’à { $max } rôles au total.

## The Effort of a role

orchestration-effort-recommended = Recommandé
orchestration-effort-recommended-of = Recommandé ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Fixe
orchestration-effort-as-role = Identique au rôle
orchestration-effort-fixed-about = S’exécute à ce niveau quoi que décide l’orchestrateur, ou à un niveau proche si le modèle ne le propose pas.
orchestration-effort-about = L’orchestrateur décide selon la difficulté du travail.
orchestration-effort-usual-about = En général, { $usual }. L’orchestrateur peut le changer selon le travail.
orchestration-effort-range-about = En général, { $usual }, et { $hard } pour les travaux difficiles. L’orchestrateur peut le changer.

## What the models are good at

orchestration-models = Points forts des modèles
orchestration-models-about = L’orchestrateur les lit pour choisir le modèle auquel confier un travail. Commun à tous les appareils.
orchestration-models-others = Autres modèles ({ $count })
orchestration-models-none = Aucun point fort indiqué pour le moment
orchestration-tags = Points forts (séparés par des virgules)
orchestration-tags-example = Exemple : rapidité, recherche
orchestration-tags-too-many = Vous pouvez saisir jusqu’à { $max } points forts.
orchestration-tag-too-long = Chaque point fort peut contenir jusqu’à { $max } caractères.
orchestration-note = Notes
orchestration-note-example = Exemple : efficace pour la revue de code Rust
orchestration-model-reset = Rétablir les valeurs intégrées
orchestration-model-clear = Effacer

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = À l’approche d’une limite
orchestration-limits-about = La part d’une limite qui peut être utilisée avant de passer à un autre modèle, pour que le travail ne s’arrête pas. Le travail confié change de modèle automatiquement ; pour l’orchestrateur, Gasho vous demande d’abord confirmation. Commun à tous les appareils.
orchestration-limits-worker = Travail confié
orchestration-limits-worker-about = Au-delà de cette part, le travail passe automatiquement au candidat suivant du rôle
orchestration-limits-commander-about = Au-delà de cette part, la conversation vous demande s’il faut passer le relais à un autre modèle
orchestration-limits-default = { $share } % (par défaut)
