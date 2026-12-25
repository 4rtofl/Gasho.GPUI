# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = New chat
chat-today = Today
chat-yesterday = Yesterday
chat-earlier = Earlier
chat-none = No chats yet.
# { $name }: a working server or an agent. { $problem }: a sentence.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Just Chat’s built-in screen isn’t available.
chat-connecting = Waiting to connect to the Gasho server…
chat-missing = This chat can’t be found. It was deleted, or its working server is offline.

## The first screen of a new chat

# { $agent }: such as Claude or GPT.
chat-start-with = Chat with { $agent }
chat-starting = Starting…
# { $server }: a working server's name. A link follows on the line: chat-change-server.
chat-runs-on = Runs on { $server } ·{ " " }
chat-change-server = Change in Settings

## The chat open

chat-saving-name = Saving…
chat-rename-tip = Rename
chat-delete-ends = This also ends the session.
# { $server }: a working server's name.
chat-offline = { $server } is offline. You can pick up where you left off once it’s back.
chat-not-started = This chat’s session hasn’t started yet.
chat-start = Start
chat-not-reopened = Couldn’t reopen this chat’s conversation.
chat-open-again = Try again
chat-start-another = Start a new chat
chat-waiting-session = Waiting for the session…
chat-reopening = Reopening the conversation…
# Tries again to keep the session with its chat in the list.
chat-keep-session = Save the session to the list

## Why no chat can be started

# { $server }: a working server's name.
chat-server-outdated = gasho-daemon on { $server } can’t start chats. Update gasho-daemon.
chat-server-part-stopped = Just Chat isn’t running on { $server }.
# The button beside it, in the band over the page.
chat-open-plugins = Open Plugins
chat-server-cannot = Chats can’t be started on this working server.
chat-no-server = No working server can start a chat. Update to a gasho-daemon that supports chats.
chat-daemon-cannot = This gasho-daemon can’t start chats.
chat-part-stopped = Just Chat’s daemon part isn’t running.
# After an agent's name (chat-problem-of).
chat-agent-outdated = This working server’s gasho-daemon can’t start this agent.
chat-agent-not-installed = It isn’t installed on this working server.
chat-agent-logged-out = You need to log in.
chat-agent-cannot = It can’t be started on this working server.
chat-agent-no-chats = This working server’s gasho-daemon doesn’t support chats with this agent.

## What went wrong

chat-unknown-reason = The reason is unknown.
chat-no-session-id = No session ID came back.
chat-session-missing = The resumed session can’t be found.
chat-session-ended = The chat’s session has ended.
chat-session-not-ended = Couldn’t end the session: { $error }
chat-session-not-kept = Couldn’t save the session to the list of chats: { $error }
chat-launched-not-kept = The session started, but it couldn’t be saved to the list of chats: { $error }
chat-resumed-not-kept = The conversation resumed, but it couldn’t be saved to the list of chats: { $error }
# A setting of Just Chat. { $why } may be chat-value-not-saved.
chat-setting-not-kept = Couldn’t save it: { $why }
chat-value-not-saved = The value couldn’t be saved.
chat-answer-unread = Couldn’t read Just Chat’s response. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Create a chat
chat-log-attach = Save a chat’s session
chat-log-rename = Rename a chat
chat-log-delete = Delete a chat

## Just Chat's settings

chat-settings-server = Working server
chat-settings-server-note = New chats start on this working server. Existing chats keep running on the working server they were made on.
# { $server }: a working server's name.
chat-settings-offline = { $server } (offline)
