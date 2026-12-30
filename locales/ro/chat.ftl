# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Chat nou
chat-today = Azi
chat-yesterday = Ieri
chat-earlier = Mai vechi
chat-none = Niciun chat deocamdată.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Ecranul încorporat Just Chat nu este disponibil.
chat-connecting = Se așteaptă conexiunea la serverul Gasho…
chat-missing = Acest chat nu a fost găsit. A fost șters sau serverul lui de lucru este offline.

## The first screen of a new chat

chat-start-with = Chat cu { $agent }
chat-starting = Se pornește…
chat-runs-on = Rulează pe { $server } ·{ " " }
chat-change-server = Modifică în Setări

## The chat open

chat-saving-name = Se salvează…
chat-rename-tip = Redenumește
chat-delete-ends = Se încheie și sesiunea.
chat-offline = { $server } este offline. Când revine, puteți continua de unde ați rămas.
chat-not-started = Sesiunea acestui chat nu a pornit încă.
chat-start = Pornește
chat-not-reopened = Nu s-a putut redeschide conversația acestui chat.
chat-open-again = Încearcă din nou
chat-start-another = Începe un chat nou
chat-waiting-session = Se așteaptă sesiunea…
chat-reopening = Se redeschide conversația…
chat-keep-session = Salvează sesiunea în listă

## Why no chat can be started

chat-server-outdated = gasho-daemon de pe { $server } nu poate porni chaturi. Actualizați gasho-daemon.
chat-server-part-stopped = Just Chat nu rulează pe { $server }.
chat-open-plugins = Deschide Pluginuri
chat-server-cannot = Pe acest server de lucru nu se pot porni chaturi.
chat-no-server = Niciun server de lucru nu poate porni un chat. Actualizați la un gasho-daemon compatibil cu chaturile.
chat-daemon-cannot = Acest gasho-daemon nu poate porni chaturi.
chat-part-stopped = Componenta daemon a Just Chat nu rulează.
chat-agent-outdated = gasho-daemon de pe acest server de lucru nu poate porni acest agent.
chat-agent-not-installed = Nu este instalat pe acest server de lucru.
chat-agent-logged-out = Este necesară autentificarea.
chat-agent-cannot = Nu poate fi pornit pe acest server de lucru.
chat-agent-no-chats = gasho-daemon de pe acest server de lucru nu acceptă chaturi cu acest agent.

## What went wrong

chat-unknown-reason = Motivul este necunoscut.
chat-no-session-id = Nu s-a primit niciun ID de sesiune.
chat-session-missing = Sesiunea reluată nu a fost găsită.
chat-session-ended = Sesiunea chatului s-a încheiat.
chat-session-not-ended = Nu s-a putut încheia sesiunea: { $error }
chat-session-not-kept = Nu s-a putut salva sesiunea în lista de chaturi: { $error }
chat-launched-not-kept = Sesiunea a pornit, dar nu a putut fi salvată în lista de chaturi: { $error }
chat-resumed-not-kept = Conversația a fost reluată, dar nu a putut fi salvată în lista de chaturi: { $error }
chat-setting-not-kept = Nu s-a putut salva: { $why }
chat-value-not-saved = Nu s-a putut salva valoarea.
chat-answer-unread = Nu s-a putut citi răspunsul Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Creează un chat
chat-log-attach = Salvează sesiunea unui chat
chat-log-rename = Redenumește un chat
chat-log-delete = Șterge un chat

## Just Chat's settings

chat-settings-server = Server de lucru
chat-settings-server-note = Chaturile noi pornesc pe acest server de lucru. Cele existente rulează în continuare pe serverul de lucru pe care au fost create.
chat-settings-offline = { $server } (offline)
