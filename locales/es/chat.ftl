# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Nuevo chat
chat-today = Hoy
chat-yesterday = Ayer
chat-earlier = Anteriores
chat-none = Aún no hay chats.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = La pantalla integrada de Just Chat no está disponible.
chat-connecting = Esperando la conexión con el servidor de Gasho…
chat-missing = No se encuentra este chat. Se eliminó o su servidor de trabajo está sin conexión.

## The first screen of a new chat

chat-start-with = Chatear con { $agent }
chat-starting = Iniciando…
chat-runs-on = Se ejecuta en { $server } ·{ " " }
chat-change-server = Cambiar en Ajustes

## The chat open

chat-saving-name = Guardando…
chat-rename-tip = Cambiar nombre
chat-delete-ends = También finaliza la sesión.
chat-offline = { $server } está sin conexión. Cuando vuelva, podrás seguir donde lo dejaste.
chat-not-started = La sesión de este chat aún no está en marcha.
chat-start = Iniciar
chat-not-reopened = No se pudo reabrir la conversación de este chat.
chat-open-again = Reintentar
chat-start-another = Iniciar un nuevo chat
chat-waiting-session = Esperando la sesión…
chat-reopening = Reabriendo la conversación…
chat-keep-session = Guardar la sesión en la lista

## Why no chat can be started

chat-server-outdated = El gasho-daemon de { $server } no puede iniciar chats. Actualiza gasho-daemon.
chat-server-part-stopped = Just Chat no está en marcha en { $server }.
chat-open-plugins = Abrir Plugins
chat-server-cannot = No se pueden iniciar chats en este servidor de trabajo.
chat-no-server = Ningún servidor de trabajo puede iniciar un chat. Actualiza a un gasho-daemon compatible con chats.
chat-daemon-cannot = Este gasho-daemon no puede iniciar chats.
chat-part-stopped = El componente de Just Chat para el daemon no está en marcha.
chat-agent-outdated = El gasho-daemon de este servidor de trabajo no puede iniciar este agente.
chat-agent-not-installed = No está instalado en este servidor de trabajo.
chat-agent-logged-out = Tienes que iniciar sesión.
chat-agent-cannot = No se puede iniciar en este servidor de trabajo.
chat-agent-no-chats = El gasho-daemon de este servidor de trabajo no admite chats con este agente.

## What went wrong

chat-unknown-reason = Se desconoce el motivo.
chat-no-session-id = No se recibió el ID de la sesión.
chat-session-missing = No se encuentra la sesión reanudada.
chat-session-ended = La sesión del chat ha finalizado.
chat-session-not-ended = No se pudo finalizar la sesión: { $error }
chat-session-not-kept = No se pudo guardar la sesión en la lista de chats: { $error }
chat-launched-not-kept = La sesión se creó, pero no se pudo guardar en la lista de chats: { $error }
chat-resumed-not-kept = La conversación se reanudó, pero no se pudo guardar en la lista de chats: { $error }
chat-setting-not-kept = No se pudo guardar: { $why }
chat-value-not-saved = No se pudo guardar el valor.
chat-answer-unread = No se pudo leer la respuesta de Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Crear un chat
chat-log-attach = Guardar la sesión de un chat
chat-log-rename = Cambiar el nombre de un chat
chat-log-delete = Eliminar un chat

## Just Chat's settings

chat-settings-server = Servidor de trabajo
chat-settings-server-note = Los chats nuevos se inician en este servidor de trabajo. Los existentes siguen ejecutándose en el servidor de trabajo donde se crearon.
chat-settings-offline = { $server } (sin conexión)
