# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App kan uppdateras
machines-can-update-both =
    { $count ->
        [one] Gasho App och { $count } maskin kan uppdateras
       *[other] Gasho App och { $count } maskiner kan uppdateras
    }
machines-can-update =
    { $count ->
        [one] { $count } maskin kan uppdateras
       *[other] { $count } maskiner kan uppdateras
    }
machines-update-all = Uppdatera alla
machines-checking = Söker efter de senaste versionerna
machines-all-latest = Allt är uppdaterat
machines-updating = Uppdaterar
machines-restarting = Startar om
machines-coming = Installerar Daemon

## The page of a machine

machines-not-reached = Om strömmen och nätverket fungerar startar du om Daemon.
machines-restart = Starta om Daemon
machines-software = Programvara
machines-screen = Skärmstyrning
machines-connection = Anslutning och versioner
machines-edit = Redigera
machines-unregister-title = Vill du avregistrera ”{ $name }”?

## The devices that are no machine

machines-devices = Andra enheter
machines-device-add = Lägg till en enhet
machines-devices-none = Inga enheter är registrerade.
machines-device-add-title = Lägg till en enhet
machines-device-add-note = Öppna Gasho på den nya enheten och ange reläserverns adress och den här koden.
machines-device-address = Adress
machines-device-code = Registreringskod

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Vill du uppdatera till { $version }?
machines-update-one = Vill du uppdatera { $name } till { $version }?
machines-update-one-close = Vill du uppdatera { $name } till { $version }?
machines-update-lock = Du kan inte använda Gasho förrän det är klart (1–2 minuter).
machines-update-goes-on = Sessionerna fortsätter att köras.
machines-update-app-last = Sist öppnas Gasho App igen.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = maskiner uppdatera uppdatering Gasho App Daemon Senju agenter logga in registreringskod
