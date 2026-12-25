# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Ny chat
chat-today = I dag
chat-yesterday = I går
chat-earlier = Tidligere
chat-none = Ingen chats endnu.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Just Chats indbyggede side er ikke tilgængelig.
chat-connecting = Venter på forbindelse til Gasho-serveren…
chat-missing = Chatten blev ikke fundet. Enten er den slettet, eller også er dens arbejdsserver offline.

## The first screen of a new chat

chat-start-with = Chat med { $agent }
chat-starting = Starter…
chat-runs-on = Kører på { $server } ·{ " " }
chat-change-server = Skift i Indstillinger

## The chat open

chat-saving-name = Gemmer…
chat-rename-tip = Omdøb
chat-delete-ends = Det afslutter også sessionen.
chat-offline = { $server } er offline. Du kan fortsætte, hvor du slap, når der er forbindelse igen.
chat-not-started = Chattens session er ikke startet endnu.
chat-start = Start
chat-not-reopened = Kunne ikke genåbne chattens samtale.
chat-open-again = Prøv igen
chat-start-another = Start en ny chat
chat-waiting-session = Venter på sessionen…
chat-reopening = Genåbner samtalen…
chat-keep-session = Gem sessionen på listen

## Why no chat can be started

chat-server-outdated = gasho-daemon på { $server } kan ikke starte chats. Opdater gasho-daemon.
chat-server-part-stopped = Just Chat kører ikke på { $server }.
chat-open-plugins = Åbn Plugins
chat-server-cannot = Chats kan ikke startes på denne arbejdsserver.
chat-no-server = Ingen arbejdsserver kan starte en chat. Opdater til en gasho-daemon, der understøtter chats.
chat-daemon-cannot = Denne gasho-daemon kan ikke starte chats.
chat-part-stopped = Just Chats daemon-del kører ikke.
chat-agent-outdated = gasho-daemon på denne arbejdsserver kan ikke starte denne agent.
chat-agent-not-installed = Den er ikke installeret på denne arbejdsserver.
chat-agent-logged-out = Du skal logge ind.
chat-agent-cannot = Den kan ikke startes på denne arbejdsserver.
chat-agent-no-chats = gasho-daemon på denne arbejdsserver understøtter ikke chats med denne agent.

## What went wrong

chat-unknown-reason = Årsagen er ukendt.
chat-no-session-id = Der kom intet sessions-id retur.
chat-session-missing = Den genoptagne session blev ikke fundet.
chat-session-ended = Chattens session er afsluttet.
chat-session-not-ended = Kunne ikke afslutte sessionen: { $error }
chat-session-not-kept = Kunne ikke gemme sessionen på listen over chats: { $error }
chat-launched-not-kept = Sessionen er startet, men kunne ikke gemmes på listen over chats: { $error }
chat-resumed-not-kept = Samtalen er genoptaget, men kunne ikke gemmes på listen over chats: { $error }
chat-setting-not-kept = Kunne ikke gemme: { $why }
chat-value-not-saved = Værdien blev ikke gemt.
chat-answer-unread = Kunne ikke læse svaret fra Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Opret en chat
chat-log-attach = Gem en chats session
chat-log-rename = Omdøb en chat
chat-log-delete = Slet en chat

## Just Chat's settings

chat-settings-server = Arbejdsserver
chat-settings-server-note = Nye chats starter på denne arbejdsserver. Eksisterende chats kører videre på den arbejdsserver, de blev oprettet på.
chat-settings-offline = { $server } (offline)
