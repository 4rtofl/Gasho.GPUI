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
machines-shown-once-connected = Vises når du er tilkoblet reléserveren.
machines-none = Ingen maskiner ennå
machines-count = { $count ->
    [one] { $count } maskin
   *[other] { $count } maskiner
}
machines-lost-relay = Får ikke kontakt med reléserveren
machines-offline = Ikke tilkoblet reléserveren
machines-db-failing = Reléserveren kan ikke skrive til databasen sin
machines-does-not-check = Denne reléserveren ser ikke etter de nyeste versjonene
machines-lost-note = Den startet på nytt for over 2 minutter siden, og det er fortsatt ikke mulig å få kontakt. Sjekk loggen på maskinen.
machines-lost-relay-note = Den startet på nytt for over 2 minutter siden, og det er fortsatt ikke mulig å få kontakt. Sjekk loggen på maskinen til reléserveren.
machines-db-failed = Det har ikke vært mulig å skrive til databasen (hub.db) på { $elapsed } (siste feil: { $ago }). Sidene oppdateres og fungerer fortsatt, men hendelser, varsler og handlinger registreres ikke i mellomtiden. Sjekk den ledige diskplassen på maskinen til reléserveren, og om det går an å skrive til hub.db.
machines-agy-needs-relay = Oppdater reléserveren til { $version } eller nyere for å bruke den
machines-update-relay-title = Vil du oppdatere reléserveren til { $version }?
machines-revert-relay-title = Vil du gå tilbake til versjon { $version } av reléserveren?
machines-restart-note = Øktene fortsetter å kjøre. Under omstarten (omtrent 10 sekunder) hører ikke Gasho noe fra denne maskinen.

machines-gassho-on = Gassho-modus på
machines-gassho-turn-off = Slå av
machines-gassho-switched-on = Gassho-modus er på. 🙏 er den eneste emojien i svarene.
machines-gassho-switched-off = Gassho-modus er av.
machines-gassho-not-saved = Kunne ikke lagre innstillingen for Gassho-modus. { $error }
