# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Fichiers
files-new = Nouveau fichier
files-new-tip = Créer un fichier dans ce dossier
files-edit = Modifier
files-edit-tip = Modifier ce fichier
files-edit-read-only = Impossible d’écrire dans ce fichier (lecture seule)
files-stop-editing = Annuler
files-save-tip = Enregistrer (Ctrl+S, ⌘S)

## A new file

files-new-name = Nom du nouveau fichier (créé dans ce dossier)
files-create = Créer
files-creating = Création…
files-not-created = Impossible de créer le fichier.
files-name-missing = Saisissez un nom de fichier.
files-name-spaces = Un nom de fichier ne peut ni commencer ni finir par un espace.
files-name-not-allowed = Ce nom ne peut pas être utilisé.
files-name-slash = Un nom ne peut pas contenir de /. Pour créer le fichier dans un autre dossier, ouvrez d’abord ce dossier.
files-name-control = Un nom de fichier ne peut contenir ni saut de ligne ni caractère de contrôle.
files-name-long = Le nom du fichier est trop long.

## The files of a folder

files-empty-folder = Ce dossier est vide.
files-truncated = Seuls les { $count } premiers sont affichés, par ordre alphabétique.
files-read-at = Chargé à { $time }
files-outside = Hors du dossier
files-outside-tip = Impossible d’ouvrir les liens vers l’extérieur du dossier de la session.
files-broken-link = Lien rompu
files-cannot-open = Ne s’ouvre pas
files-unsaved = Non enregistré

## A file

files-changed = Modifié { $time }
files-lines = { $count ->
    [one] { $count } ligne
   *[other] { $count } lignes
}
files-crlf = Les sauts de ligne de ce fichier sont en CRLF. Ils le restent à l’enregistrement.
files-read-only = Lecture seule
files-unsaved-changes = Modifications non enregistrées
files-saved = Enregistré ({ $time })
files-view = Aperçu
files-source = Texte
files-wrap = Retour à la ligne
files-wrap-tip = Afficher les longues lignes sur plusieurs lignes
files-too-large = Ce fichier est trop volumineux pour être affiché ({ $size }). Limites : 1 Mo pour le texte, 5 Mo pour les images.
files-not-text = Ce n’est pas un fichier texte (il est binaire, ou son encodage n’est pas UTF-8) : il n’est pas affiché.
files-empty-file = Ce fichier est vide.
files-encoding-auto = Automatique
files-view-only = Lecture seule
files-view-only-tip = Seuls les fichiers lisibles correctement en UTF-8 peuvent être modifiés et enregistrés
files-crlf-view-only = Ce fichier a des fins de ligne CRLF.
files-loading = Chargement…
files-line-too-long = Une ligne est trop longue : le texte n’est pas affiché. Si l’encodage n’est pas le bon, choisissez-en un autre dans le champ ci-dessus.
files-not-text-in-encoding = Le fichier n’est pas lisible comme du texte : il n’est pas affiché. Essayez un autre encodage dans le champ ci-dessus.

## Saving a file

files-not-saved = Impossible d’enregistrer le fichier.
files-conflict = Ce fichier a été modifié (peut-être par Claude) depuis que vous avez commencé à l’éditer. Si vous l’écrasez, ces changements seront perdus.
files-conflict-refused = Le fichier n’a pas été enregistré. Il a été modifié (peut-être par Claude) depuis que vous avez commencé à l’éditer. Si vous l’écrasez, ces changements seront perdus.
files-overwrite = Écraser
files-discard-and-reload = Abandonner les modifications et recharger
files-discard-and-reload-question = Abandonner vos modifications et charger le fichier dans son état actuel ?
files-discard-question = Abandonner vos modifications non enregistrées et quitter l’édition ?
files-leave-title = Quitter le site ?
files-leave-detail = Vos modifications ne seront peut-être pas enregistrées.
files-leave = Quitter
files-view-not-kept = Impossible d’enregistrer le mode d’affichage des fichiers. { $error }

## A picture

files-image-loading = Chargement de l’image…
files-image-format = Impossible d’afficher les images de ce format ({ $type }).
files-image-unreadable = Impossible de lire les données de l’image.
files-image-not-decoded = Impossible de décoder l’image. { $error }
files-image-not-read = Ce fichier n’a pas pu être lu comme une image : il n’est pas affiché.
files-image-too-large = Cette image est trop volumineuse pour être affichée ({ $size }). Limite : 5 Mo.
files-image-previous = Image précédente (←)
files-image-next = Image suivante (→)
files-image-scale = Zoom
files-image-fit = Ajuster
files-image-fit-tip = Revenir à la taille où l’image tient en entier

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Retour à la session
files-panel-width-not-kept = Impossible d’enregistrer la largeur du panneau. { $error }
files-session-not-found = Cette session est introuvable. Elle est terminée, ou gasho-daemon n’est pas connecté sur { $name }.
files-session-not-found-unnamed = Cette session est introuvable. Elle est terminée, ou le gasho-daemon de ce serveur d’exécution n’est pas connecté.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Arrêter le shell
files-terminal-opening = Ouverture…
files-terminal-reopen = Rouvrir
files-terminal-reconnecting = Reconnexion au serveur Gasho…
files-terminal-exited = Le shell s’est arrêté.
files-terminal-exited-code = Le shell s’est arrêté (code de sortie { $code }).
files-terminal-exited-error = Le terminal s’est arrêté : { $error }
files-terminal-not-opened = Impossible d’ouvrir le terminal.
files-terminal-hub-old = Ce gasho-hub ne prend pas en charge les terminaux. Mettez gasho-hub à jour.
files-terminal-not-permitted = { $plugin } n’a pas l’autorisation d’ouvrir un terminal (permissions dans gasho-plugin.json).
files-terminal-server-unknown = Ce serveur d’exécution est inconnu.
files-terminal-daemon-old = Le gasho-daemon de ce serveur d’exécution est trop ancien pour ouvrir un terminal. Mettez gasho-daemon à jour.
files-terminal-no-session = Cette session n’est pas sur le serveur d’exécution.
