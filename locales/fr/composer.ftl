# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Par défaut ({ $model })
composer-model-default-note = Modèle par défaut (recommandé) de Claude Code
composer-model-opus-note = Pour les travaux complexes et les tâches courantes
composer-model-fable-note = Pour les problèmes les plus difficiles
composer-model-sonnet-note = Efficace pour les tâches simples
composer-model-haiku-note = Les réponses les plus rapides aux questions courtes
composer-model-now = Modèle actuel
composer-model-api-note = Modèle de la connexion API (non modifiable)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Autres modèles
composer-switches-on-send = Le changement se fait à l’envoi
composer-switches-on-send-simplify = Le changement se fait à l’envoi (Simplifier les réponses : activé)
composer-switches-on-send-to = Passe à { $names } à l’envoi
composer-effort-low = Privilégie la vitesse
composer-effort-medium = Standard
composer-effort-high = Réfléchit avec soin
composer-effort-xhigh = Réfléchit avec encore plus de soin
composer-effort-max = Réfléchit avec le plus grand soin
composer-effort-and-ultracode = Effort et Ultracode
composer-tools-heading = Outils
composer-tools-both = Ultracode et Fast
composer-tools-simplify = Simplifier les réponses
composer-tools-simplify-on = Simplifier les réponses (activé)
composer-tools-goal = Objectif
composer-tools-goal-about = Fait du prochain message l’objectif

## The message box

composer-placeholder = Écrivez un prompt pour l’agent…
composer-chat-placeholder = Écrivez un message…
composer-read-only = Impossible d’écrire dans cette session depuis Gasho
composer-shell = Shell
composer-shell-tip = Une saisie qui commence par « ! » est exécutée telle quelle comme commande shell, dans le mode shell de Claude Code
composer-send = Envoyer
composer-send-run = Exécuter
composer-send-schedule = Programmer
composer-send-stop = Arrêter (Esc)
composer-session-starting = En attente du démarrage de la session…
composer-session-ended = Cette session est terminée

## The line under the message box

composer-hint-send = { $keys } pour envoyer
composer-hint-run = { $keys } pour exécuter la commande shell
composer-hint-break = { $keys } pour aller à la ligne
composer-hint-not-started-here = Cette session n’a pas été démarrée depuis Gasho : impossible d’y envoyer des messages
composer-too-long = Votre message est trop long. Limitez-le à 20{ "\u202F" }000 caractères.
composer-waiting-to-send = { $count ->
    [one] { $count } message en attente. Il sera envoyé une fois le travail terminé.
   *[other] { $count } messages en attente. Ils seront envoyés dans l’ordre une fois le travail terminé.
}
composer-waiting-elsewhere = Impossible de répondre à cette demande depuis Gasho. Répondez-y dans le terminal ou l’application officielle.
composer-unsent = La connexion a été perdue : votre dernier prompt n’est peut-être pas arrivé.
composer-unsent-put-back = Remettre dans la zone de saisie
composer-unsent-put-back-of = { $count ->
    [one] Remettre dans la zone de saisie ({ $count } restant)
   *[other] Remettre dans la zone de saisie ({ $count } restants)
}
composer-session-no-model = Impossible de changer de modèle dans cette session.
composer-session-no-effort = Impossible de modifier l’Effort dans cette session.
composer-session-no-ultracode = Ultracode n’est pas utilisable dans cette session.
composer-session-no-fast = Fast n’est pas utilisable dans cette session.
composer-model-no-model = Le modèle actuel ne permet pas de changer de modèle.
composer-model-no-effort = Le modèle actuel ne permet pas de modifier l’Effort.
composer-model-no-ultracode = Ultracode n’est pas utilisable avec le modèle actuel.
composer-model-no-fast = Fast n’est pas utilisable avec le modèle actuel.

## Attachments (src/attachment.rs)

