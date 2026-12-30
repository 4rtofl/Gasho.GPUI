# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Nieuwe chat
chat-today = Vandaag
chat-yesterday = Gisteren
chat-earlier = Eerder
chat-none = Nog geen chats.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Het ingebouwde scherm van Just Chat is niet beschikbaar.
chat-connecting = Wachten op verbinding met de Gasho-server…
chat-missing = Deze chat is niet te vinden. De chat is verwijderd of de werkserver ervan is offline.

## The first screen of a new chat

chat-start-with = Chatten met { $agent }
chat-starting = Starten…
chat-runs-on = Draait op { $server } ·{ " " }
chat-change-server = Wijzigen in Instellingen

## The chat open

chat-saving-name = Opslaan…
chat-rename-tip = Naam wijzigen
chat-delete-ends = Dit beëindigt ook de sessie.
chat-offline = { $server } is offline. Zodra de verbinding er weer is, kun je verdergaan waar je was gebleven.
chat-not-started = De sessie van deze chat is nog niet gestart.
chat-start = Starten
chat-not-reopened = Kon het gesprek van deze chat niet heropenen.
chat-open-again = Opnieuw proberen
chat-start-another = Nieuwe chat starten
chat-waiting-session = Wachten op de sessie…
chat-reopening = Het gesprek wordt heropend…
chat-keep-session = Sessie in de lijst opslaan

## Why no chat can be started

chat-server-outdated = gasho-daemon op { $server } kan geen chats starten. Werk gasho-daemon bij.
chat-server-part-stopped = Just Chat draait niet op { $server }.
chat-open-plugins = Plug-ins openen
chat-server-cannot = Op deze werkserver kunnen geen chats worden gestart.
chat-no-server = Geen enkele werkserver kan een chat starten. Werk bij naar een gasho-daemon die chats ondersteunt.
chat-daemon-cannot = Deze gasho-daemon kan geen chats starten.
chat-part-stopped = Het daemon-onderdeel van Just Chat draait niet.
chat-agent-outdated = De gasho-daemon van deze werkserver kan deze agent niet starten.
chat-agent-not-installed = Niet geïnstalleerd op deze werkserver.
chat-agent-logged-out = Je moet inloggen.
chat-agent-cannot = Kan niet worden gestart op deze werkserver.
chat-agent-no-chats = De gasho-daemon van deze werkserver ondersteunt geen chats met deze agent.

## What went wrong

chat-unknown-reason = De reden is onbekend.
chat-no-session-id = Er kwam geen sessie-ID terug.
chat-session-missing = De hervatte sessie is niet te vinden.
chat-session-ended = De sessie van de chat is beëindigd.
chat-session-not-ended = Kon de sessie niet beëindigen: { $error }
chat-session-not-kept = Kon de sessie niet in de lijst met chats opslaan: { $error }
chat-launched-not-kept = De sessie is gestart, maar kon niet in de lijst met chats worden opgeslagen: { $error }
chat-resumed-not-kept = Het gesprek is hervat, maar kon niet in de lijst met chats worden opgeslagen: { $error }
chat-setting-not-kept = Opslaan mislukt: { $why }
chat-value-not-saved = Kon de waarde niet opslaan.
chat-answer-unread = Kon het antwoord van Just Chat niet lezen. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Een chat maken
chat-log-attach = De sessie van een chat opslaan
chat-log-rename = De naam van een chat wijzigen
chat-log-delete = Een chat verwijderen

## Just Chat's settings

chat-settings-server = Werkserver
chat-settings-server-note = Nieuwe chats starten op deze werkserver. Bestaande chats blijven draaien op de werkserver waar ze zijn gemaakt.
chat-settings-offline = { $server } (offline)
