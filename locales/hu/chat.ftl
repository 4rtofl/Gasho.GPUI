# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Új csevegés
chat-today = Ma
chat-yesterday = Tegnap
chat-earlier = Korábban
chat-none = Még nincs csevegés.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = A Just Chat beépített képernyője nem érhető el.
chat-connecting = Várakozás a Gasho-szerverhez való csatlakozásra…
chat-missing = Ez a csevegés nem található. Törölték, vagy offline a munkaszervere.

## The first screen of a new chat

chat-start-with = Csevegés ezzel: { $agent }
chat-starting = Indítás…
chat-runs-on = Itt fut: { $server } ·{ " " }
chat-change-server = Módosítás a Beállításokban

## The chat open

chat-saving-name = Mentés…
chat-rename-tip = Átnevezés
chat-delete-ends = Ezzel a munkamenet is véget ér.
chat-offline = { $server } offline. Ha újra csatlakozik, onnan folytathatja, ahol abbahagyta.
chat-not-started = A csevegés munkamenete még nem indult el.
chat-start = Indítás
chat-not-reopened = Nem sikerült újra megnyitni a csevegés beszélgetését.
chat-open-again = Újra
chat-start-another = Új csevegés indítása
chat-waiting-session = Várakozás a munkamenetre…
chat-reopening = Beszélgetés újranyitása…
chat-keep-session = Munkamenet mentése a listára

## Why no chat can be started

chat-server-outdated = { $server }: a gasho-daemon nem tud csevegést indítani. Frissítse a gasho-daemont.
chat-server-part-stopped = A Just Chat nem fut itt: { $server }.
chat-open-plugins = Bővítmények megnyitása
chat-server-cannot = Ezen a munkaszerveren nem indítható csevegés.
chat-no-server = Egyik munkaszerver sem tud csevegést indítani. Frissítsen olyan gasho-daemonra, amely támogatja a csevegést.
chat-daemon-cannot = Ez a gasho-daemon nem tud csevegést indítani.
chat-part-stopped = A Just Chat daemonrésze nem fut.
chat-agent-outdated = Ennek a munkaszervernek a gasho-daemonja nem tudja elindítani ezt az ügynököt.
chat-agent-not-installed = Nincs telepítve ezen a munkaszerveren.
chat-agent-logged-out = Bejelentkezés szükséges.
chat-agent-cannot = Ezen a munkaszerveren nem indítható el.
chat-agent-no-chats = Ennek a munkaszervernek a gasho-daemonja nem támogatja a csevegést ezzel az ügynökkel.

## What went wrong

chat-unknown-reason = Az ok ismeretlen.
chat-no-session-id = Nem érkezett munkamenet-azonosító.
chat-session-missing = A folytatott munkamenet nem található.
chat-session-ended = A csevegés munkamenete véget ért.
chat-session-not-ended = Nem sikerült befejezni a munkamenetet: { $error }
chat-session-not-kept = Nem sikerült menteni a munkamenetet a csevegések listájára: { $error }
chat-launched-not-kept = A munkamenet elindult, de nem sikerült menteni a csevegések listájára: { $error }
chat-resumed-not-kept = A beszélgetés folytatódott, de nem sikerült menteni a csevegések listájára: { $error }
chat-setting-not-kept = Nem sikerült menteni: { $why }
chat-value-not-saved = Az értéket nem sikerült menteni.
chat-answer-unread = Nem sikerült beolvasni a Just Chat válaszát. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Csevegés létrehozása
chat-log-attach = Csevegés munkamenetének mentése
chat-log-rename = Csevegés átnevezése
chat-log-delete = Csevegés törlése

## Just Chat's settings

chat-settings-server = Munkaszerver
chat-settings-server-note = Az új csevegések ezen a munkaszerveren indulnak. A meglévők azon a munkaszerveren futnak tovább, amelyen létrejöttek.
chat-settings-offline = { $server } (offline)
