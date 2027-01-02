# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Paramètres
settings-none-found = Aucun paramètre correspondant.
settings-agents-heading = Valeurs par défaut des nouvelles sessions
settings-agents = Agents

## 一般

settings-general = Général
settings-general-value-on = Envoi avec Ctrl+Enter : activé
settings-general-value-off = Envoi avec Ctrl+Enter : désactivé
settings-general-words = envoyer avec Ctrl+Enter nouvelle ligne saut de ligne retour Entrée

settings-ctrl-enter-send = Envoyer avec Ctrl+Enter
settings-ctrl-enter-send-description = Si l’option est activée, Enter va à la ligne dans la zone de saisie et Ctrl+Enter (⌘+Enter sur macOS) envoie. Sinon, Enter envoie et Shift+Enter va à la ligne. Ce paramètre ne concerne que cet appareil.
settings-ctrl-enter-send-not-saved = Impossible d’enregistrer le mode d’envoi des messages. { $error }

## 表示

settings-display = Affichage
settings-display-value = Texte des conversations : { $size } px
settings-display-words = conversation texte taille police exemple réinitialiser par défaut

settings-theme = Thème
settings-theme-description = Les couleurs de tout l’écran. Tant que vous n’avez pas choisi de thème, ce sont celles du plugin de thème que vous avez activé. Ce paramètre ne concerne que cet appareil.
settings-theme-gasho = Gasho (par défaut)
settings-theme-light = Clair
settings-theme-not-saved = Impossible d’enregistrer le thème. { $error }
settings-theme-plugin-note = Vous pouvez choisir un thème dans les paramètres, sous « Affichage ».
settings-theme-words = thème couleurs palette de couleurs

settings-island-header = Afficher l’en-tête sous forme de Dynamic Island
settings-island-header-description = L’en-tête de l’écran de la session flotte au-dessus de la conversation sous forme de Dynamic Island. Il est replié d’ordinaire et s’ouvre quand vous placez le pointeur dessus. Ce paramètre ne concerne que cet appareil.
settings-island-header-not-saved = Impossible d’enregistrer le paramètre de l’en-tête. { $error }

settings-text-size = Taille du texte des conversations
settings-text-size-description = Le texte de la conversation sur l’écran de la session. La zone de saisie ne change pas. Ce paramètre ne concerne que cet appareil.
settings-text-size-description-plugins = Le texte de la conversation sur l’écran de la session et celui que vous lisez sur les écrans des plugins. La zone de saisie et les boutons ne changent pas. Ce paramètre ne concerne que cet appareil.
settings-text-size-standard = { " " }(par défaut)
settings-text-size-reset = Réinitialiser
settings-text-size-smaller = Plus petit
settings-text-size-larger = Plus grand
settings-text-size-sample = Exemple
settings-text-size-not-saved = Impossible d’enregistrer la taille du texte. { $error }

