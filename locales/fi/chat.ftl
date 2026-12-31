# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Uusi chat
chat-today = Tänään
chat-yesterday = Eilen
chat-earlier = Aiemmin
chat-none = Ei vielä chatteja.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Just Chatin sisäänrakennettu näkymä ei ole käytettävissä.
chat-connecting = Odotetaan yhteyttä Gasho-palvelimeen…
chat-missing = Chattia ei löydy. Se on poistettu, tai sen työpalvelin on offline-tilassa.

## The first screen of a new chat

chat-start-with = Aloita chat: { $agent }
chat-starting = Käynnistetään…
chat-runs-on = Työpalvelin: { $server } ·{ " " }
chat-change-server = Vaihda asetuksissa

## The chat open

chat-saving-name = Tallennetaan…
chat-rename-tip = Nimeä uudelleen
chat-delete-ends = Myös istunto päättyy.
chat-offline = Työpalvelin { $server } on offline-tilassa. Voit jatkaa siitä, mihin jäit, kun yhteys palaa.
chat-not-started = Tämän chatin istuntoa ei ole vielä käynnistetty.
chat-start = Käynnistä
chat-not-reopened = Tämän chatin keskustelun avaus ei onnistunut.
chat-open-again = Yritä uudelleen
chat-start-another = Aloita uusi chat
chat-waiting-session = Odotetaan istuntoa…
chat-reopening = Avataan keskustelua uudelleen…
chat-keep-session = Tallenna istunto luetteloon

## Why no chat can be started

chat-server-outdated = Työpalvelimen { $server } gasho-daemon ei voi käynnistää chatteja. Päivitä gasho-daemon.
chat-server-part-stopped = Just Chat ei ole käynnissä työpalvelimella { $server }.
chat-open-plugins = Avaa Lisäosat
chat-server-cannot = Tällä työpalvelimella ei voi käynnistää chatteja.
chat-no-server = Mikään työpalvelin ei voi käynnistää chattia. Päivitä gasho-daemon versioon, joka tukee chatteja.
chat-daemon-cannot = Tämä gasho-daemon ei voi käynnistää chatteja.
chat-part-stopped = Just Chatin daemon-osa ei ole käynnissä.
chat-agent-outdated = Tämän työpalvelimen gasho-daemon ei voi käynnistää tätä agenttia.
chat-agent-not-installed = Ei asennettu tälle työpalvelimelle.
chat-agent-logged-out = Kirjautuminen vaaditaan.
chat-agent-cannot = Ei voi käynnistää tällä työpalvelimella.
chat-agent-no-chats = Tämän työpalvelimen gasho-daemon ei tue chatteja tämän agentin kanssa.

## What went wrong

chat-unknown-reason = Syy ei ole tiedossa.
chat-no-session-id = Istunnon ID:tä ei saatu.
chat-session-missing = Jatkettua istuntoa ei löydy.
chat-session-ended = Chatin istunto on päättynyt.
chat-session-not-ended = Istunnon päättäminen ei onnistunut: { $error }
chat-session-not-kept = Istunnon tallennus chattien luetteloon ei onnistunut: { $error }
chat-launched-not-kept = Istunto käynnistyi, mutta sen tallennus chattien luetteloon ei onnistunut: { $error }
chat-resumed-not-kept = Keskustelua jatkettiin, mutta sen tallennus chattien luetteloon ei onnistunut: { $error }
chat-setting-not-kept = Tallennus ei onnistunut: { $why }
chat-value-not-saved = Arvoa ei voitu tallentaa.
chat-answer-unread = Just Chatin vastauksen luku ei onnistunut. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Luo chat
chat-log-attach = Tallenna chatin istunto
chat-log-rename = Nimeä chat uudelleen
chat-log-delete = Poista chat

## Just Chat's settings

chat-settings-server = Työpalvelin
chat-settings-server-note = Uudet chatit käynnistyvät tällä työpalvelimella. Nykyiset chatit toimivat edelleen työpalvelimella, jolla ne luotiin.
chat-settings-offline = { $server } (offline)
