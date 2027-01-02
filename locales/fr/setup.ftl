# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Commencer
setup-method = Méthode de configuration
setup-method-note = Vous pouvez lancer la configuration des serveurs à tout moment.
setup-quick = Configuration rapide
setup-quick-note-mac = Configure Gasho sur ce Mac.
setup-quick-note-pc = Configure Gasho sur ce PC.
setup-servers = Configuration des serveurs
setup-servers-note = Se connecte à vos serveurs en SSH et y configure Gasho.
setup-have-server = Vous avez déjà un serveur Gasho ?
setup-daemon-stopped = Daemon est arrêté
setup-daemon-not-ready = Impossible de préparer Daemon.
setup-back = Retour à la configuration

## The machines

setup-step-machines = Machines
setup-step-software = Autres logiciels
setup-machines-title = Machines où exécuter les agents
setup-machines-note = Ajoutez, en SSH, les machines sur lesquelles vos agents travailleront.
setup-machines-none = Aucune machine à laquelle vous vous êtes déjà connecté n’a été trouvée.
setup-machine-add = Ajouter une machine
setup-os-unknown = OS inconnu
setup-connecting = Connexion
setup-ssh-unreachable = Connexion à { $host } impossible. Vérifiez l’adresse et que le serveur SSH est en cours d’exécution.
setup-next = Suivant

## Adding a machine

setup-add-title = Ajouter une machine
setup-add-name = Nom affiché
setup-add-host = Nom d’hôte
setup-add-more = Paramètres avancés
setup-add-port = Port (facultatif)
setup-add = Ajouter
setup-add-required = Saisissez un nom affiché et un nom d’hôte.
setup-port-invalid = Saisissez un numéro de port de 1 à 65535.
setup-add-already = { $host } figure déjà dans la liste.

## Editing how a machine is connected to

setup-edit = Modifier la connexion
setup-edit-user = Nom d’utilisateur
setup-edit-address = Adresse de la machine
setup-edit-port = Port
setup-edit-rejoins = L’enregistrement relance la connexion avec les nouvelles informations.
setup-edit-required = Saisissez un nom d’utilisateur et l’adresse de la machine.
setup-edit-listed = { $host } figure déjà dans la liste.

## Connecting to a machine

setup-connect-title = Se connecter à la machine
setup-ssh-going = Connexion en SSH…
setup-trust = C’est votre première connexion à cette machine. Vérifiez son empreinte. Poursuivre la connexion ?
setup-trust-yes = Oui
setup-trust-no = Non
setup-checking = Vérification
setup-print-write = Saisir l’empreinte
setup-print-label = Empreinte relevée sur la machine
setup-print-match = Comparer et se connecter
setup-print-required = Saisissez l’empreinte.
setup-print-differs = Les empreintes ne correspondent pas.
setup-password = Mot de passe
setup-connect = Se connecter
setup-password-required = Saisissez le mot de passe.
setup-password-wrong = Mot de passe incorrect. Saisissez-le à nouveau.
setup-refused = Impossible de se connecter avec une clé SSH, et la machine n’autorise pas les mots de passe.
setup-refused-mac = Ajoutez la clé publique de ce Mac sur la machine, puis reconnectez-vous.
setup-refused-pc = Ajoutez la clé publique de ce PC sur la machine, puis reconnectez-vous.

## What is to be installed, before it is

