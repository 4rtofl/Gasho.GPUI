# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Novo chat
chat-today = Hoje
chat-yesterday = Ontem
chat-earlier = Anteriores
chat-none = Ainda não há chats.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = O ecrã integrado do Just Chat não está disponível.
chat-connecting = À espera da ligação ao servidor Gasho…
chat-missing = Não foi possível encontrar este chat. Foi eliminado, ou o respetivo servidor de trabalho está offline.

## The first screen of a new chat

chat-start-with = Conversar com o { $agent }
chat-starting = A iniciar…
chat-runs-on = Corre em { $server } ·{ " " }
chat-change-server = Alterar nas Definições

## The chat open

chat-saving-name = A guardar…
chat-rename-tip = Mudar o nome
chat-delete-ends = Termina também a sessão do chat.
chat-offline = { $server } está offline. Quando voltar a estar ligado, pode continuar onde ficou.
chat-not-started = A sessão deste chat ainda não começou.
chat-start = Iniciar
chat-not-reopened = Não foi possível reabrir a conversa deste chat.
chat-open-again = Tentar novamente
chat-start-another = Iniciar um novo chat
chat-waiting-session = À espera da sessão…
chat-reopening = A reabrir a conversa…
chat-keep-session = Guardar a sessão na lista

## Why no chat can be started

chat-server-outdated = O gasho-daemon em { $server } não consegue iniciar chats. Atualize o gasho-daemon.
chat-server-part-stopped = O Just Chat não está em execução em { $server }.
chat-open-plugins = Abrir Plugins
chat-server-cannot = Não é possível iniciar chats neste servidor de trabalho.
chat-no-server = Nenhum servidor de trabalho consegue iniciar um chat. Atualize para um gasho-daemon que suporte chats.
chat-daemon-cannot = Este gasho-daemon não consegue iniciar chats.
chat-part-stopped = O componente do Just Chat no daemon não está em execução.
chat-agent-outdated = O gasho-daemon deste servidor de trabalho não consegue iniciar este agente.
chat-agent-not-installed = Não está instalado neste servidor de trabalho.
chat-agent-logged-out = É preciso fazer login.
chat-agent-cannot = Não pode ser iniciado neste servidor de trabalho.
chat-agent-no-chats = O gasho-daemon deste servidor de trabalho não suporta chats com este agente.

## What went wrong

chat-unknown-reason = O motivo é desconhecido.
chat-no-session-id = Não foi devolvido nenhum ID de sessão.
chat-session-missing = Não foi possível encontrar a sessão retomada.
chat-session-ended = A sessão do chat terminou.
chat-session-not-ended = Não foi possível terminar a sessão: { $error }
chat-session-not-kept = Não foi possível guardar a sessão na lista de chats: { $error }
chat-launched-not-kept = A nova sessão foi iniciada, mas não foi possível guardá-la na lista de chats: { $error }
chat-resumed-not-kept = A conversa foi retomada, mas não foi possível guardá-la na lista de chats: { $error }
chat-setting-not-kept = Não foi possível guardar: { $why }
chat-value-not-saved = Não foi possível guardar o valor.
chat-answer-unread = Não foi possível ler a resposta do Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Criar um chat
chat-log-attach = Guardar a sessão de um chat
chat-log-rename = Mudar o nome de um chat
chat-log-delete = Eliminar um chat

## Just Chat's settings

chat-settings-server = Servidor de trabalho
chat-settings-server-note = Os novos chats são iniciados neste servidor de trabalho. Os chats existentes continuam no servidor de trabalho em que foram criados.
chat-settings-offline = { $server } (offline)
