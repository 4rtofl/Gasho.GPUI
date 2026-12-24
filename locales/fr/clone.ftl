# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Démarrer une nouvelle session
clone-launch-note = Démarre une session sur un serveur d’exécution. Vous pouvez y écrire depuis Gasho.
clone-launch-note-claude = Démarre { $command } sur un serveur d’exécution. Vous pouvez y écrire depuis Gasho, et l’utiliser aussi depuis l’application officielle.
clone-launch-no-server = Aucun serveur d’exécution ne peut démarrer de session. Il en faut un qui soit connecté et qui puisse ouvrir des terminaux pour les sessions (voir la ligne sur les terminaux dans gasho-daemon doctor).
clone-launch-server = Serveur d’exécution
clone-launch-name = Nom (facultatif)
clone-launch-name-claude = Nom (facultatif, affiché dans l’app officielle)
clone-launch-name-by-codex = Si vide, choisi par Codex
clone-launch-name-by-message = Si vide, repris du premier message
clone-launch-name-example = Exemple : Recherche Bobert
clone-launch-agent = Agent
clone-launch-account-default = { $name } (par défaut)
clone-launch-other-folder = Saisir un autre dossier…
clone-launch-folder-example = /home/rg/repos/… (chemin absolu)
clone-launch-folders-note = La liste contient les dossiers auxquels Claude Code fait confiance et leurs dossiers parents. Si Claude Code ne fait pas encore confiance à un dossier, Gasho vous demande votre accord avant d’y démarrer la session.
clone-launch-folders-note-old = La liste contient les dossiers auxquels Claude Code fait déjà confiance. Pour en utiliser un autre, démarrez-y claude une fois dans un terminal et accordez-lui votre confiance.
clone-launch-start = Démarrer
clone-launch-starting = Démarrage… (30 secondes maximum)
clone-launch-started = La session a démarré.
clone-launch-open = Ouvrir la session

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Pour créer des dossiers et cloner des dépôts, mettez gasho-daemon à jour vers la version 0.10.0 ou ultérieure sur { $server }.
clone-launch-new-folder = Nouveau dossier
clone-launch-from-github = Cloner depuis GitHub
clone-launch-new-folder-name = Nom du dossier à créer dans le dossier sélectionné
clone-launch-make = Créer
clone-launch-making = Création…
clone-launch-made = Dossier créé et sélectionné
clone-launch-not-made = Impossible de créer le dossier.
clone-launch-repo = Dépôt (owner/name ou URL GitHub)
clone-launch-repo-example = Exemple : owner/repo
clone-launch-clone-name = Nom du dossier (facultatif ; si vide, le nom du dépôt)
clone-launch-clone-name-empty = Saisissez un nom pour le dossier de destination du clone.
clone-launch-clone-note = Exécute { $command } avec la CLI GitHub sur { $server }. gh doit être connecté à un compte. Les gros dépôts prennent quelques minutes.
clone-launch-clone = Cloner
clone-launch-cloning = Clonage…
clone-launch-cloned = Dépôt cloné : { $repo }
clone-launch-pick-made = Utiliser ce dossier

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code ne fait pas encore confiance à ce dossier
clone-trust-note = Si vous lui faites confiance, Claude Code pourra lire et modifier les fichiers de ce dossier et exécuter des commandes. Les paramètres du dossier s’appliquent aussi (comme les autorisations et les hooks de .claude/settings.json). Ne faites confiance qu’à ce que vous avez créé et aux dépôts que vous connaissez bien. Claude Code retient votre choix et ne vous le redemandera pas.
clone-trust-warnings = Avertissements de Claude Code
clone-trust-mcp = Si le fichier .mcp.json du dossier contient des serveurs MCP, Gasho ne les active pas (la session démarre avec ces serveurs désactivés).
clone-trust-start = Faire confiance et démarrer

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Saisissez un nom de dossier.
clone-folder-name-spaces = Le nom du dossier ne peut ni commencer ni finir par un espace.
clone-folder-name-reserved = Ce nom ne peut pas être utilisé.
clone-folder-name-slash = Un nom de dossier ne peut pas contenir de /.
clone-folder-name-control = Un nom de dossier ne peut contenir ni saut de ligne ni caractère de contrôle.
clone-folder-name-dash = Le nom ne peut pas commencer par « - ».
clone-folder-name-long = Le nom du dossier est trop long.
clone-repo-empty = Saisissez un dépôt à cloner.
clone-repo-long = Le nom ou l’URL du dépôt est trop long.
clone-repo-form = Saisissez le dépôt sous la forme « owner/name » ou avec son URL GitHub.
clone-parent-empty = Saisissez un dossier de destination.
clone-parent-not-absolute = Saisissez le chemin absolu du dossier de destination.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Dépôt à cloner (owner/name ou URL)
clone-search-place = Dossier, ou chemin commençant par /
clone-search-name = Nom du dossier
clone-step-repo = Dépôt
clone-step-place = Emplacement
clone-step-name = Nom
clone-step-clone = Clonage
clone-status-cloning = Clonage en cours
clone-status-registering = Ajout à la barre latérale
clone-status-done = Terminé
clone-status-not-registered = Échec de l’ajout

## Its list where no working server can clone

clone-no-server = Aucun serveur d’exécution ne peut cloner
clone-no-server-note = Il faut un serveur d’exécution connecté avec gasho-daemon 0.10.0 ou ultérieur.
clone-servers = Serveurs d’exécution
clone-server-old = gasho-daemon est antérieur à 0.10.0

## Its list of the repositories

