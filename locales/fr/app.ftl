# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } a terminé
app-notification-error = { $session } : arrêt sur erreur
app-notification-question = { $session } a une question pour vous
app-notification-plan = { $session } attend que vous approuviez son plan
app-notification-permission = { $session } attend votre autorisation
app-notification-idle = { $session } : prêt pour un prompt
app-notification-open = Ouvrir

## Before the connection (src/ui/auth.rs)

app-connecting = Connexion à gasho-hub…
app-connect-failed = Connexion à gasho-hub impossible
app-connect-failed-note = Vérifiez l’URL du serveur, puis reconnectez-vous.
app-server-url = URL du serveur
app-reconnect = Se reconnecter
app-register-again = Associer à nouveau
app-register-title = Associer cet appareil
app-register-note = Pour utiliser Gasho, associez cet appareil avec un code d’association.
app-registration-code = Code d’association
app-device-name = Nom de cet appareil
app-code-how = Obtenez un code d’association de l’une des façons suivantes. Un code est valable 10 minutes et ne sert qu’une fois.
app-code-by-command = Exécuter { $command } sur le serveur Gasho
app-code-by-device = Sur un appareil déjà associé, ouvrir l’écran Appareils de Gasho
app-connects-to = Serveur : { $url }
app-change-server = Modifier

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Le serveur Gasho (gasho-hub) est plus ancien que cette application : certains éléments ne fonctionneront pas correctement. Mettez le serveur Gasho à jour sur l’écran Appareils.
app-outdated = L’application GPUI (gasho-gpui) est plus ancienne que le serveur Gasho : certains éléments ne fonctionneront pas correctement. Mettez l’application GPUI à jour.
app-open-devices = Ouvrir Appareils
app-open-releases = Ouvrir les versions de l’application GPUI

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Accueil
app-worktree-not-listed = Ce worktree n’est pas dans la barre latérale.
app-worktree-empty = Ce worktree n’a aucune session. Démarrez-en une avec le + à droite des onglets, ou rouvrez une conversation passée depuis l’historique à gauche.
app-worktree-of-registered = Ce worktree appartient à un dépôt que vous avez ajouté : il reste dans la barre latérale tant que Git le liste.
app-worktree-of-registered-named = Ce worktree appartient à un dépôt que vous avez ajouté ({ $repo }) : il reste dans la barre latérale tant que Git le liste.
app-worktree-forget = Retirer de la barre latérale
app-session-starting = Démarrage de la session. Elle s’affichera dans un instant.
app-session-not-gasho = Cette session n’est pas affichée, car elle n’a pas été démarrée depuis Gasho.
app-session-missing = Cette session est introuvable. Elle est terminée, ou le gasho-daemon de ce serveur d’exécution n’est pas connecté.
app-session-missing-on = Cette session est introuvable. Elle est terminée, ou gasho-daemon n’est pas connecté sur { $server }.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Rechercher un worktree, une session ou une action
app-palette-none = Aucun résultat pour « { $query } »
app-palette-move = Naviguer
app-palette-run = Exécuter
app-palette-toggle = Ouvrir ou fermer
app-palette-actions = Actions
app-palette-pages = Pages
app-palette-worktrees = Worktrees
app-palette-sessions = Sessions
app-palette-open-sidebar = Ouvrir la barre latérale
app-palette-fold-sidebar = Réduire la barre latérale
app-palette-next = Aller au worktree suivant
app-palette-no-next = C’est le dernier worktree de la barre latérale.
app-palette-previous = Aller au worktree précédent
app-palette-no-previous = C’est le premier worktree de la barre latérale.
app-palette-delete-session = Supprimer la session ouverte…
app-palette-no-session = Disponible quand une session est ouverte.
app-palette-new-session = Nouvelle session…
app-palette-repos = Ajouter ou retirer des dépôts…
app-palette-clone = Cloner un dépôt…
app-palette-settings = Paramètres
app-palette-accounts = Comptes
app-palette-branch = Branche { $branch }
app-palette-folder = Dossier { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = Nouveau nom
app-new-heading-name = Nom de la nouvelle section
app-heading-name = Nom de la section
app-filter-conversations = Filtrer par prompt ou première ligne
app-search-settings = Chercher un paramètre
app-login-code = Code
app-api-name = Exemple : Serveur d’inférence interne
app-reaction-name = Exemple : epic-review
app-folder-name = Exemple : my-workspace
app-clone-repo = owner/name ou URL GitHub
app-clone-folder = Nom du dépôt si le champ est vide
app-other-answer = Autre (répondre avec vos propres mots)
app-plan-feedback = Indiquez ce qu’il faut changer : Claude refera son plan
app-screen-feedback = Dites à { $agent } pourquoi, ou quoi faire à la place (facultatif)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Pour l’utiliser, définissez un modèle et une clé API dans ~/.qwen/ sur { $server }.
app-agent-needs-login = Pour l’utiliser, exécutez { $command } sur { $server }.
app-agent-not-checked = Impossible de vérifier { $agent } sur { $server }.
app-launch-tip = { $action } : { $agent } (clic droit ou appui long pour choisir un agent)
app-no-server-launches = Aucun serveur d’exécution ne peut démarrer de session.
app-folder-missing = Saisissez un dossier.
app-launched = Session démarrée
app-launched-warning = Session démarrée ({ $warning })
app-launch-failed = Impossible de démarrer la session
app-launch-failed-why = Impossible de démarrer la session : { $error }
app-not-launched = Impossible de démarrer la session.
app-not-launched-in = Nouvelle session dans « { $worktree } » : { $why }
app-unknown-reason = raison inconnue
app-register-folder-in-panel = Vous pouvez ajouter ce dossier avec « Ajouter un dépôt » dans la barre latérale.
app-register-folder-in-menu = Vous pouvez ajouter ce dossier avec « Ajouter ou retirer des dépôts… » dans le menu de filtrage.

## The open session (src/ui/mod.rs)

app-result-lost = La connexion a été perdue avant le retour du résultat. Si l’envoi n’a pas abouti, recommencez.
app-refused = gasho-hub n’a pas accepté la demande : { $error }
app-send-failed = Échec de l’envoi
app-send-failed-why = Échec de l’envoi : { $error }
app-not-sent = Échec de l’envoi.
app-sent-unknown = La connexion au serveur Gasho a été perdue : votre prompt n’a peut-être pas été envoyé. Un prompt qui arrive pendant que Claude travaille apparaît dans la conversation une fois le travail terminé. S’il n’apparaît pas, remettez-le dans la zone de saisie et renvoyez-le.
app-sent-unknown-unread = La connexion au serveur Gasho a été perdue : votre prompt n’a peut-être pas été envoyé. Un prompt qui arrive pendant que Claude travaille apparaît dans la conversation une fois le travail terminé. Faites défiler vers le haut pour charger ce qui s’est dit pendant la déconnexion. S’il n’y est pas non plus, remettez-le dans la zone de saisie et renvoyez-le.
app-hub-connection-lost = La connexion à gasho-hub a été perdue.
app-resume-unknown = La connexion a été perdue : la session n’a peut-être pas repris.
app-stopped = Interrompu
app-stop-failed = Échec de l’interruption
app-task-not-stopped = Échec de l’arrêt.
app-task-stop-failed = Échec de l’arrêt
app-not-answered = Échec de l’envoi de la réponse.
app-cancel-failed = Échec de l’annulation
app-background-not-kept = Impossible d’enregistrer l’état de la liste des tâches en arrière-plan (ouverte ou fermée). { $error }
app-skills-outdated = Le gasho-daemon de ce serveur d’exécution est trop ancien pour suggérer des skills. Mettez gasho-daemon à jour.
app-skills-failed = Impossible de charger les skills : { $error }
app-skills-not-loaded = raison inconnue
app-skills-loading = Chargement des skills…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Impossible de joindre des fichiers dans cette session.
app-attach-remove = Impossible de joindre des fichiers dans cette session. Retirez les pièces jointes.
app-attach-pick = Choisir les fichiers à joindre
app-attach-pick-failed = Impossible d’ouvrir le sélecteur de fichiers : { $error }
app-save-where-failed = Impossible d’ouvrir la fenêtre d’enregistrement : { $error }
app-file-saved = Enregistré : { $path }
app-file-not-saved = Échec de l’enregistrement : { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Impossible de charger les conversations passées.
app-history-not-reopened = Impossible de rouvrir la conversation.
app-history-read-failed = Impossible de charger l’historique. { $error }
app-history-resume-failed = Échec de la reprise. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Échec de la déconnexion : { $error }
app-not-marked-read = Impossible de marquer comme lu : { $error }
app-worktree-not-moved = Impossible de déplacer « { $worktree } » ({ $reason }).
app-sidebar-not-kept = Impossible d’enregistrer l’état de la barre latérale. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Disponible
app-agent-logged-out = Non connecté
app-agent-unknown = Impossible de vérifier l’état
app-agy-missing = agy introuvable (placez-le dans le PATH, ou indiquez-le avec GASHO_AGY_BIN)
app-agy-hub-outdated = Pour l’utiliser, mettez le serveur Gasho à jour vers { $version } ou une version ultérieure

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Ouverte
app-ref-draft = Brouillon
app-ref-done = Terminée
app-ref-not-planned = Non prévue
app-ref-merged = Fusionnée
app-ref-closed = Fermée
app-ref-issue-opened = a ouvert cette issue le { $date }
app-ref-pr-opened = a ouvert cette PR le { $date }
app-ref-pr-merged = · fermée le { $date }
app-ref-files = { $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
}
app-ref-no-changes = Aucune modification
app-ref-sub-issues = Sous-issues { $done }/{ $total }
app-ref-no-sub-issues = Aucune sous-issue
app-ref-comments = { $count ->
    [one] { $count } commentaire
   *[other] { $count } commentaires
}
app-ref-closed-on = Fermée le { $date }
app-ref-missing = #{ $number } introuvable
app-ref-failed = Échec du chargement depuis GitHub
app-ref-gh-logged-out = gh n’est pas connecté à un compte sur cette machine. Pour afficher le contenu, exécutez gh auth login dans un terminal.
app-ref-rate-limit = La limite de l’API est atteinte. Réessayez dans un moment.
app-ref-gh-missing = gh n’est pas installé sur cette machine.

## Small parts

app-resize-tip = Faire glisser pour redimensionner (double-cliquer pour réinitialiser)
app-undo = Annuler
app-badge = { $count ->
    [one] { $count } session attend votre réponse
   *[other] { $count } sessions attendent votre réponse
}
app-desktop-comment = Application native { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Impossible de déterminer l’emplacement du fichier de paramètres (définissez { $variable })
app-config-failed = Impossible de lire ou d’écrire le fichier de paramètres : { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = L’association de cet appareil n’est plus valide. Associez-le à nouveau.
app-hub-too-old = Ce gasho-hub est trop ancien. Son protocole est { $protocol }, et cette application prend en charge les versions { $from } à { $to }.
app-hub-too-new = Cette application GPUI est trop ancienne. Le protocole de gasho-hub est { $protocol }, et cette application prend en charge les versions { $from } à { $to }.
app-hub-url = L’URL doit commencer par http:// ou https:// : { $url }
app-hub-not-there = { $url } ne répond pas comme gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, l’adresse indiquée par { $url }, ne répond pas comme gasho-hub ({ $why })
app-hub-no-answer = Connexion impossible : { $error }
app-hub-unreachable = Connexion à gasho-hub impossible : { $error }
app-hub-status = { $what } a renvoyé { $status }
app-hub-status-why = gasho-hub a renvoyé { $status } : { $why }
app-hub-odd-answer = La réponse de { $path } n’est pas celle d’un gasho-hub
app-hub-not-ok = { $path } a renvoyé ok: false
app-hub-path-unread = Impossible de lire { $path } : { $error }
app-hub-not-json = La réponse de { $path } n’est pas un JSON avec { "{" }"hub"{ "}" }
app-hub-not-url = Le hub indiqué par { $path } n’est pas une URL : { $value }
app-hub-no-cookie = La réponse de gasho-hub ne contient pas le cookie gasho_device
app-hub-answer-unread = Impossible de lire la réponse : { $error }
app-hub-file-unread = Impossible de lire le fichier ({ $status })
app-hub-file-unread-why = Impossible de lire le fichier ({ $status }) : { $why }
app-hub-file-cut = Impossible de lire le fichier en entier : { $error }
app-hub-file-too-large = Le fichier est trop volumineux (limite : { $limit } Mio)
app-hub-image-failed = Impossible de lire l’image : { $error }
app-hub-image-unread = Impossible de lire l’image ({ $status })
app-hub-download-failed = Impossible de télécharger le fichier ({ $status })
app-hub-download-failed-why = Impossible de télécharger le fichier ({ $status }) : { $why }
app-hub-save-cut = Impossible d’enregistrer le fichier en entier : { $error }
app-hub-save-not-placed = Impossible de placer le fichier à l’emplacement d’enregistrement : { $error }
app-hub-no-temporary = Impossible de créer un fichier temporaire
app-hub-no-temporary-why = Impossible de créer un fichier temporaire : { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Connexion à { $url } impossible : { $error }
app-ws-cookie = Impossible de mettre le jeton enregistré dans un cookie
app-ws-no-wait = Impossible de préparer l’attente du WebSocket : { $error }
app-ws-no-thread = Impossible de lancer le thread du WebSocket : { $error }
app-ws-over = La connexion à gasho-hub est fermée
app-ws-handshake = Le handshake a expiré
app-ws-ping = gasho-hub ne répond pas aux pings
app-ws-closed = gasho-hub a fermé la connexion
app-ws-closed-code = gasho-hub a fermé la connexion ({ $code })
app-ws-closed-why = gasho-hub a fermé la connexion ({ $code } : { $reason })
app-ws-kind = Impossible d’attendre sur ce type de connexion
app-ws-address = Aucune adresse trouvée pour { $host }
