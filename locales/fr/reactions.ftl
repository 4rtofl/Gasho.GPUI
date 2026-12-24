# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automatisations
reactions-automations-list = Toutes les automatisations
reactions-automations-none = Aucune automatisation. Pour en créer une, demandez-la dans une session, par exemple « Quand une PR reçoit une revue, exécute /auto-review-triage ».
reactions-with-chrome = Avec Chrome
reactions-with-chrome-tip = Les sessions qu’elle démarre disposent de Claude in Chrome
reactions-draft = Brouillon (l’action et le moment restent à définir)
reactions-conditions = Conditions : { $conditions }
reactions-folder-undecided = Pas encore défini
reactions-prompt = Prompt
reactions-working-server = S’exécute sur
reactions-last-run = Exécutée
reactions-never-ran = Jamais

## The list of the Reactions

reactions-new = Nouvelle Reaction
reactions-group-draft = Brouillons
reactions-group-enabled = Actives
reactions-group-paused = En pause
reactions-enabled = Active
reactions-paused = En pause
reactions-none-yet = Aucune Reaction pour le moment
reactions-none-yet-how = Choisissez un emoji et un nom pour en créer une, puis définissez dans sa conversation ce qu’elle fait et quand.
reactions-older-daemon = gasho-daemon est trop ancien sur { $names } : les automatisations de ces serveurs ne sont pas affichées ici. Mettez-le à jour pour les voir comme des Reactions.

## A Reaction and its conversation

reactions-not-found = Cette Reaction est introuvable. Elle a été supprimée, ou son serveur d’exécution est hors ligne.
reactions-chat-preparing = Préparation de la conversation…
reactions-chat-failed = Impossible de préparer la conversation.
reactions-offline = { $server } est hors ligne. Vous pourrez poursuivre la conversation dès sa reconnexion.
reactions-intro-draft = Définissez dans cette conversation ce qu’elle fait et quand. Par exemple, écrivez « Quand une revue demande des modifications sur une PR de 4rtofl/Gasho.Epic, exécute /auto-review-triage dans son worktree ».
reactions-intro = Dans cette conversation, vous pouvez modifier son événement, ses conditions et son prompt, ou la mettre en pause. Le résultat de chaque exécution est publié ici.
reactions-pause = Mettre en pause
reactions-resume = Reprendre
reactions-resume-undecided = Vous pourrez l’activer une fois l’action et le moment définis
reactions-run-now = Exécuter maintenant
reactions-run-undecided = Vous pourrez l’exécuter une fois l’action et le moment définis
reactions-run-needs-pr = Cette Reaction s’exécute dans le worktree de la branche d’une PR : sans PR, elle ne peut pas s’exécuter maintenant
reactions-run-needs-session = Cette Reaction s’exécute dans le dossier d’une session qui s’est arrêtée : sans session arrêtée, elle ne peut pas s’exécuter maintenant
reactions-edit = Modifier le nom et l’emoji
reactions-delete-note = Supprime aussi sa conversation.

## Its dialog

reactions-new-note = Choisissez l’emoji et le nom affichés dans la barre latérale et la liste. Une fois la Reaction créée, vous définissez dans sa conversation ce qu’elle fait et quand.
reactions-edit-note = Modifiez l’emoji et le nom affichés dans la barre latérale et la liste.
reactions-emoji = Emoji de l’icône
reactions-no-emoji = Sans emoji (initiales du nom)
reactions-create = Créer
reactions-creating = Création…
reactions-name-empty = Saisissez un nom.
reactions-name-long = Un nom peut contenir jusqu’à { $max } caractères.
reactions-name-taken = Ce serveur d’exécution a déjà une Reaction de ce nom.
reactions-not-created = Échec de la création.
reactions-not-run = Échec de l’exécution.

## What starts it (src/automation.rs)