clone-repos-mine = Vos dépôts GitHub
clone-repos-loading = Chargement
clone-repos-matching = Dépôts correspondants
clone-repos-no-match = Aucun dépôt correspondant. Saisissez owner/name ou une URL pour le cloner directement.
clone-repos-failed = Impossible d’obtenir vos dépôts
clone-repos-failed-hint = Saisissez owner/name ou une URL pour le cloner directement.
clone-repo-typed = Clone exactement ce que vous avez saisi

## Its list of the folders to clone into

clone-place-typed = Dossier saisi
clone-place-repos = { $count ->
    [one] Contient { $count } dépôt que vous avez ajouté
   *[other] Contient { $count } dépôts que vous avez ajoutés
}
clone-place-holder = { $count ->
    [one] Contient { $count } dossier de confiance
   *[other] Contient { $count } dossiers de confiance
}
clone-place-trusted = Dossier de confiance pour Claude Code
clone-place-no-match = Aucun dossier correspondant. Saisissez un chemin commençant par / pour cloner dans ce dossier.
clone-place-server-offline = Hors ligne : clonage impossible pour le moment
clone-place-server-old = Clonage impossible pour le moment : gasho-daemon est antérieur à 0.10.0

## Its folder's name

clone-name-at = Cloner dans
clone-name-does = Clone { $repo } sur { $server }
clone-name-taken = Ce dossier existe déjà. Utilisez un autre nom.
clone-name-server-offline = Clonage impossible sur { $server } pour le moment : hors ligne. Choisissez un autre emplacement.
clone-name-server-old = Clonage impossible sur { $server } pour le moment : son gasho-daemon est antérieur à 0.10.0. Choisissez un autre emplacement.

## The clone as it goes, and how it ended

clone-stage-register = Ajouter à la barre latérale
clone-stage-wait = Les gros dépôts peuvent prendre jusqu’à 10 minutes. Vous ne pouvez pas fermer cette fenêtre avant la fin.
clone-done-start = Démarrer une session ici
clone-failed = Échec du clonage
clone-failed-unknown = Échec du clonage.
clone-failed-again = Choisir un autre dépôt
clone-not-registered = Dépôt cloné, mais pas ajouté
clone-not-registered-unknown = La raison est inconnue.
clone-not-registered-again = Réessayer de l’ajouter

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Le dépôt n’a peut-être pas été cloné
clone-lost-cloning-hub = La connexion au serveur Gasho a été perdue pendant le clonage. Il se poursuit peut-être sur le serveur d’exécution.
clone-lost-cloning-server = Le serveur d’exécution a perdu sa connexion au serveur Gasho pendant le clonage. Le clonage s’y poursuit peut-être.
clone-lost-cloning-hint = Ce dossier apparaîtra une fois le clonage terminé. { $register }
clone-lost-cloning-server-hint = Ce dossier apparaîtra une fois le clonage terminé. Attendez que le serveur d’exécution soit reconnecté. { $register }
clone-lost-registering = Dépôt cloné, mais peut-être pas ajouté
clone-lost-registering-hub = La connexion au serveur Gasho a été perdue pendant l’ajout.
clone-lost-registering-server = Le serveur d’exécution a perdu sa connexion au serveur Gasho pendant l’ajout.
clone-lost-registering-hint = Absent de la liste de la barre latérale ? { $register }
clone-lost-registering-server-hint = Toujours absent de la liste de la barre latérale après la reconnexion du serveur d’exécution ? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Dossier créé : { $path }
clone-left-folder-not-made = Impossible de créer le dossier : { $why }
clone-left-cloned = Dépôt cloné : { $path }
clone-left-not-cloned = Échec du clonage : { $why }
clone-left-needs-trust = Claude Code demande si vous faites confiance à ce dossier. Démarrez à nouveau la session pour répondre.

## The panel that adds a repository, beside the worktrees' title

clone-add = Ajouter un dépôt
clone-add-search = Rechercher, ou saisir un chemin commençant par /
clone-add-from-github = Cloner depuis GitHub…
clone-add-offered = Dépôts à ajouter
clone-add-typed = Dossier saisi
clone-add-unreadable = Dépôts illisibles
clone-add-unregister = Retirer
clone-add-done = Ajouté
clone-add-start = Démarrer une session
clone-add-registered = Déjà ajouté
clone-add-failed = Échec de l’ajout.
clone-add-refused = Ajout du dépôt { $name } : { $why }

## What the panel says in place of repositories

clone-add-no-server = Il n’y a aucun serveur d’exécution.
clone-add-none-connected = Aucun serveur d’exécution n’est connecté.
clone-add-server-offline = { $server } est hors ligne. Vous pourrez ajouter des dépôts dès sa reconnexion.
clone-add-server-old = Sur { $server }, gasho-daemon est trop ancien pour ajouter des dépôts. Mettez gasho-daemon à jour.
clone-add-offers-old = Sur { $server }, gasho-daemon est trop ancien pour suggérer des dépôts. Mettez gasho-daemon à jour pour voir des suggestions.
clone-add-no-match =
    Aucun dépôt correspondant.
    Saisissez un chemin commençant par / pour ajouter un dossier absent de la liste.
clone-add-none-trusted =
    Aucun dépôt Git dans les dossiers auxquels Claude Code fait confiance.
    Saisissez un chemin commençant par / pour ajouter un autre dossier.
clone-add-all-registered =
    Tous les dépôts trouvés ont déjà été ajoutés.
    Saisissez un chemin commençant par / pour ajouter un autre dossier.

## The sidebar's list while it is empty

clone-add-none-yet = Aucun dépôt pour le moment.
clone-add-none-shown = Aucun dépôt à afficher.
