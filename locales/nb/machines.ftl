# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App kan oppdateres
machines-can-update-both =
    { $count ->
        [one] Gasho App og { $count } maskin kan oppdateres
       *[other] Gasho App og { $count } maskiner kan oppdateres
    }
machines-can-update =
    { $count ->
        [one] { $count } maskin kan oppdateres
       *[other] { $count } maskiner kan oppdateres
    }
machines-update-all = Oppdater alle
machines-checking = Ser etter de nyeste versjonene
machines-all-latest = Alt er oppdatert
machines-updating = Oppdaterer
machines-restarting = Starter på nytt
machines-coming = Installerer Daemon

## The page of a machine

machines-not-reached = Hvis strømmen og nettverket er i orden, må du starte Daemon på nytt.
machines-restart = Start Daemon på nytt
machines-software = Programvare
machines-screen = Skjermstyring
machines-connection = Tilkobling og versjoner
machines-edit = Rediger
machines-unregister-title = Vil du avregistrere «{ $name }»?

## The devices that are no machine

machines-devices = Andre enheter
machines-device-add = Legg til enhet
machines-devices-none = Ingen enheter er registrert.
machines-device-add-title = Legg til enhet
machines-device-add-note = Åpne Gasho på den nye enheten, og skriv inn adressen til reléserveren og denne koden.
machines-device-address = Adresse
machines-device-code = Registreringskode

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Vil du oppdatere til { $version }?
machines-update-one = Vil du oppdatere { $name } til { $version }?
machines-update-one-close = Vil du oppdatere { $name } til { $version }?
machines-update-lock = Du kan ikke bruke Gasho før det er ferdig (1–2 minutter).
machines-update-goes-on = Øktene fortsetter å kjøre.
machines-update-app-last = Til slutt åpnes Gasho App på nytt.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = maskiner oppdater oppdatering Gasho App Daemon Senju agenter logg inn registreringskode
