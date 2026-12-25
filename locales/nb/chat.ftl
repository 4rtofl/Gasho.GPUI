# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Ny chat
chat-today = I dag
chat-yesterday = I går
chat-earlier = Tidligere
chat-none = Ingen chatter ennå.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Den innebygde siden for Just Chat er ikke tilgjengelig.
chat-connecting = Venter på tilkobling til Gasho-serveren …
chat-missing = Fant ikke denne chatten. Den er slettet, eller arbeidsserveren er frakoblet.

## The first screen of a new chat

chat-start-with = Chat med { $agent }
chat-starting = Starter …
chat-runs-on = Kjører på { $server } ·{ " " }
chat-change-server = Endre i Innstillinger

## The chat open

chat-saving-name = Lagrer …
chat-rename-tip = Endre navn
chat-delete-ends = Dette avslutter også økten.
chat-offline = { $server } er frakoblet. Du kan fortsette der du slapp når serveren er tilbake.
chat-not-started = Økten for denne chatten er ikke startet ennå.
chat-start = Start
chat-not-reopened = Kunne ikke åpne samtalen i denne chatten på nytt.
chat-open-again = Prøv igjen
chat-start-another = Start en ny chat
chat-waiting-session = Venter på økten …
chat-reopening = Åpner samtalen på nytt …
chat-keep-session = Lagre økten på listen

## Why no chat can be started

chat-server-outdated = gasho-daemon på { $server } kan ikke starte chatter. Oppdater gasho-daemon.
chat-server-part-stopped = Just Chat kjører ikke på { $server }.
chat-open-plugins = Åpne Pluginer
chat-server-cannot = Chatter kan ikke startes på denne arbeidsserveren.
chat-no-server = Ingen arbeidsserver kan starte en chat. Oppdater til en gasho-daemon som støtter chatter.
chat-daemon-cannot = Denne gasho-daemon kan ikke starte chatter.
chat-part-stopped = Daemon-delen av Just Chat kjører ikke.
chat-agent-outdated = gasho-daemon på denne arbeidsserveren kan ikke starte denne agenten.
chat-agent-not-installed = Ikke installert på denne arbeidsserveren.
chat-agent-logged-out = Du må logge inn.
chat-agent-cannot = Kan ikke startes på denne arbeidsserveren.
chat-agent-no-chats = gasho-daemon på denne arbeidsserveren støtter ikke chatter med denne agenten.

## What went wrong

chat-unknown-reason = Årsaken er ukjent.
chat-no-session-id = Ingen økt-ID ble returnert.
chat-session-missing = Fant ikke den gjenopptatte økten.
chat-session-ended = Økten for chatten er avsluttet.
chat-session-not-ended = Kunne ikke avslutte økten: { $error }
chat-session-not-kept = Kunne ikke lagre økten på listen over chatter: { $error }
chat-launched-not-kept = Økten er startet, men den kunne ikke lagres på listen over chatter: { $error }
chat-resumed-not-kept = Samtalen er gjenopptatt, men den kunne ikke lagres på listen over chatter: { $error }
chat-setting-not-kept = Kunne ikke lagre: { $why }
chat-value-not-saved = Verdien kunne ikke lagres.
chat-answer-unread = Kunne ikke lese svaret fra Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Opprett en chat
chat-log-attach = Lagre økten for en chat
chat-log-rename = Endre navn på en chat
chat-log-delete = Slett en chat

## Just Chat's settings

chat-settings-server = Arbeidsserver
chat-settings-server-note = Nye chatter starter på denne arbeidsserveren. Eksisterende chatter fortsetter å kjøre på arbeidsserveren de ble opprettet på.
chat-settings-offline = { $server } (frakoblet)
