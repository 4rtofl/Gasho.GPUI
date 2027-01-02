# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App kan worden bijgewerkt
machines-can-update-both =
    { $count ->
        [one] Gasho App en { $count } machine kunnen worden bijgewerkt
       *[other] Gasho App en { $count } machines kunnen worden bijgewerkt
    }
machines-can-update =
    { $count ->
        [one] { $count } machine kan worden bijgewerkt
       *[other] { $count } machines kunnen worden bijgewerkt
    }
machines-update-all = Alles bijwerken
machines-checking = Zoeken naar de nieuwste versies
machines-all-latest = Alles is up-to-date
machines-updating = Wordt bijgewerkt
machines-restarting = Wordt opnieuw gestart
machines-coming = Daemon installeren…

## The page of a machine

machines-not-reached = Start Daemon opnieuw als de stroom en het netwerk in orde zijn.
machines-restart = Daemon opnieuw starten
machines-software = Software
machines-screen = Schermbediening
machines-connection = Verbinding en versies
machines-edit = Bewerken
machines-unregister-title = Registratie van “{ $name }” intrekken?

## The devices that are no machine

machines-devices = Andere apparaten
machines-device-add = Apparaat toevoegen
machines-devices-none = Er zijn geen apparaten geregistreerd.
machines-device-add-title = Apparaat toevoegen
machines-device-add-note = Open Gasho op het nieuwe apparaat en voer het adres van de relayserver en deze code in.
machines-device-address = Adres
machines-device-code = Registratiecode

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Bijwerken naar { $version }?
machines-update-one = { $name } bijwerken naar { $version }?
machines-update-one-close = { $name } bijwerken naar { $version }?
machines-update-lock = Tot het klaar is (1–2 minuten), kun je Gasho niet gebruiken.
machines-update-goes-on = Sessies blijven draaien.
machines-update-app-last = Als laatste wordt Gasho App opnieuw gestart.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = machines bijwerken update Gasho App Daemon Senju agents inloggen registratiecode
machines-shown-once-connected = Zichtbaar zodra er verbinding is met de relayserver.
machines-none = Nog geen machines
machines-count = { $count ->
    [one] { $count } machine
   *[other] { $count } machines
}
machines-lost-relay = De relayserver is niet bereikbaar
machines-offline = Niet verbonden met de relayserver
machines-db-failing = De relayserver kan niet naar de database schrijven
machines-does-not-check = Deze relayserver zoekt niet naar de nieuwste versies
machines-lost-note = Meer dan 2 minuten geleden opnieuw gestart en nog steeds niet bereikbaar. Bekijk het logboek van de machine.
machines-lost-relay-note = Meer dan 2 minuten geleden opnieuw gestart en nog steeds niet bereikbaar. Bekijk het logboek op de machine van de relayserver.
machines-db-failed = Er kan al { $elapsed } niet naar de database (hub.db) worden geschreven (laatste fout: { $ago }). De schermen worden nog bijgewerkt en blijven werken, maar gebeurtenissen, meldingen en acties worden intussen niet vastgelegd. Controleer op de machine van de relayserver de vrije schijfruimte en of er naar hub.db kan worden geschreven.
machines-agy-needs-relay = Werk de relayserver bij naar { $version } of later om dit te gebruiken
machines-update-relay-title = Relayserver bijwerken naar { $version }?
machines-revert-relay-title = Relayserver terugzetten naar { $version }?
machines-restart-note = Sessies blijven draaien. Tijdens het herstarten (ongeveer 10 seconden) krijgt Gasho niets door van deze machine.

machines-gassho-on = Gassho-modus aan
machines-gassho-turn-off = Uitzetten
machines-gassho-switched-on = De Gassho-modus staat aan. 🙏 is de enige emoji in antwoorden.
machines-gassho-switched-off = De Gassho-modus staat uit.
machines-gassho-not-saved = Kon de instelling voor de Gassho-modus niet opslaan. { $error }