setup-confirm-title = Confirmer l’installation
setup-confirm-daemon = Machines où installer Daemon
setup-confirm-daemon-note = Daemon est une application qui reste active pour que Gasho puisse contrôler les agents.
setup-confirm-windows = Daemon ne peut pas être installé en SSH sur les machines Windows.
setup-relay = Serveur relais
setup-relay-note = Gasho a besoin d’un serveur relais qui réunit les Daemons.
setup-relay-windows = Sur une machine Windows, vous installez vous-même le serveur relais. Ouvrez ce fichier sur la machine choisie. Pour que d’autres machines s’y connectent, autorisez-y le port TCP 7742 dans le Pare-feu Windows.
setup-relay-windows-off = Le serveur relais ne fonctionne pas sur { $machine }. Ouvrez le fichier téléchargé sur cette machine, puis réessayez.
setup-relay-best = Recommandée
setup-relay-find = Rechercher une machine
setup-relay-none = Aucune machine trouvée.
setup-install = Installer
setup-terminal-run = Exécutez cette commande dans un terminal sur { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Installer les autres logiciels
setup-software-none = Il vous faut au moins l’un de ces agents : Claude Code, Codex, Antigravity ou Qwen Code.
setup-install-all = Installer partout
setup-login = Se connecter
setup-git-set = Configurer
setup-choose-machine = Choisir une machine pour { $product }
setup-do-install = Installer sur { $machine }
setup-do-login = Se connecter sur { $machine }
setup-do-git = Configurer sur { $machine }
setup-waiting = En attente
setup-installing = Installation
setup-failed = Échec
setup-logged-in = Connecté
setup-git-done = Configuré
setup-optional = Facultatif
setup-left = { $count ->
    [one] { $count } machine restante
   *[other] { $count } machines restantes
}
setup-installing-on = Installation sur { $machines }
setup-core-installing = Installation du serveur relais et de Daemon
setup-not-installed = Échec de l’installation sur { $machine } : { $product }
setup-relay-unreachable = Connexion à { $host } impossible. Vérifiez l’adresse et que le serveur relais est en cours d’exécution.
setup-relay-shut-out = Le serveur relais sur { $host } n’accepte pas les connexions depuis Tailscale. Ajoutez GASHO_ALLOW_NETS=lan,tailscale à ~/.config/gasho/hub.env sur cette machine, puis redémarrez gasho-hub.
setup-relay-another = { $server } n’est pas le serveur relais choisi. Vérifiez l’adresse.
setup-daemon-left = Impossible de dissocier Daemon sur { $machine }. Arrêtez-y Daemon dans un terminal.
setup-open = Ouvrir Gasho
setup-quick-title-mac = Gasho sur ce Mac
setup-quick-title-pc = Gasho sur ce PC
setup-quick-installing-mac = Installation sur ce Mac
setup-quick-installing-pc = Installation sur ce PC
setup-quick-agent = Installer un agent
setup-quick-failed = { $count ->
    [one] Échec de l’installation de { $count } élément
    [many] Échec de l’installation de { $count } d’éléments
   *[other] Échec de l’installation de { $count } éléments
}

## The terms agreed to before a product is installed

setup-terms-title = Installer { $product }
setup-terms-note = En l’installant, vous acceptez les conditions ci-dessous.
setup-terms-on = Installer sur : { $machines }
setup-terms-use = Conditions d’utilisation
setup-terms-commercial = Conditions commerciales
setup-terms-consumer = Conditions pour les consommateurs
setup-terms-open = Ouvrir « { $terms } » ({ $maker })
setup-agree = Accepter et installer

## Logging in, and Git

setup-login-title = Se connecter à { $product } sur { $machine }
setup-quick-login = Se connecter à { $product }
setup-login-next = Vous vous connecterez ensuite sur { $machines }.
setup-git-title = Configurer Git
setup-git-note = Ce nom et cette adresse e-mail sont enregistrés dans vos commits.
setup-git-on = Machines : { $machines }
setup-git-name = Nom
setup-git-email = Adresse e-mail
setup-git-required = Saisissez un nom et une adresse e-mail.
setup-git-email-invalid = Vérifiez le format de l’adresse e-mail.

## The server the person has already

setup-hub-title = Se connecter à un serveur relais
setup-hub-address = Adresse du serveur relais
setup-hub-required = Saisissez l’adresse du serveur relais.
setup-hub-invalid = Vérifiez le format de l’adresse.
