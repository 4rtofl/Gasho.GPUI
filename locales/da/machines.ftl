# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App kan opdateres
machines-can-update-both =
    { $count ->
        [one] Gasho App og { $count } maskine kan opdateres
       *[other] Gasho App og { $count } maskiner kan opdateres
    }
machines-can-update =
    { $count ->
        [one] { $count } maskine kan opdateres
       *[other] { $count } maskiner kan opdateres
    }
machines-update-all = Opdater alle
machines-checking = Søger efter de nyeste versioner
machines-all-latest = Alt er opdateret
machines-updating = Opdaterer
machines-restarting = Genstarter
machines-coming = Installerer Daemon

## The page of a machine

machines-not-reached = Hvis strømmen og netværket er i orden, skal du genstarte Daemon.
machines-restart = Genstart Daemon
machines-software = Software
machines-screen = Skærmstyring
machines-connection = Forbindelse og versioner
machines-edit = Rediger
machines-unregister-title = Vil du afregistrere “{ $name }”?

## The devices that are no machine

machines-devices = Andre enheder
machines-device-add = Tilføj en enhed
machines-devices-none = Der er ingen registrerede enheder.
machines-device-add-title = Tilføj en enhed
machines-device-add-note = Åbn Gasho på den nye enhed, og indtast relæserverens adresse og denne kode.
machines-device-address = Adresse
machines-device-code = Registreringskode

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Vil du opdatere til { $version }?
machines-update-one = Vil du opdatere { $name } til { $version }?
machines-update-one-close = Vil du opdatere { $name } til { $version }?
machines-update-lock = Du kan ikke bruge Gasho, før det er færdigt (1–2 minutter).
machines-update-goes-on = Sessionerne kører videre.
machines-update-app-last = Til sidst genstartes Gasho App.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = maskiner opdater opdatering Gasho App Daemon Senju agenter log ind registreringskode
