# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Ny chatt
chat-today = I dag
chat-yesterday = I går
chat-earlier = Tidigare
chat-none = Inga chattar än.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Just Chats inbyggda sida är inte tillgänglig.
chat-connecting = Väntar på anslutning till Gasho-servern…
chat-missing = Chatten hittades inte. Den har raderats, eller så är dess arbetsserver offline.

## The first screen of a new chat

chat-start-with = Chatta med { $agent }
chat-starting = Startar…
chat-runs-on = Körs på { $server } ·{ " " }
chat-change-server = Ändra i Inställningar

## The chat open

chat-saving-name = Sparar…
chat-rename-tip = Byt namn
chat-delete-ends = Sessionen avslutas också.
chat-offline = { $server } är offline. Du kan fortsätta där du slutade när den är ansluten igen.
chat-not-started = Chattens session har inte startat än.
chat-start = Starta
chat-not-reopened = Kunde inte öppna chattens konversation igen.
chat-open-again = Försök igen
chat-start-another = Starta en ny chatt
chat-waiting-session = Väntar på sessionen…
chat-reopening = Öppnar konversationen igen…
chat-keep-session = Spara sessionen i listan

## Why no chat can be started

chat-server-outdated = gasho-daemon på { $server } kan inte starta chattar. Uppdatera gasho-daemon.
chat-server-part-stopped = Just Chat körs inte på { $server }.
chat-open-plugins = Öppna Tillägg
chat-server-cannot = Det går inte att starta chattar på den här arbetsservern.
chat-no-server = Ingen arbetsserver kan starta en chatt. Uppdatera till en version av gasho-daemon som har stöd för chattar.
chat-daemon-cannot = Den här versionen av gasho-daemon kan inte starta chattar.
chat-part-stopped = Just Chats daemon-del körs inte.
chat-agent-outdated = gasho-daemon på den här arbetsservern kan inte starta den här agenten.
chat-agent-not-installed = Inte installerad på den här arbetsservern.
chat-agent-logged-out = Du behöver logga in.
chat-agent-cannot = Kan inte startas på den här arbetsservern.
chat-agent-no-chats = gasho-daemon på den här arbetsservern har inte stöd för chattar med den här agenten.

## What went wrong

chat-unknown-reason = Orsaken är okänd.
chat-no-session-id = Inget sessions-ID returnerades.
chat-session-missing = Den återupptagna sessionen hittades inte.
chat-session-ended = Chattens session har avslutats.
chat-session-not-ended = Kunde inte avsluta sessionen: { $error }
chat-session-not-kept = Kunde inte spara sessionen i chattlistan: { $error }
chat-launched-not-kept = Sessionen har startats, men den kunde inte sparas i chattlistan: { $error }
chat-resumed-not-kept = Konversationen har återupptagits, men den kunde inte sparas i chattlistan: { $error }
chat-setting-not-kept = Kunde inte spara: { $why }
chat-value-not-saved = Värdet kunde inte sparas.
chat-answer-unread = Kunde inte läsa svaret från Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Skapa en chatt
chat-log-attach = Spara en chatts session
chat-log-rename = Byt namn på en chatt
chat-log-delete = Radera en chatt

## Just Chat's settings

chat-settings-server = Arbetsserver
chat-settings-server-note = Nya chattar startas på den här arbetsservern. Befintliga chattar fortsätter att köras på arbetsservern där de skapades.
chat-settings-offline = { $server } (offline)
