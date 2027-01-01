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
