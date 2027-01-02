# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Ouvrir IntegratedBrowser
browser-close = Fermer IntegratedBrowser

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

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Effacer les cookies et les données enregistrées ?
browser-data-note = Vous serez déconnecté des sites ouverts dans le navigateur de la session « { $session } ».
browser-data-clear-now = Effacer
browser-data-clearing = Effacement…
browser-data-not-open = Le navigateur n’est pas ouvert.
