# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count ->
    [one] { $count } appel d’outil
   *[other] { $count } appels d’outils
}
conversation-tool-input = Entrée
conversation-tool-result = { $count ->
    [one] Résultat ({ $count } caractère)
   *[other] Résultat ({ $count } caractères)
}
conversation-tool-error = { $count ->
    [one] Erreur ({ $count } caractère)
   *[other] Erreur ({ $count } caractères)
}
conversation-tool-result-label = Résultat
conversation-tool-no-result = (Pas encore disponible)
conversation-tool-no-output = (Aucune sortie)
conversation-tool-failed = Erreur
conversation-tools-failed = { $count ->
    [one] { $count } erreur
   *[other] { $count } erreurs
}
conversation-subagent = Sous-agent
conversation-copy = Copier
conversation-copied = Copié

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Le serveur d’exécution « { $server } » est hors ligne. La suite se chargera dès qu’il sera connecté.
conversation-not-loaded = Impossible de charger la conversation : { $error }
conversation-empty = Aucun message pour le moment
conversation-loading-older = Chargement des messages précédents…

## Lines of the conversation

conversation-unreadable = Impossible d’afficher cette ligne
conversation-interrupted = Interrompu
conversation-summarized = Conversation résumée
conversation-link-disabled = Lien désactivé par sécurité

## What the person sent

conversation-sent = Messages envoyés
conversation-image = Image
conversation-pending-command = En attente d’exécution (une fois le travail terminé)
conversation-pending-running = Exécution…
conversation-pending-message = En attente d’envoi (une fois le travail terminé)
conversation-pending-step = En attente d’envoi (après l’étape en cours)

## Files and images

conversation-press-to-show = { $name } (cliquer pour afficher)
conversation-press-to-save = { $name } (cliquer pour enregistrer)
conversation-press-to-enlarge = { $name } (cliquer pour agrandir)
conversation-files-offline = Le serveur d’exécution est hors ligne : impossible d’enregistrer les fichiers.
conversation-media-offline = Le serveur d’exécution est hors ligne : impossible d’afficher les images et les vidéos.
conversation-media-files-offline = Le serveur d’exécution est hors ligne : les images et les vidéos ne peuvent pas être affichées, ni les fichiers enregistrés.
conversation-files-not-sent = Échec de l’envoi : { $error }
conversation-no-reason = (aucune raison enregistrée)
conversation-image-named = Image : { $name }
conversation-image-unsupported = { $name } : ce format ne peut pas être affiché ({ $type })
conversation-image-missing = { $name } : affichage impossible (le fichier a peut-être été supprimé ou déplacé)
conversation-type-unknown = type inconnu

## An image over the whole window

conversation-viewer-previous = Précédente (←)
conversation-viewer-next = Suivante (→)
conversation-viewer-unsupported = Ce format ne peut pas être affiché ({ $type })
conversation-viewer-missing = Affichage impossible (le fichier a peut-être été supprimé ou déplacé)
conversation-viewer-unreadable = Impossible de lire l’image. Le fichier n’existe peut-être plus, ou le serveur d’exécution n’est pas connecté.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Ajuster
conversation-viewer-fit-tip = Ajuster l’image entière à la fenêtre
conversation-subtasks = Travail confié
conversation-subtask-open = Ouvrir
conversation-subtask-stop = Arrêter
conversation-subtask-stopping = Arrêt…
conversation-subtask-stop-tip = Interrompt ce travail. La conversation est conservée et vous pourrez l’ouvrir plus tard
conversation-subtask-not-stopped = Impossible de l’arrêter
conversation-subtask-full = Ouvrir en plein écran
conversation-subtasks-given = Tâches confiées : { $count }
conversation-subtask-working = En cours
conversation-subtask-done = Terminé
conversation-subtask-stopped = Arrêté
conversation-subtask-unfinished = Non terminé
conversation-subtask-not-started = Impossible de démarrer : { $error }
conversation-subtasks-used = Agents chargés d’une tâche
conversation-subtasks-more = { $count ->
    [one] { $count } autre
   *[other] { $count } autres
}
