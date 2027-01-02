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
app-notice-done = Réponse terminée
app-notice-permission = Réponse attendue
app-notice-idle = Prêt pour un prompt
app-notice-error = Arrêt sur erreur
app-notification-open = Ouvrir

## Before the connection (src/ui/auth.rs)

app-connecting = Connexion au serveur Gasho…
app-connect-failed = Connexion au serveur Gasho impossible
app-connect-failed-note = Gasho réessaie automatiquement. Si vous avez changé l’URL, cliquez sur « Se reconnecter ».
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
app-list-unread-newer = Impossible de lire la nouvelle liste envoyée par le serveur Gasho (gasho-hub). La liste affichée est la précédente : certains éléments ne sont plus à jour.
app-list-unread-first = Impossible de lire la liste envoyée par le serveur Gasho (gasho-hub) : les serveurs d’exécution et les sessions ne peuvent pas être affichés.
app-list-unread-update = { $told } Mettez l’application GPUI et le serveur Gasho à jour vers leur dernière version.
app-list-unread = Impossible de lire la liste.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } est disponible. Mettez l’application à jour avec la méthode que vous avez utilisée pour l’installer.
app-update-by-package = { $version } est disponible. Mettez l’application à jour avec cette commande.
app-update-move-app = { $version } est disponible. Pour mettre à jour d’ici, déplacez { $app }.app dans le dossier Applications, puis rouvrez l’application.
app-update-downloading = Téléchargement de { $version } ({ $percent } %)
app-update-checking = Vérification de { $version }…
app-update-ready = { $version } est prête. Si vous rouvrez l’application, le texte non envoyé sera perdu.
app-update-ready-unsaved = { $version } est prête. Si vous rouvrez l’application, le texte non envoyé et les modifications de fichiers non enregistrées seront perdus.
app-update-leave = Rouvrir
app-update-leaving = Réouverture avec { $version }…
app-update-failed = Échec de la mise à jour vers { $version }. { $why }.
app-update-again = Réessayer
app-update-open-release = Ouvrir la page de la version
app-update-did-not-start = { $version } n’a pas démarré : { $this } a été rétablie.
app-update-not-put = Échec du passage à { $version } : l’application a été rouverte avec { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Accueil
app-worktree-not-listed = Ce worktree n’est pas dans la barre latérale.
app-worktree-empty = Ce worktree n’a aucune session. Démarrez-en une avec le + à droite des onglets, ou rouvrez une conversation passée depuis l’historique à gauche.
app-worktree-empty-without-tabs = Ce worktree n’a aucune session. Démarrez-en une, ou rouvrez une conversation passée depuis l’historique, à gauche dans la ligne du dessus.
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
app-palette-next-session = Aller à la session suivante
app-palette-no-next-session = C’est la dernière session de la barre latérale.
app-palette-previous-session = Aller à la session précédente
app-palette-no-previous-session = C’est la première session de la barre latérale.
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
app-folder-missing = Saisissez un dossier.
app-launched = Session démarrée
app-launched-warning = Session démarrée ({ $warning })
app-not-launched = Impossible de démarrer la session.
app-not-launched-in = Nouvelle session dans « { $worktree } » : { $why }
app-unknown-reason = raison inconnue
app-register-folder-in-panel = Vous pouvez ajouter ce dossier avec « Ajouter un dépôt » dans la barre latérale.
app-register-folder-in-menu = Vous pouvez ajouter ce dossier avec « Ajouter ou retirer des dépôts… » dans le menu de filtrage.

## The open session (src/ui/mod.rs)

app-send-failed = Échec de l’envoi
app-not-sent = Échec de l’envoi.
app-task-not-stopped = Échec de l’arrêt.
app-not-answered = Échec de l’envoi de la réponse.
app-cancel-failed = Échec de l’annulation.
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

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Échec de la déconnexion : { $error }
app-worktree-not-moved = Impossible de déplacer { $worktrees } ({ $reason }).
app-worktree-not-moved-first = « { $worktree } »
app-worktree-not-moved-next = { $worktrees }, « { $worktree } »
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
app-settings-not-kept = Impossible d’enregistrer les paramètres. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Cet appareil n’est pas associé.
app-hub-shuts-out = Le serveur Gasho n’autorise pas les connexions depuis le réseau de cet appareil. Vérifiez les paramètres du serveur (GASHO_ALLOW_NETS) ou utilisez une URL https://.
app-hub-too-old = Ce gasho-hub est trop ancien. Son protocole est { $protocol }, et cette application prend en charge les versions { $from } à { $to }.
app-hub-too-new = Cette application GPUI est trop ancienne. Le protocole de gasho-hub est { $protocol }, et cette application prend en charge les versions { $from } à { $to }.
app-hub-url = L’URL doit commencer par http:// ou https:// : { $url }
app-hub-not-there = { $url } ne répond pas comme un serveur Gasho ({ $why }). { $then }
app-hub-not-where-told = { $hub }, l’adresse indiquée par { $url }, ne répond pas comme un serveur Gasho ({ $why })
app-hub-unreachable = Connexion au serveur Gasho impossible.
app-hub-status = { $path } a renvoyé { $status }
app-hub-status-alone = Le serveur Gasho a renvoyé { $status }
app-hub-status-why = Le serveur Gasho a renvoyé { $status } : { $why }
app-hub-odd-answer = La réponse de { $path } n’est pas celle d’un serveur Gasho
app-hub-not-ok = { $path } a renvoyé ok: false
app-hub-not-json = La réponse de { $path } n’est pas un JSON avec { "{" }"hub"{ "}" }
app-hub-not-url = Le hub indiqué par { $path } n’est pas une URL : { $value }
app-hub-redirect-not-followed = Cette application ne passe pas automatiquement à l’adresse vers laquelle { $path } redirige. Si vous avez déplacé le serveur, associez à nouveau cet appareil avec la nouvelle URL.
app-hub-not-followed = Cette application ne passe pas automatiquement à { $hub }, l’adresse indiquée par { $path }. Si vous avez déplacé le serveur, associez à nouveau cet appareil avec la nouvelle URL.
app-hub-no-cookie = La réponse du serveur Gasho ne contient pas le cookie gasho_device
app-hub-refused-too-often = Trop de tentatives. Attendez quelques minutes, puis saisissez à nouveau le code.
app-hub-refused-code = Le code est incorrect, déjà utilisé ou expiré.
app-hub-refused = Erreur ({ $status }) : { $why }
app-hub-answer-unread = Impossible de lire la réponse : { $error }
app-hub-file-unread = Impossible de lire le fichier ({ $status })
app-hub-file-unread-why = Impossible de lire le fichier ({ $status }) : { $why }
app-hub-file-cut = Impossible de lire le fichier en entier : { $error }
app-hub-file-cut-or-changed = La connexion a été coupée, ou le fichier a changé pendant la lecture
app-hub-file-size-unknown = Impossible de connaître la taille du fichier
app-hub-file-refused = Le serveur d’exécution n’a pas pu lire ce fichier (403)
app-hub-file-gone = Le fichier n’existe pas (supprimé ou déplacé)
app-hub-file-offline = Impossible de lire le fichier, car le serveur d’exécution est hors ligne (503)
app-hub-file-no-answer = Le serveur d’exécution n’a pas répondu (504)
app-hub-file-too-large = Le fichier est trop volumineux (limite : { $limit } Mio)
app-hub-image-failed = Impossible de lire l’image : { $error }
app-hub-image-unread = Impossible de lire l’image ({ $status })
app-hub-download-failed = Impossible de télécharger le fichier ({ $status })
app-hub-download-failed-why = Impossible de télécharger le fichier ({ $status }) : { $why }
app-hub-save-cut = Impossible d’enregistrer le fichier en entier : { $error }
app-hub-save-not-placed = Impossible de placer le fichier à l’emplacement d’enregistrement : { $error }
app-hub-no-temporary = Impossible de créer un fichier temporaire
app-hub-no-temporary-why = Impossible de créer un fichier temporaire : { $error }
app-hub-no-connection = Connexion à gasho-hub impossible : { $error }
app-hub-component-refused = Impossible de télécharger le composant ({ $status })
app-hub-component-refused-why = Impossible de télécharger le composant ({ $status }) : { $why }
app-hub-component-failed = Impossible de télécharger le composant : { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Une autre mise à jour est en cours. Attendez qu’elle se termine.
app-update-unreachable = Connexion au site de téléchargement impossible : { $error }
app-update-status = Le site de téléchargement a renvoyé { $status }
app-update-answer-unread = Impossible de lire la réponse du site de téléchargement : { $error }
app-update-cut = Le téléchargement a été interrompu : { $error }
app-update-no-folder = Impossible de créer un dossier pour la mise à jour : { $error }
app-update-no-lock = Impossible d’obtenir le verrou pour la mise à jour : { $error }
app-update-not-written = Impossible d’enregistrer le fichier téléchargé : { $error }
app-update-wrong-size = { $file } fait { $came } o, mais le site de téléchargement indique { $told } o
app-update-wrong-sha256 = Le SHA-256 du fichier { $file } ne correspond pas à celui indiqué par le site de téléchargement
app-update-not-unpacked = Impossible de décompresser { $file } : { $error }
app-update-bad-path = L’archive contient un chemin qui en sort ou un lien : { $path }
app-update-without-app = { $file } ne contient pas cette application
app-update-no-program = L’archive ne contient aucun programme exécutable
app-update-not-run = Impossible d’exécuter la nouvelle version : { $error }
app-update-run-failed = Impossible d’exécuter la nouvelle version ({ $status })
app-update-says-nothing = La nouvelle version n’indique pas de quelle application il s’agit
app-update-says-unread = Impossible de lire la réponse de la nouvelle version
app-update-other-app = L’archive contient { $found }, et non { $told }
app-update-not-started = Impossible de lancer le processus de mise à jour : { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Connexion à { $url } impossible : { $error }
app-ws-cookie = Impossible de mettre le jeton enregistré dans un cookie
app-ws-no-wait = Impossible de préparer l’attente du WebSocket : { $error }
app-ws-no-thread = Impossible de lancer le thread du WebSocket : { $error }
app-ws-handshake = Le handshake a expiré
app-ws-ping = gasho-hub ne répond pas aux pings
app-ws-closed = gasho-hub a fermé la connexion
app-ws-closed-code = gasho-hub a fermé la connexion ({ $code })
app-ws-closed-why = gasho-hub a fermé la connexion ({ $code } : { $reason })
app-ws-cut = La connexion à gasho-hub a été perdue
app-ws-kind = Impossible d’attendre sur ce type de connexion
app-ws-address = Aucune adresse trouvée pour { $host }
app-ws-full = Envoi impossible, car gasho-hub n’accepte pas de messages
app-ws-too-large = Impossible d’envoyer le message, car il est trop volumineux

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = La page ne contient pas gashoHost
app-page-version = Les versions de gashoHost ne correspondent pas (page : { $page }, cette application : { $app })
app-page-stopped = L’application s’est arrêtée : { $error }
app-page-no-reason = La page n’a donné aucune raison
app-page-no-answer = La page n’a pas répondu
app-direct-registers-both = Le gasho-daemon de cette machine est associé en même temps ; les sections et les paramètres sont conservés.
app-direct-back = Utiliser sans associer
app-direct-moved = Le gasho-daemon de cette machine a été associé à un serveur Gasho. Associez aussi cet appareil pour reprendre où vous en étiez.
app-direct-not-registered = Impossible d’associer le gasho-daemon de cette machine : { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = L’application Android n’a fourni aucun hôte
