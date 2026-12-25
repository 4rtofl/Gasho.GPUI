# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Novo chat
chat-today = Hoje
chat-yesterday = Ontem
chat-earlier = Mais antigos
chat-none = Nenhum chat ainda.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = A tela integrada do Just Chat não está disponível.
chat-connecting = Aguardando a conexão com o servidor Gasho…
chat-missing = Não foi possível encontrar este chat. Ele foi excluído, ou o servidor de trabalho dele está offline.

## The first screen of a new chat

chat-start-with = Conversar com o { $agent }
chat-starting = Iniciando…
chat-runs-on = Roda em { $server } ·{ " " }
chat-change-server = Alterar nas Configurações

## The chat open

chat-saving-name = Salvando…
chat-rename-tip = Renomear
chat-delete-ends = Isso também encerra a sessão.
chat-offline = { $server } está offline. Quando a conexão voltar, você poderá continuar de onde parou.
chat-not-started = A sessão deste chat ainda não foi iniciada.
chat-start = Iniciar
chat-not-reopened = Não foi possível reabrir a conversa deste chat.
chat-open-again = Tentar de novo
chat-start-another = Iniciar um novo chat
chat-waiting-session = Aguardando a sessão…
chat-reopening = Reabrindo a conversa…
chat-keep-session = Salvar a sessão na lista

## Why no chat can be started

chat-server-outdated = O gasho-daemon em { $server } não consegue iniciar chats. Atualize o gasho-daemon.
chat-server-part-stopped = O Just Chat não está em execução em { $server }.
chat-open-plugins = Abrir Plugins
chat-server-cannot = Não é possível iniciar chats neste servidor de trabalho.
chat-no-server = Nenhum servidor de trabalho consegue iniciar um chat. Atualize para um gasho-daemon compatível com chats.
chat-daemon-cannot = Este gasho-daemon não consegue iniciar chats.
chat-part-stopped = A parte do Just Chat no daemon não está em execução.
chat-agent-outdated = O gasho-daemon deste servidor de trabalho não consegue iniciar este agente.
chat-agent-not-installed = Não está instalado neste servidor de trabalho.
chat-agent-logged-out = É preciso fazer login.
chat-agent-cannot = Não é possível iniciá-lo neste servidor de trabalho.
chat-agent-no-chats = O gasho-daemon deste servidor de trabalho não oferece suporte a chats com este agente.

## What went wrong

chat-unknown-reason = O motivo é desconhecido.
chat-no-session-id = Nenhum ID de sessão foi retornado.
chat-session-missing = Não foi possível encontrar a sessão retomada.
chat-session-ended = A sessão do chat foi encerrada.
chat-session-not-ended = Não foi possível encerrar a sessão: { $error }
chat-session-not-kept = Não foi possível salvar a sessão na lista de chats: { $error }
chat-launched-not-kept = A sessão foi iniciada, mas não foi possível salvá-la na lista de chats: { $error }
chat-resumed-not-kept = A conversa foi retomada, mas não foi possível salvá-la na lista de chats: { $error }
chat-setting-not-kept = Não foi possível salvar: { $why }
chat-value-not-saved = Não foi possível salvar o valor.
chat-answer-unread = Não foi possível ler a resposta do Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Criar um chat
chat-log-attach = Salvar a sessão de um chat
chat-log-rename = Renomear um chat
chat-log-delete = Excluir um chat

## Just Chat's settings

chat-settings-server = Servidor de trabalho
chat-settings-server-note = Os novos chats são iniciados neste servidor de trabalho. Os chats existentes continuam rodando no servidor de trabalho em que foram criados.
chat-settings-offline = { $server } (offline)
