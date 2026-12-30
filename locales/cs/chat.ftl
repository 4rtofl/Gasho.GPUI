# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Nový chat
chat-today = Dnes
chat-yesterday = Včera
chat-earlier = Dříve
chat-none = Zatím žádné chaty.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Vestavěná obrazovka Just Chat není dostupná.
chat-connecting = Čeká se na připojení k serveru Gasho…
chat-missing = Tento chat nelze najít. Buď byl smazán, nebo je jeho pracovní server offline.

## The first screen of a new chat

chat-start-with = Chatujte s agentem { $agent }
chat-starting = Spouští se…
chat-runs-on = Běží na pracovním serveru { $server } ·{ " " }
chat-change-server = Změnit v Nastavení

## The chat open

chat-saving-name = Ukládá se…
chat-rename-tip = Přejmenovat
chat-delete-ends = Tím se ukončí i relace.
chat-offline = Pracovní server { $server } je offline. Až se připojí, můžete pokračovat tam, kde jste skončili.
chat-not-started = Relace tohoto chatu ještě nebyla spuštěna.
chat-start = Spustit
chat-not-reopened = Konverzaci tohoto chatu se nepodařilo znovu otevřít.
chat-open-again = Zkusit znovu
chat-start-another = Začít nový chat
chat-waiting-session = Čeká se na relaci…
chat-reopening = Konverzace se znovu otevírá…
chat-keep-session = Uložit relaci do seznamu

## Why no chat can be started

chat-server-outdated = gasho-daemon na pracovním serveru { $server } neumí spouštět chaty. Aktualizujte gasho-daemon.
chat-server-part-stopped = Na pracovním serveru { $server } neběží Just Chat.
chat-open-plugins = Otevřít Pluginy
chat-server-cannot = Na tomto pracovním serveru nelze spouštět chaty.
chat-no-server = Žádný pracovní server neumí spouštět chaty. Aktualizujte na gasho-daemon, který chaty podporuje.
chat-daemon-cannot = Tento gasho-daemon neumí spouštět chaty.
chat-part-stopped = Část Just Chat pro gasho-daemon neběží.
chat-agent-outdated = gasho-daemon na tomto pracovním serveru neumí tohoto agenta spustit.
chat-agent-not-installed = Na tomto pracovním serveru není nainstalovaný.
chat-agent-logged-out = Je potřeba se přihlásit.
chat-agent-cannot = Na tomto pracovním serveru ho nelze spustit.
chat-agent-no-chats = gasho-daemon na tomto pracovním serveru nepodporuje chaty s tímto agentem.

## What went wrong

chat-unknown-reason = Důvod není známý.
chat-no-session-id = Nevrátilo se žádné ID relace.
chat-session-missing = Obnovenou relaci nelze najít.
chat-session-ended = Relace chatu byla ukončena.
chat-session-not-ended = Relaci se nepodařilo ukončit: { $error }
chat-session-not-kept = Relaci se nepodařilo uložit do seznamu chatů: { $error }
chat-launched-not-kept = Relace byla spuštěna, ale nepodařilo se ji uložit do seznamu chatů: { $error }
chat-resumed-not-kept = Konverzace byla obnovena, ale nepodařilo se ji uložit do seznamu chatů: { $error }
chat-setting-not-kept = Uložení se nezdařilo: { $why }
chat-value-not-saved = Hodnotu se nepodařilo uložit.
chat-answer-unread = Odpověď Just Chat se nepodařilo přečíst. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Vytvoření chatu
chat-log-attach = Uložení relace chatu
chat-log-rename = Přejmenování chatu
chat-log-delete = Smazání chatu

## Just Chat's settings

chat-settings-server = Pracovní server
chat-settings-server-note = Nové chaty se spouštějí na tomto pracovním serveru. Stávající chaty dál běží na tom, na kterém vznikly.
chat-settings-offline = { $server } (offline)