reactions-when-review = Quand une PR dans { $repo } reçoit une revue
reactions-when-checks = Quand la CI se termine sur une PR dans { $repo }
reactions-when-comment-issue = Quand une issue dans { $repo } reçoit un commentaire
reactions-when-comment-pr = Quand une PR dans { $repo } reçoit un commentaire
reactions-when-comment = Quand une issue ou une PR dans { $repo } reçoit un commentaire
reactions-when-review-request = Quand une revue est demandée sur une PR dans { $repo }
reactions-when-days = Chaque { $days } à { $time }
reactions-when-every-day = Chaque jour à { $time }
reactions-when-stopped-question = Quand une session s’arrête pour poser une question
reactions-when-stopped-ended = Quand une session termine son tour
reactions-when-stopped-either = Quand une session s’arrête pour poser une question ou termine son tour
reactions-when-stopped = Quand une session s’arrête
reactions-when-unknown = Déclencheur que cette version de Gasho ne peut pas lire
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = Le worktree de la branche de la PR
reactions-folder-of-stopped = Le dossier de la session qui s’est arrêtée

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = revue par { $author }
reactions-if-approved = approuvée
reactions-if-changes-requested = modifications demandées
reactions-if-commented = commentée
reactions-if-verdict = verdict : { $state }
reactions-if-body = le texte contient « { $body } »
reactions-if-success = vérifications réussies
reactions-if-failure = vérifications en échec
reactions-if-result = résultat : { $state }
reactions-if-comment-by = commentaire par { $author }
reactions-requested-of = demandée à { $reviewer }
reactions-requested-of-me = votre revue est demandée
reactions-pr-of = PR par { $author }
reactions-if-session-in = session dans { $folder }
reactions-if-question = la question contient « { $body } »
reactions-if-last-reply = la dernière réponse contient « { $body } »
reactions-if-question-or-reply = la question ou la dernière réponse contient « { $body } »

## The event that ran it

reactions-event-review = Revue
reactions-event-checks = CI terminée
reactions-event-comment = Commentaire
reactions-event-review-request = Demande de revue
reactions-event-question = Question d’une session
reactions-event-turn-ended = Tour terminé
reactions-event-stopped = Session arrêtée
reactions-event-schedule = Horaire : { $time }
reactions-event-manual = Exécution manuelle
reactions-event = { $kind } : { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = approuvée
reactions-verdict-changes-requested = modifications demandées
reactions-verdict-commented = commentée
reactions-result-success = réussite
reactions-result-failure = échec

## What came of a run

reactions-skipped-no-worktree = Ignorée : il n’y a pas de worktree
reactions-skipped-daily-limit = Ignorée : la limite quotidienne est atteinte
reactions-not-started = Échec du démarrage
reactions-running = En cours
reactions-no-reply = Aucun texte de réponse
reactions-open-session = Ouvrir la session
reactions-session-ended = Session terminée

## The records of the runs

reactions-history = Historique
reactions-history-note = Ce que les Reactions ont fait à chaque exécution
reactions-filter-automations = Filtrer par nom ou événement
reactions-filter = Filtrer par nom ou événement
reactions-runs = { $count ->
    [one] { $count } exécution
   *[other] { $count } exécutions
}
reactions-no-runs = Aucune exécution pour le moment.
reactions-runs-shown = { $shown } sur { $total } affichées
reactions-runs-more = Afficher { $count } de plus
reactions-column-time = Heure
reactions-column-automation = Automatisation
reactions-column-event = Événement
reactions-column-result = Résultat
reactions-sort-none = Tri : ordre par défaut
reactions-sort-time = Tri : heure
reactions-sort-automation = Tri : automatisation
reactions-sort-reaction = Tri : Reaction
reactions-name-deleted = { $name } (supprimée)
reactions-history-not-loaded = Impossible de charger l’historique.
reactions-history-failed = { $server } : { $why }

## A post in its conversation

reactions-post-event = Événement :{ " " }
reactions-post-skipped = Ignorée
reactions-post-done = Terminée
reactions-post-working = En cours…
reactions-post-no-reply = Il n’y a aucun texte de réponse.
