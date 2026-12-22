# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Comptes
accounts-note = Les comptes de chaque serveur d’exécution : Claude Code, Codex, Antigravity et connexions API.
accounts-note-two-agents = Les comptes Claude Code et Codex de chaque serveur d’exécution.
accounts-no-machines = Aucun serveur d’exécution pour le moment.
accounts-awaiting-machines = En attente de la liste des serveurs d’exécution…
accounts-no-agents = Ni Claude Code ni Codex n’ont été trouvés.
accounts-agents-untold = Ce gasho-daemon ne transmet pas l’état de ses agents.
accounts-daemon-too-old = Ce gasho-daemon ne permet pas de se connecter ni de changer de compte sur cet écran. Mettez-le à jour pour pouvoir le faire.
accounts-log-in-by-command = Pour vous connecter, exécutez cette commande sur le serveur d’exécution.
accounts-none = Aucun compte.
accounts-none-add = Aucun compte. Ajoutez-en un avec +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Connexion API
accounts-how-claude = Se connecter dans un navigateur, puis coller un code
accounts-how-codex = Saisir un code d’appareil dans un navigateur
accounts-how-antigravity = Se connecter avec Google, puis coller un code
accounts-how-api = Ajouter une URL, un modèle et une clé API

## An account

accounts-home = Connexion existante sur cette machine
accounts-no-address = Compte à l’adresse inconnue
accounts-this-one = ce compte
accounts-state-ready = Prêt à l’emploi
accounts-state-logged-out = Non connecté
accounts-state-unchecked = Impossible de vérifier l’état
accounts-state-unknown = État inconnu
accounts-no-limits = Pas un forfait Claude.ai : aucune limite d’utilisation
accounts-reading-usage = Chargement de l’utilisation…

## The buttons of the list

accounts-add = Ajouter un compte
accounts-log-in = Se connecter
accounts-log-out = Déconnecter
accounts-make-default = Définir par défaut

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] { $count } tour de Codex est en cours. Changer de compte redémarre Codex, ce qui arrête ce tour. Changer quand même ?
   *[other] { $count } tours de Codex sont en cours. Changer de compte redémarre Codex, ce qui arrête ces tours. Changer quand même ?
}
accounts-ask-log-out = Déconnecter { $name } ?
accounts-ask-log-out-default = Déconnecter { $name } ? C’est le compte par défaut : il sera remplacé par la connexion existante sur cette machine.
accounts-ask-log-out-of = Déconnecter { $name } ({ $provider }) ?
accounts-ask-log-out-in-use = Les sessions ci-dessous utilisent { $name }. Si vous le déconnectez, elles ne pourront plus continuer avec ce compte. Le déconnecter quand même ?
accounts-ask-remove-api = Retirer la connexion API « { $name } » ? Sa clé sera aussi supprimée de cette machine.
accounts-ask-remove-api-in-use = Les sessions ci-dessous utilisent la connexion API « { $name } ». Si vous la retirez, elles ne pourront plus continuer avec elle. La retirer quand même ?
accounts-switch-now = Arrêter et changer
accounts-log-out-now = Déconnecter
accounts-remove-now = Retirer

## What was done, under the accounts

accounts-logged-in = Connexion réussie.
accounts-logged-out = Déconnexion effectuée : { $name }.
accounts-removed = Connexion API retirée : { $name }.
accounts-added = Compte ajouté : { $name }.
accounts-cvp-on = CVP activé pour { $name }. Les sessions Opus, Sonnet et Mythos de ce compte affichent « CVP » à côté du nom du modèle.
accounts-cvp-off = CVP désactivé pour { $name }.
accounts-switched = { $name } est maintenant le compte par défaut. Les nouvelles sessions l’utiliseront.
accounts-switched-stopped = { $count ->
    [one] { $name } est maintenant le compte par défaut. { $count } tour de Codex a été arrêté.
   *[other] { $name } est maintenant le compte par défaut. { $count } tours de Codex ont été arrêtés.
}
accounts-default-set = { $name } est maintenant le compte par défaut pour { $provider }. Les nouvelles sessions l’utiliseront.
accounts-default-set-stopped = { $count ->
    [one] { $name } est maintenant le compte par défaut pour { $provider }. { $count } tour de Codex a été arrêté.
   *[other] { $name } est maintenant le compte par défaut pour { $provider }. { $count } tours de Codex ont été arrêtés.
}
accounts-failed = L’opération a échoué.

