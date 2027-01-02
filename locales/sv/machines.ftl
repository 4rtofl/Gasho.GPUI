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
machines-shown-once-connected = Visas när du är ansluten till reläservern.
machines-none = Inga maskiner än
machines-count = { $count ->
    [one] { $count } maskin
   *[other] { $count } maskiner
}
machines-lost-relay = Kan inte nå reläservern
machines-offline = Inte ansluten till reläservern
machines-db-failing = Reläservern kan inte skriva till sin databas
machines-does-not-check = Den här reläservern söker inte efter de senaste versionerna
machines-lost-note = Omstarten gjordes för över 2 minuter sedan, men maskinen går fortfarande inte att nå. Kontrollera maskinens logg.
machines-lost-relay-note = Omstarten gjordes för över 2 minuter sedan, men servern går fortfarande inte att nå. Kontrollera loggen på reläserverns maskin.
machines-db-failed = Det har inte gått att skriva till databasen (hub.db) på { $elapsed } (senaste felet: { $ago }). Sidorna uppdateras och fungerar fortfarande, men under tiden sparas inga händelser, notiser eller åtgärder. Kontrollera ledigt diskutrymme på reläserverns maskin och om det går att skriva till hub.db.
machines-agy-needs-relay = Uppdatera reläservern till { $version } eller senare för att använda agenten
machines-update-relay-title = Vill du uppdatera reläservern till { $version }?
machines-revert-relay-title = Vill du återgå till { $version } på reläservern?
machines-restart-note = Sessionerna fortsätter att köras. Under omstarten (cirka 10 sekunder) får Gasho ingen information från den här maskinen.

machines-gassho-on = Gassho-läge på
machines-gassho-turn-off = Stäng av
machines-gassho-switched-on = Gassho-läget är på. 🙏 är den enda emojin i svaren.
machines-gassho-switched-off = Gassho-läget är av.
machines-gassho-not-saved = Kunde inte spara inställningen för Gassho-läget. { $error }