settings-sample-request = Le bouton de connexion ne réagit pas toujours au clic. Trouve la cause et corrige-la
settings-sample-cause = Le problème venait de la condition qui désactive le bouton. Une adresse e-mail avec des **espaces** avant ou après était jugée non valide.
settings-sample-trimmed = Les espaces avant et après l’adresse sont maintenant supprimés avant la vérification
settings-sample-tested = Ajout d’un test de `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = À propos : { $title }

## 通知

settings-notifications = Notifications
settings-notifications-on = { $count ->
    [one] Activées · { $count } type
   *[other] Activées · { $count } types
}
settings-notifications-off = Désactivées
settings-notifications-words = cloche notifications bureau notifier sur cet appareil notifications sur l’accueil terminé réponse attendue prêt pour un prompt erreur

settings-notify = Notifier sur cet appareil
settings-notify-description = Tant que Gasho est ouvert, les notifications du système n’affichent que le nom de la session et le type de notification, jamais le contenu de la conversation. Cet appareil ne reçoit rien quand Gasho est au premier plan. Ce paramètre ne concerne que cet appareil.
settings-notify-choose = Activez cette option pour choisir les types de notifications.
settings-notify-not-saved = Impossible d’enregistrer les paramètres de notification. { $error }
settings-notify-not-shown = Impossible d’afficher une notification sur cet appareil : { $why }

settings-home-notify = Notifications sur l’accueil
settings-home-notify-description = Les types affichés dans la liste de l’accueil, dans le nombre à côté de « Accueil » et sur les cloches de la barre latérale et des onglets. Les notifications des types désactivés sont quand même conservées. « Notifier sur cet appareil » détermine celles qui arrivent sur cet appareil. Commun à tous les appareils.

settings-notify-done = Terminé
settings-notify-done-note = Quand l’agent a fini sa réponse
settings-notify-permission = Réponse attendue
settings-notify-permission-note = Quand une demande d’autorisation, une question ou un plan attend votre réponse
settings-notify-idle = Prêt pour un prompt
settings-notify-idle-note = Quand rien n’est saisi pendant un moment après une réponse
settings-notify-error = Erreur
settings-notify-error-note = Quand une session s’arrête sur une erreur

## The agents' defaults

settings-agent-default = Par défaut ({ $agent })
settings-no-effort = Sans Effort
settings-claude-words = agent par défaut modèle par défaut Effort par défaut Opus Fable Sonnet Haiku
settings-agent-words = agent par défaut modèle Effort
settings-qwen-words = agent par défaut modèle Effort sans réflexion
settings-defaults-words = agent par défaut modèle Effort prix

settings-default-agent = Utiliser cet agent par défaut
settings-default-agent-claude = « + » démarre Claude Code. Cette option se désactive quand vous choisissez un autre agent par défaut. Commun à tous les appareils.
settings-default-agent-other = « + » démarre { $agent }, ou Claude Code sur un serveur d’exécution où { $agent } n’est pas utilisable. Désactivez cette option pour revenir à Claude Code. Commun à tous les appareils.
settings-defaults-agent = Agent par défaut
settings-defaults-agent-description = L’agent que « + » démarre. Sur un serveur d’exécution où l’agent choisi n’est pas utilisable, « + » démarre Claude Code. Commun à tous les appareils.
settings-defaults-claude-description = Le modèle et l’Effort des nouvelles sessions Claude Code, qu’elles soient démarrées depuis l’écran, un plugin ou gasho-daemon session launch. Si le modèle ne propose pas l’Effort, la session démarre avec le plus proche parmi ceux du modèle. Une fois une session démarrée, vous pouvez changer les deux dans la zone de saisie, pour cette session uniquement. Non utilisés quand vous rouvrez une session ou en créez un fork. Commun à tous les appareils.
settings-defaults-pick-model = Choisir un modèle
settings-defaults-models = Modèles { $agent }
settings-defaults-price = Entrée { $input } $ · Sortie { $output } $
settings-defaults-model-missing = { $model } : { $why }.

settings-claude-model-description = Le modèle des nouvelles sessions Claude Code, qu’elles soient démarrées depuis l’écran, un plugin ou gasho-daemon session launch. Une fois une session démarrée, vous pouvez changer son modèle dans la zone de saisie. Non utilisé quand vous rouvrez une session ou en créez un fork. Commun à tous les appareils.
settings-claude-effort-description = L’Effort des nouvelles sessions Claude Code. Si le modèle ne le propose pas, la session démarre avec le plus proche parmi ceux du modèle. Non utilisé quand vous rouvrez une session ou en créez un fork. Commun à tous les appareils.
settings-agent-model-description = Le modèle et l’Effort des nouvelles sessions { $agent }, qu’elles soient démarrées depuis l’écran, un plugin ou gasho-daemon session launch. Si { $agent } ne propose pas l’un des deux sur le serveur d’exécution, la session démarre sans lui et l’écran le signale. Non utilisés quand vous rouvrez une session ou en créez un fork. Commun à tous les appareils.
settings-agent-model-description-near = Le modèle et l’Effort des nouvelles sessions { $agent }, qu’elles soient démarrées depuis l’écran, un plugin ou gasho-daemon session launch. Si { $agent } ne propose pas le modèle sur le serveur d’exécution, la session démarre sans lui. Si le modèle ne propose pas l’Effort, le plus proche est utilisé. Dans les deux cas, l’écran le signale. Non utilisés quand vous rouvrez une session ou en créez un fork. Commun à tous les appareils.

settings-model-own = Selon les paramètres définis dans { $agent } sur le serveur d’exécution
settings-model-not-listed = Absent de la liste
settings-model-not-anywhere = Ne figure dans la liste d’aucun serveur d’exécution
settings-model-not-on-pro = Non disponible avec le forfait Pro
settings-more-models = Autres modèles
settings-no-fable-on-pro = Fable n’est pas utilisable sur un serveur d’exécution avec le forfait Pro. Même si Fable est le modèle par défaut, les sessions y démarrent avec le modèle par défaut de Claude Code.
settings-no-models-yet = Ouvrez une session { $agent } pour pouvoir choisir ici parmi ses modèles.

settings-claude-effort-own = Démarre selon les paramètres de Claude Code sur le serveur d’exécution (effortLevel).
settings-agent-effort-own = Démarre selon les paramètres définis dans { $agent }.
settings-model-without-effort = { $model } n’a pas de niveaux d’Effort.
settings-effort-none = Sans réflexion
settings-effort-none-note = Répond sans réfléchir
settings-effort-minimal-note = Répond presque sans réfléchir
settings-effort-ultra-note = Réfléchit le plus longtemps et répartit le travail automatiquement

settings-default-model-gone = Le modèle par défaut « { $model } » n’est proposé par { $agent } sur aucun serveur d’exécution. Les sessions démarrent avec le modèle par défaut propre à { $agent }.
settings-default-effort-without = { $model } n’a pas de niveaux d’Effort. Les sessions démarrent sans l’Effort par défaut « { $effort } ».
settings-default-effort-near = { $model } ne propose pas l’Effort par défaut « { $effort } ». Les sessions démarrent avec le plus proche.
settings-default-effort-not-on-model = L’Effort par défaut « { $effort } » n’est pas utilisable avec { $model }. Les sessions démarrent avec l’Effort par défaut propre à { $agent }.
settings-default-effort-not-on-any = L’Effort par défaut « { $effort } » n’est utilisable avec aucun modèle { $agent }. Les sessions démarrent avec l’Effort par défaut propre à { $agent }.

## サイドバー

settings-sidebar = Barre latérale
settings-sidebar-value-no-headings = Aucune section de worktrees
settings-sidebar-value-headings = { $count ->
    [one] { $count } section de worktrees
   *[other] { $count } sections de worktrees
}
settings-sidebar-value-items = { $count ->
    [one] { $count } élément · masqués : { $hidden }
   *[other] { $count } éléments · masqués : { $hidden }
}
settings-sidebar-words = sections de worktrees vos propres statuts éléments de la barre latérale réorganiser plus d’outils rétablir l’ordre d’origine

settings-item-look = Affichage des éléments de la barre latérale
settings-item-look-description = L’affichage des éléments en haut de la barre latérale, d’Accueil à Paramètres. Ce paramètre ne concerne que cet appareil.
settings-item-look-names = Avec les noms
settings-item-look-standard = (par défaut)
settings-item-look-tiles = Icônes uniquement
settings-item-look-not-saved = Impossible d’enregistrer l’affichage des éléments de la barre latérale. { $error }
settings-item-look-words = affichage des éléments de la barre latérale avec les noms icônes uniquement tuiles

settings-items = Éléments de la barre latérale
settings-items-description = Faites glisser ou utilisez ↑↓ pour réorganiser. Désactivez un élément ajouté par un plugin pour le masquer de la barre latérale ; il reste accessible depuis « Plus d’outils », au-dessus de « Paramètres ». Commun à tous les appareils.
settings-items-reset = Rétablir l’ordre d’origine
settings-items-drag = Faire glisser pour réorganiser
settings-items-show = Afficher { $item } dans la barre latérale
settings-items-of-gasho = Élément de Gasho
settings-items-of-plugin = Plugin { $plugin }
settings-items-of-plugin-hidden = Plugin { $plugin } · Dans « Plus d’outils »
settings-items-more = Plus d’outils
settings-items-more-holds = { $count ->
    [one] Contient { $count } élément masqué. Toujours au-dessus de « Paramètres »
   *[other] Contient { $count } éléments masqués. Toujours au-dessus de « Paramètres »
}
settings-items-more-empty = Affiché uniquement si des éléments sont masqués
settings-items-last = Toujours en dernier

settings-headings = Sections de worktrees
settings-headings-description = Les sections utilisées quand la barre latérale regroupe les worktrees par « Vos propres statuts ». Pour voir les sections dans cet ordre, ouvrez le menu ▤ de la liste des worktrees dans la barre latérale et regroupez par « Vos propres statuts ». Faites glisser un worktree sur une section pour l’y placer. Les worktrees que vous n’avez placés dans aucune section, et ceux dont la section a été supprimée, figurent sous « Autres », à la fin. Les sections et leurs worktrees sont communs à tous les appareils.
settings-headings-count = { $count ->
    [one] { $count } section
   *[other] { $count } sections
}
settings-headings-none = Aucune section pour le moment. Tous les worktrees figurent sous « Autres ».
settings-headings-add = Ajouter une section
settings-headings-delete = Supprimer
settings-headings-too-long = Le nom d’une section peut contenir jusqu’à { $max } caractères.
settings-move-up = Monter
settings-move-down = Descendre

## プラグイン

settings-plugins = Plugins
settings-plugins-words = paramètres des plugins
settings-orchestration-words = orchestrateur modèles pour chaque rôle candidats Effort ajouter un rôle à l’approche d’une limite utilisation points forts des modèles réinitialiser valeurs par défaut

## バージョン

settings-versions = Versions
settings-versions-words = versions gasho-hub gasho-daemon gasho-gpui API de plugins copier mettre à jour mise à jour
settings-versions-hub = Serveur Gasho (gasho-hub)
settings-versions-build = Build de l’application
settings-versions-plugin-api = API de plugins
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API de plugins { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Copier les versions
settings-versions-copied = Copié
settings-versions-update = Mettre à jour vers { $version }
settings-versions-newer = { $version } est disponible
settings-versions-open-updates = Ouvrir les mises à jour sur l’écran Appareils

## ログ

settings-logs = Journaux
settings-logs-words = log journal erreur avertissement exporter
settings-logs-source = Journal affiché
settings-logs-level = Niveau
settings-logs-level-all = Tous les niveaux
settings-logs-level-info = Infos et plus
settings-logs-level-warn = Avertissements et plus
settings-logs-level-error = Erreurs seulement
settings-logs-since = Premier jour
settings-logs-since-all = Depuis le début
settings-logs-since-day = Depuis : { $day }
settings-logs-until = Dernier jour
settings-logs-until-all = Jusqu’au plus récent
settings-logs-until-day = Jusqu’à : { $day }
settings-logs-search = Filtrer par mots
settings-logs-refresh = Actualiser
settings-logs-export = Exporter
settings-logs-offline = Impossible de lire le journal sans connexion.
settings-logs-outdated = Pour lire le journal, mettez à jour : { $programs }
settings-logs-off = Le journal est désactivé dans les réglages.
settings-logs-unreadable = Impossible de lire le journal.
settings-logs-no-answer = Aucune réponse n’est arrivée.
settings-logs-none = Aucune ligne ne correspond.
settings-logs-empty = Pas encore de journal.
settings-logs-end = Aucune entrée plus ancienne.
settings-logs-searched = Aucune ligne ne correspond jusqu’ici.
settings-logs-search-on = Continuer la recherche
settings-logs-skipped = Lignes illisibles : { $count }
settings-logs-saved = Enregistré : { $file }
settings-logs-not-saved = Échec de l’enregistrement : { $error }

## モニタ

settings-monitor = Moniteur
settings-monitor-words = matériel moniteur CPU GPU mémoire disque réseau charge utilisation
settings-monitor-every = Actualisé toutes les 2 secondes
settings-monitor-outdated = Mettez gasho-daemon et le serveur Gasho à jour pour voir ces valeurs.
settings-monitor-outdated-direct = Mettez gasho-daemon à jour pour voir ces valeurs.
settings-monitor-behind = L’actualisation est suspendue tant que la fenêtre est derrière une autre.
settings-monitor-stopped = L’actualisation s’est arrêtée.
settings-monitor-cores = { $count ->
    [one] { $count } cœur
   *[other] { $count } cœurs
}
settings-monitor-load = Charge { $load }
settings-monitor-disk = Disque
settings-monitor-network = Réseau
settings-monitor-read = Lecture { $speed }
settings-monitor-written = Écriture { $speed }
settings-monitor-received = Réception { $speed }
settings-monitor-sent = Envoi { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Maximum { $speed }
settings-monitor-graph = 5 dernières minutes : { $values }
settings-monitor-range = de { $low } à { $high }
settings-monitor-gpus-unreadable = Impossible de lire les valeurs du GPU
settings-monitor-no-gpu = Aucun GPU
settings-monitor-gpu-driver = Impossible de lire l’utilisation, car nvidia-smi n’est pas disponible
settings-monitor-gpu-permission = Impossible de lire l’utilisation sans autorisation
settings-monitor-gpu-unsupported = Impossible de lire l’utilisation de ce GPU
settings-monitor-unreadable = Lecture impossible
settings-monitor-disk-space-unreadable = Impossible de lire l’espace utilisé
settings-monitor-disk-speed-unreadable = Impossible de lire la vitesse de lecture et d’écriture

## Errors

settings-file-missing = Le fichier de paramètres est introuvable.
settings-not-saved = Échec de l’enregistrement : { $error }
settings-refused = Le serveur Gasho a refusé.
settings-no-answer = Aucune réponse reçue.
