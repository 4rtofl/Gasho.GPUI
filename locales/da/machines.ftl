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
machines-shown-once-connected = Vises, når der er forbindelse til relæserveren.
machines-none = Ingen maskiner endnu
machines-count = { $count ->
    [one] { $count } maskine
   *[other] { $count } maskiner
}
machines-lost-relay = Kan ikke få forbindelse til relæserveren
machines-offline = Ikke forbundet til relæserveren
machines-db-failing = Relæserveren kan ikke skrive til sin database
machines-does-not-check = Denne relæserver søger ikke efter de nyeste versioner
machines-lost-note = Den genstartede for over 2 minutter siden, og der er stadig ingen forbindelse. Tjek maskinens log.
machines-lost-relay-note = Den genstartede for over 2 minutter siden, og der er stadig ingen forbindelse. Tjek loggen på relæserverens maskine.
machines-db-failed = Der har ikke kunnet skrives til databasen (hub.db) i { $elapsed } (seneste fejl: { $ago }). Siderne opdateres stadig og kan bruges, men imens bliver hændelser, notifikationer og handlinger ikke registreret. Tjek på relæserverens maskine, om der er ledig diskplads, og om der kan skrives til hub.db.
machines-agy-needs-relay = Opdater relæserveren til { $version } eller nyere for at bruge den
machines-update-relay-title = Vil du opdatere relæserveren til { $version }?
machines-revert-relay-title = Vil du rulle relæserveren tilbage til { $version }?
machines-restart-note = Sessionerne kører videre. Under genstarten (ca. 10 sekunder) hører Gasho intet fra denne maskine.

machines-gassho-on = Gassho-tilstand til
machines-gassho-turn-off = Slå fra
machines-gassho-switched-on = Gassho-tilstand er slået til. 🙏 er den eneste emoji i svarene.
machines-gassho-switched-off = Gassho-tilstand er slået fra.
machines-gassho-not-saved = Kunne ikke gemme indstillingen for Gassho-tilstand. { $error }
