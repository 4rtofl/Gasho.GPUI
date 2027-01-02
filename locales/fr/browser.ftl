# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Ouvrir IntegratedBrowser
browser-close = Fermer IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Ouvrir IntegratedBrowser ({ $agent } a le contrôle)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Nouvel onglet
browser-close-tab = Fermer l’onglet
browser-widen = Agrandir par-dessus la conversation
browser-put-beside = Remettre à côté de la conversation
browser-go-forward = Suivant
browser-stop-loading = Arrêter
browser-more-actions = Plus
browser-address-hint = URL ou numéro de port

## The menu

browser-page-width = Largeur de la page
browser-width-of-panel = Largeur du panneau
browser-width-of-tablet = Tablette
browser-width-of-phone = Téléphone
browser-open-in-default = Ouvrir dans le navigateur par défaut
browser-clear-site-data = Effacer les cookies et les données enregistrées

## The pages offered

browser-ports = Ports utilisés
browser-ports-of = Ports utilisés sur { $server }
browser-recent-pages = Pages récentes

## Why there is no page

browser-starting = Ouverture du navigateur…
browser-not-opened = Échec de l’ouverture du navigateur
browser-no-chromium = Chromium n’est pas installé
browser-needs-chromium = Pour utiliser le navigateur, il faut télécharger Chromium sur { $server }.
browser-fetch-chromium = Télécharger Chromium
browser-fetching-chromium = Téléchargement de Chromium
browser-unreachable = Connexion à { $place } impossible
browser-port-unused = Aucun programme n’écoute sur ce port sur { $server }.
browser-open-place = Ouvrir { $place }
browser-reconnecting = Reconnexion au serveur Gasho…
browser-server-unknown = Aucune information sur ce serveur d’exécution.
browser-old-daemon = Sur ce serveur d’exécution, gasho-daemon est trop ancien pour ouvrir un navigateur. Mettez gasho-daemon à jour.
browser-session-gone = Cette session n’est pas sur le serveur d’exécution.

## Errors

browser-only-web = Seules les adresses http et https peuvent être ouvertes.
browser-address-unreadable = Impossible de lire cette adresse.
browser-address-too-long = Cette adresse est trop longue.
browser-not-copied = Échec de la copie. { $error }
browser-copied-in-part = Le texte sélectionné est long : seuls les 100{ "\u202F" }000 premiers caractères ont été copiés.
browser-paste-too-long = Le texte à coller est trop long (64 Ko au maximum).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Seule la première option est affichée
   *[other] Seules les { $count } premières options sont affichées
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Ajouter un commentaire
browser-comment-end = Terminer (Esc)
browser-comment-hint = Écrire un commentaire
browser-comment-post-now = Publier aussitôt
browser-comment-post = Publier
browser-comment-put = Ajouter
browser-comment-delete = Supprimer
browser-comment-maybe-sent = Peut-être pas envoyé
browser-comments-show = Afficher la pile de commentaires
browser-comments-hide = Fermer la pile de commentaires
browser-comments-post-all = Publier tous les commentaires
browser-comments-post-all-now = Tout publier
browser-comments-count = { $count ->
    [one] { $count } commentaire
   *[other] { $count } commentaires
}
browser-comments-none = Aucun commentaire.
browser-comments-not-sent = Échec de l’envoi des commentaires
browser-comments-not-sent-why = Échec de l’envoi des commentaires. { $why }
browser-session-takes-none = Impossible d’envoyer quoi que ce soit à cette session pour le moment.
browser-comments-answer-first = Répondez d’abord à la question ou à la demande d’autorisation, puis publiez.
browser-comments-too-long = Impossible d’envoyer plus de { $max } caractères à la fois. Retirez des commentaires ou raccourcissez-les.
browser-comment-post-now-not-kept = Impossible d’enregistrer le réglage « Publier aussitôt ». { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Joindre une capture à la conversation
browser-console-attach = Joindre à la conversation
browser-console-errors = { $count ->
    [one] Console ({ $count } erreur)
   *[other] Console ({ $count } erreurs)
}
browser-console-empty = Rien pour l’instant.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } a le contrôle
browser-agent-held = Vous avez le contrôle. { $agent } attend
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Prendre le contrôle
# The button beside browser-agent-held.
browser-agent-give = Rendre à { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Pointer « { $name } »
browser-cursor-click-of = Cliquer sur « { $name } »
browser-cursor-click = Cliquer
browser-cursor-type-of = Écrire dans « { $name } »
browser-cursor-type = Écrire
browser-cursor-key-of = Appuyer sur une touche dans « { $name } »
browser-cursor-key = Appuyer sur une touche
browser-cursor-scroll-of = Faire défiler « { $name } »
browser-cursor-scroll = Faire défiler
browser-cursor-navigate-of = Ouvrir « { $name } »
browser-cursor-navigate = Ouvrir une page
browser-cursor-read-of = Lire « { $name } »
browser-cursor-read = Lire la page
browser-cursor-console-of = Lire la console de « { $name } »
browser-cursor-console = Lire la console
browser-cursor-screenshot-of = Capturer « { $name } »
browser-cursor-screenshot = Faire une capture d’écran

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Autorisation du navigateur
browser-ask = Contrôler { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Ouvrir et contrôler { $site } dans le navigateur jusqu’à la fin de cette session

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Effacer les cookies et les données enregistrées ?
browser-data-note = Vous serez déconnecté des sites ouverts dans le navigateur de la session « { $session } ».
browser-data-clear-now = Effacer
browser-data-clearing = Effacement…
browser-data-not-open = Le navigateur n’est pas ouvert.