composer-attach = Joindre des fichiers
composer-plus-tip = Joindre des fichiers, etc.
composer-drop = Déposer pour joindre
composer-attach-not-to-shell = Impossible de joindre des fichiers à une commande shell
composer-attach-shell = Impossible de joindre des fichiers à une commande shell.
composer-attach-shell-remove = Impossible de joindre des fichiers à une commande shell. Retirez les pièces jointes.
composer-attach-too-many = { $count ->
    [one] Vous ne pouvez joindre que { $count } fichier
   *[other] Vous pouvez joindre jusqu’à { $count } fichiers
}
composer-attach-too-large = { $name } dépasse { $size } Mo
composer-attach-too-large-together = Les pièces jointes ne peuvent pas dépasser { $size } Mo au total
composer-attach-too-large-to-send = Les pièces jointes ne peuvent pas dépasser { $size } Mo au total.
composer-attach-unreadable = Impossible de lire { $name } : { $error }
composer-attach-folder = Impossible de joindre { $name } : c’est un dossier
composer-attach-not-a-file = Impossible de joindre { $name } : ce n’est pas un fichier ordinaire
composer-attach-problems = { $first } (et { $count } de plus)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } prompt envoyé
   *[other] { $count } prompts envoyés
}
composer-waiting-cancel = Annuler
composer-waiting-sending = Envoi…
composer-waiting-until-done = Envoi une fois le travail terminé
composer-waiting-until-done-turn = Envoi une fois le travail terminé · deviendra le tour { $turn }
composer-waiting-for-step = Arrivera après l’étape en cours · ne peut plus être annulé
composer-waiting-until-step = Arrivera après l’étape en cours
composer-waiting-for-answer = Arrivera quand vous aurez répondu à la demande
composer-waiting-to-join = Rejoindra le travail du prompt précédent

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Programmer un message
composer-schedule-at = { $date } à { $hour }:{ $minute }
composer-schedule-sending = Envoi le { $time } ({ $left })
composer-schedule-soon = d’un instant à l’autre
composer-schedule-in-minutes = dans { $count } min
composer-schedule-in-hours = dans { $count } h
composer-schedule-in-hours-minutes = dans { $hours } h { $minutes } min
composer-schedule-in-days = { $count ->
    [one] dans { $count } jour
   *[other] dans { $count } jours
}
composer-schedule-in-days-hours = { $days ->
    [one] dans { $days } jour et { $hours } h
   *[other] dans { $days } jours et { $hours } h
}
composer-schedule-sends-note = { $sending }, même si cet écran est fermé.
composer-schedule-failed = Échec du message prévu le { $time }
composer-schedule-change = Modifier
composer-schedule-cancel = Annuler
composer-schedule-dismiss = Effacer
composer-schedule-no-files = Impossible de programmer un message avec des pièces jointes. Retirez-les, ou ne programmez pas le message.
composer-schedule-no-goal = Impossible de programmer un objectif. Désactivez Objectif, ou ne programmez pas le message.
composer-schedule-past = L’heure d’envoi est passée. Choisissez-en une autre.
composer-schedule-not-kept = Échec de la programmation.
composer-schedule-not-canceled = Échec de l’annulation.
composer-schedule-heading = Programmer un message
composer-schedule-edit-heading = Modifier l’heure d’envoi
composer-schedule-time = Heure
composer-schedule-pick-later = Impossible de choisir une heure passée.
composer-schedule-confirm = Confirmer
composer-schedule-not-changed = Impossible de modifier l’heure d’envoi.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Tour { $turn } · { $heading }
composer-next-if-stopped = Si vous arrêtez sans répondre, le premier prompt envoyé sera traité ensuite
composer-next-if-denied = Si vous refusez, le premier prompt envoyé sera traité ensuite

## A permission request

composer-permission-heading = Demande d’autorisation
composer-permission-input = Entrée
composer-permission-allow = Autoriser
composer-permission-always = Toujours autoriser ({ $what })
composer-permission-always-tip = Autorise désormais sans demander : { $what }
composer-permission-deny = Refuser
composer-permission-deny-claude = Claude arrête de travailler et attend votre prochain prompt
composer-permission-deny-agent = Signale votre refus à { $agent }, qui répond en conséquence
composer-permission-old-daemon = Impossible de répondre depuis Gasho : le gasho-daemon de ce serveur d’exécution est trop ancien. Répondez dans le terminal ou l’application officielle.

## A question

composer-question-from = { $agent } vous pose une question
composer-question-many = Plusieurs choix possibles
composer-question-as-message = Impossible de répondre directement à cette question depuis Gasho. Quand vous répondez, la question est fermée dans le terminal et votre réponse est envoyée à Claude comme message suivant.
composer-question-answered = Réponses : { $answered } sur { $total }
composer-question-sent = Envoyé
composer-question-answer = Répondre
composer-question-answer-all = Répondez à toutes les questions
composer-question-stop = Arrêter sans répondre
composer-question-stop-claude = Arrête Claude sans répondre. Claude attend votre prochain prompt.
composer-question-stop-agent = Rend la main à { $agent } sans réponse
composer-question-bubble = ✋ Question

## A question to answer in the terminal

composer-terminal-badge = Répondre dans le terminal
composer-terminal-expired = La question a expiré : il n’est plus possible d’y répondre depuis Gasho. Répondez-y dans le terminal.
composer-terminal-undelivered = Cette question n’est pas parvenue à Gasho : impossible d’y répondre ici. Répondez-y dans le terminal.
composer-terminal-unanswerable = Il n’est plus possible de répondre à cette question depuis Gasho. Répondez-y dans le terminal.
composer-terminal-attach = Exécutez cette commande sur le serveur d’exécution pour ouvrir le terminal de cette session (Ctrl+] pour quitter).
composer-terminal-list = Exécutez cette commande sur le serveur d’exécution pour lister les terminaux des sessions.
composer-terminal-pick = Repérez dans la liste le nom du dossier de cette session ({ $folder }), et ouvrez-le avec { $command } (Ctrl+] pour quitter).
composer-terminal-pick-command = gasho-daemon attach <nom>
composer-open-official-app = Ouvrir dans l’application officielle

## A plan to approve

composer-plan-heading = Approbation du plan
composer-plan-question = { $agent } a établi un plan. Voulez-vous le suivre ?
composer-plan-auto = Oui, en mode auto
composer-plan-edits = Oui, en approuvant chaque modification
composer-plan-edits-tip = Demande votre autorisation à chaque modification de fichier
composer-plan-revise = Indiquer ce qu’il faut changer
composer-plan-send = Envoyer
composer-plan-stop = Arrêter
composer-plan-stop-tip = Arrête Claude sans approuver le plan. Claude attend votre prochain prompt.

## The work running in the background

composer-background-heading = Tâches en arrière-plan
composer-background-show = Afficher les tâches en arrière-plan
composer-background-hide = Masquer les tâches en arrière-plan
composer-background-stop = Arrêter
composer-background-stop-tip = Arrête la tâche dans la liste des tâches de Claude Code. Claude en est informé.
composer-background-stop-all = Tout arrêter
composer-background-stop-all-tip = Arrête toutes les tâches en arrière-plan
composer-background-stopping = Arrêt…

## A paused session coming back

composer-resuming = Reprise en cours : { $agent }.
composer-not-resumed = Échec de la reprise : { $error }
composer-resume-again = Réessayer
