# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Terminé
turns-state-ask = Question
turns-state-wait = En attente
turns-state-working = En cours
turns-state-progress = Non terminé
turns-state-post = Publication

## What the message box says while it is empty

turns-placeholder-reaction = Écrivez ce qu’elle doit faire, et quand
turns-placeholder-next = Envoyez le prompt suivant
turns-placeholder-next-number = L’envoi lance le tour { $turn } et vous amène au plus récent
turns-placeholder-interrupt = Envoyez un prompt pendant le travail
turns-placeholder-interrupt-number = L’envoi s’ajoute au travail du tour { $turn }
turns-placeholder-after-work = Prompt à envoyer après ce travail
turns-placeholder-after-work-number = L’envoi lancera le tour { $turn } après ce travail

## The button to the latest turn, over the message box

turns-latest = Revenir au plus récent (tour { $turn })
turns-latest-working = Tour { $turn } en cours · Voir
turns-latest-waiting = Tour { $turn } : réponse attendue · Voir
turns-latest-ask = Tour { $turn } : une question pour vous · Voir
turns-latest-done = Tour { $turn } terminé · Voir

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count ->
    [one] { $count } précédent
   *[other] { $count } précédents
}
turns-preview = Tour { $turn } · { $from } → { $to }
turns-preview-state = Tour { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Vous : { $prompt }

## The list of the turns

turns-list = Liste
turns-list-all = { $count ->
    [one] { $count } tour, du plus récent au plus ancien
   *[other] { $count } tours, du plus récent au plus ancien
}
turns-list-found = { $count ->
    [one] { $count } tour
   *[other] { $count } tours
}
turns-list-none = Aucun tour correspondant
turns-list-gap = — Rien entre { $from } et { $to }

## A turn's page

turns-heading = Tour { $turn } · Vous
turns-heading-at = Tour { $turn } · Vous · { $time }
turns-heading-post = Tour { $turn } · Exécution de la Reaction { $name } · { $time }
turns-post-event = Événement : { $event }
turns-post-ran = Exécution de la Reaction { $name }
turns-answers-ask = Répond à la question du tour { $turn }
turns-answered-by = Votre réponse : « { $prompt } » (tour { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Ajouté
turns-added-at = Ajouté · reçu à { $time }
turns-stop-hook = Poursuivi par le hook Stop
turns-steps-hidden = Non affichés : { $said ->
    [one] { $said } message intermédiaire
   *[other] { $said } messages intermédiaires
} et { $tools ->
    [one] { $tools } appel d’outil
   *[other] { $tools } appels d’outils
}
turns-steps-show = Afficher
turns-steps-hide = Masquer

## A turn just sent, or under way

turns-sent-sending = Envoi…
turns-sent-starting = Début du travail…
turns-working-tool = En cours · appel d’outil { $call }
turns-answer-comes = La réponse s’affichera ici une fois le travail terminé.
turns-waiting = Réponse attendue
turns-waiting-tip = Répondez dans la zone de saisie

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Autorisé : { $what }
turns-answer-always = Toujours autorisé : { $what }
turns-answer-deny = Refusé : { $what }
turns-answer-question = Réponse à une question : { $what }
turns-answer-approve = Plan approuvé
turns-answer-revise = Modifications du plan demandées : { $what }

## Skills

turns-skill = Skill
turns-skill-started = { $skill } lancé
turns-skills-used = Skills utilisés
turns-skill-by-person = Saisi par vous
turns-skill-by-claude = Utilisé par Claude
turns-skill-args = Arguments
turns-skill-tools = { $count ->
    [one] { $count } appel d’outil pendant son exécution
   *[other] { $count } appels d’outils pendant son exécution
}
turns-skill-using = Utilise { $skill }
turns-skill-using-since = Utilise { $skill } · depuis { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Génération
turns-reply-complete = Terminé
turns-reply-error = Erreur
turns-reply-cancelled = Interrompu
turns-working-since = En cours · depuis { $time }
turns-reply-haiku = Titre rédigé par Haiku
turns-reply-regenerate = Régénérer
turns-reply-not-regenerated = Impossible de régénérer la réponse : { $error }
turns-reply-not-sent = Échec de l’envoi du prompt.
turns-reply-maybe-sent = Le prompt n’a peut-être pas été envoyé. S’il n’est pas dans la conversation, réessayez.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP est activé dans les paramètres du compte
turns-cvp-on = CVP est activé

## What the agent does while it works

turns-now = En ce moment
turns-awaiting-what = En attente de
turns-awaiting-then = Ensuite
turns-told = Ce que l’agent a écrit
turns-activity-empty = Rien de fait pour le moment
turns-activity-waiting = En veille
turns-activity-more = { $count ->
    [one] { $count } autre étape
   *[other] { $count } autres étapes
}
turns-activity-less = Afficher moins

## Its steps, and the tool calls in them

turns-steps = Étapes
turns-steps-done = { $done ->
    [one] { $done } sur { $count } terminée
   *[other] { $done } sur { $count } terminées
}
turns-waiting-steps = Étapes
turns-waiting-steps-at = Étape { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } appel d’outil
   *[other] { $count } appels d’outils
}
turns-step-errors = { $count ->
    [one] { $count } erreur
   *[other] { $count } erreurs
}
turns-step-running = En cours
turns-step-success = Réussi
turns-step-error = Erreur
turns-step-stopped = Arrêté
turns-step-no-result = Aucun résultat
turns-step-said = Message intermédiaire
turns-step-args = Arguments
turns-step-no-args = (Aucun)

## What runs in the background

turns-background = Tâches en arrière-plan
turns-background-still = Toujours en cours
turns-task-monitor = Surveillance
turns-task-agent = Sous-agent
turns-task-workflow = Workflow
turns-task-shell = Shell
turns-task-since = depuis { $time }
turns-task-stop = Arrêter
turns-task-stopping = Arrêt…
turns-task-stop-tip = Arrête la tâche dans la liste des tâches de Claude Code et en informe Claude