## A login under way

accounts-open-login-page = Ouvrir la page de connexion
accounts-copy-url = Copier l’URL
accounts-login-page = 1. Ouvrez la page de connexion et connectez-vous.
accounts-login-enter-code = 2. Saisissez ce code sur la page.
accounts-login-paste-code = 2. Collez le code affiché par la page après la connexion.
accounts-code = Code
accounts-send-code = Envoyer
accounts-login-waiting = En attente de la fin de la connexion…
accounts-cancel-login = Annuler

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Ajouter un compte { $provider }
accounts-add-api-title = Ajouter une connexion API
accounts-add-saved-on = Sera enregistré sur { $machine }
accounts-add-done = Compte ajouté : { $detail }
accounts-step-page = Ouvrir la page de connexion et se connecter
accounts-step-google = Se connecter avec votre compte Google
accounts-step-enter-code = Saisir ce code sur la page
accounts-step-paste-code = Coller le code affiché par la page après la connexion
accounts-step-paste-code-google = Coller le code d’autorisation affiché par la page
accounts-step-wait = Attendre la fin de la connexion
accounts-login-starting = Lancement de la connexion…
accounts-login-again = Recommencer
accounts-login-not-started = Impossible de lancer la connexion.
accounts-code-refused = Le code n’a pas été accepté.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL d’une API compatible avec Anthropic
accounts-api-model = Nom du modèle
accounts-api-context = Contexte (facultatif)
accounts-api-key = Clé API
accounts-api-key-note = Enregistrée uniquement sur ce serveur d’exécution. Le serveur Gasho ne la conserve pas.
accounts-api-key-show = Afficher la clé
accounts-api-key-hide = Masquer la clé
accounts-api-name-wrong = Le nom doit contenir de 1 à { $max } caractères, sans caractère de contrôle.
accounts-api-model-wrong = Le nom du modèle doit contenir de 1 à { $max } caractères, sans caractère de contrôle.
accounts-api-context-wrong = Le contexte doit être compris entre 1 et { $max } tokens.
accounts-api-key-wrong = La clé API doit tenir sur une ligne de 1 à { $max } octets, sans espace ni caractère de contrôle.
accounts-api-url-wrong = L’URL n’est pas valide.
accounts-api-url-scheme = L’URL doit commencer par https:// ou http://.
accounts-api-url-login = L’URL ne peut contenir ni nom d’utilisateur ni mot de passe.
accounts-api-url-far = Une URL http ne fonctionne que pour cette machine, une adresse privée ou une adresse Tailscale. Utilisez https pour le reste.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Changer de compte
accounts-switch-about = Met cette session en pause et reprend la même conversation avec le compte choisi. Le cache de prompts est perdu : la prochaine réponse prendra plus de temps et consommera davantage.
accounts-switch-about-paused = Cette session est en pause. À la prochaine reprise, elle utilisera le compte choisi.
accounts-switch-current = Compte actuel : { $name }
accounts-switch-run = Changer
accounts-switch-running = Changement…
accounts-switch-failed = Impossible de changer de compte.
accounts-switch-not-claude = Seules les sessions Claude Code peuvent changer de compte.
accounts-switch-api-stays = Une conversation sur une connexion API ne peut pas passer à un autre compte (pour que son contenu ne soit pas envoyé à un autre service).
accounts-switch-in-turn = Impossible de changer de compte pendant un tour. Attendez que la session soit prête pour un prompt.
accounts-switch-input-waits = Un prompt est en attente d’envoi. Changez de compte quand il aura été envoyé et que la session sera prête pour un prompt.
accounts-switch-background = Un travail est en cours en arrière-plan. Changez de compte quand il sera terminé ou arrêté.
accounts-switch-no-target = Aucun autre compte disponible. Connectez-vous sur l’écran Comptes.
