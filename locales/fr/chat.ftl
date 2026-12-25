# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Nouvelle discussion
chat-today = Aujourd’hui
chat-yesterday = Hier
chat-earlier = Plus ancien
chat-none = Aucune discussion pour le moment.
chat-problem-of = { $name } : { $problem }

## In place of a chat

chat-unavailable = L’écran intégré de Just Chat n’est pas disponible.
chat-connecting = En attente de la connexion au serveur Gasho…
chat-missing = Cette discussion est introuvable. Elle a été supprimée, ou son serveur d’exécution est hors ligne.

## The first screen of a new chat

chat-start-with = Discuter avec { $agent }
chat-starting = Démarrage…
chat-runs-on = S’exécute sur { $server } ·{ " " }
chat-change-server = Changer dans les paramètres

## The chat open

chat-saving-name = Enregistrement…
chat-rename-tip = Renommer
chat-delete-ends = La session se terminera aussi.
chat-offline = { $server } est hors ligne. Vous pourrez reprendre où vous en étiez dès sa reconnexion.
chat-not-started = La session de cette discussion n’a pas encore démarré.
chat-start = Démarrer
chat-not-reopened = Impossible de rouvrir la conversation de cette discussion.
chat-open-again = Réessayer
chat-start-another = Commencer une nouvelle discussion
chat-waiting-session = En attente de la session…
chat-reopening = Réouverture de la conversation…
chat-keep-session = Enregistrer la session dans la liste

## Why no chat can be started

chat-server-outdated = Sur { $server }, gasho-daemon ne peut pas démarrer de discussions. Mettez gasho-daemon à jour.
chat-server-part-stopped = Just Chat n’est pas en cours d’exécution sur { $server }.
chat-open-plugins = Ouvrir Plugins
chat-server-cannot = Impossible de démarrer des discussions sur ce serveur d’exécution.
chat-no-server = Aucun serveur d’exécution ne peut démarrer de discussion. Passez à un gasho-daemon qui prend en charge les discussions.
chat-daemon-cannot = Ce gasho-daemon ne peut pas démarrer de discussions.
chat-part-stopped = La partie daemon de Just Chat n’est pas en cours d’exécution.
chat-agent-outdated = Le gasho-daemon de ce serveur d’exécution ne peut pas démarrer cet agent.
chat-agent-not-installed = Il n’est pas installé sur ce serveur d’exécution.
chat-agent-logged-out = Vous devez vous connecter.
chat-agent-cannot = Il ne peut pas être démarré sur ce serveur d’exécution.
chat-agent-no-chats = Le gasho-daemon de ce serveur d’exécution ne prend pas en charge les discussions avec cet agent.

## What went wrong

chat-unknown-reason = La raison est inconnue.
chat-no-session-id = Aucun ID de session n’a été renvoyé.
chat-session-missing = La session reprise est introuvable.
chat-session-ended = La session de la discussion est terminée.
chat-session-not-ended = Impossible de terminer la session : { $error }
chat-session-not-kept = Impossible d’enregistrer la session dans la liste des discussions : { $error }
chat-launched-not-kept = La session a démarré, mais n’a pas pu être enregistrée dans la liste des discussions : { $error }
chat-resumed-not-kept = La conversation a repris, mais n’a pas pu être enregistrée dans la liste des discussions : { $error }
chat-setting-not-kept = Échec de l’enregistrement : { $why }
chat-value-not-saved = Impossible d’enregistrer la valeur.
chat-answer-unread = Impossible de lire la réponse de Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Créer une discussion
chat-log-attach = Enregistrer la session d’une discussion
chat-log-rename = Renommer une discussion
chat-log-delete = Supprimer une discussion

## Just Chat's settings

chat-settings-server = Serveur d’exécution
chat-settings-server-note = Les nouvelles discussions démarrent sur ce serveur d’exécution. Les discussions existantes continuent sur celui où elles ont été créées.
chat-settings-offline = { $server } (hors ligne)
