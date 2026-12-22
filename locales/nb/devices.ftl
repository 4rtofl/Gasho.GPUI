# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Enheter
devices-machines = Arbeidsservere
devices-browsers = Nettlesere
devices-add-machine = Registrer en arbeidsserver
devices-add-browser = Registrer en nettleser
devices-shown-once-connected = Vises når du er tilkoblet Gasho-serveren.
devices-no-machines = Ingen arbeidsservere ennå
devices-no-senju = Ingen Senju ennå

## The sentence at the top, and what it offers

devices-see-changes = Se endringer
devices-update-all = Oppdater alle ({ $count })
devices-updating-all = Oppdaterer ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Oppdaterer til { $version }
devices-lost-machine = Får ikke kontakt med { $name }
devices-lost-machine-latin = Får ikke kontakt med { $name }
devices-lost-machine-since = Startet på nytt for over 2 minutter siden
devices-lost-hub = Får ikke kontakt med Gasho-serveren
devices-lost-hub-since = Startet på nytt for over 2 minutter siden
devices-offline = Ikke tilkoblet Gasho-serveren
devices-offline-note = Den nåværende tilstanden vises når tilkoblingen er tilbake
devices-some-not-updated = Noen kunne ikke oppdateres
devices-some-not-updated-to = Noen kunne ikke oppdateres til { $version }
devices-still-previous = { $count } har fortsatt den forrige versjonen
devices-not-logged-in = Ikke logget inn på { $agent }
devices-not-logged-in-note = Kan ikke bruke { $agent } på { $machine }
devices-db-failing = Gasho-serveren kan ikke skrive til databasen sin
devices-db-failing-note = I mellomtiden registreres verken hendelser, varsler eller handlinger
devices-checking = Ser etter de nyeste versjonene
devices-update-out = { $version } er tilgjengelig
devices-can-update = Kan oppdateres: { $names }
devices-update-by-command = Oppdateres med en kommando på selve maskinen: { $names }
devices-machine-count = { $count ->
    [one] { $count } arbeidsserver
   *[other] { $count } arbeidsservere
}
devices-updated-to = Oppdatert til { $version }
devices-does-not-check = Denne Gasho-serveren ser ikke etter de nyeste versjonene
devices-check-failed = Kunne ikke se etter de nyeste versjonene
devices-latest-unknown = De nyeste versjonene er ikke kjent ennå
devices-all-latest = Alt er oppdatert
devices-checked = Sjekket { $ago }
devices-check-now = Sjekk nå

## The steps of an update

devices-step-install = Installerer den nye versjonen
devices-step-check = Sjekker at den kan starte
devices-step-wait = Venter på at prompter i kø skal bli sendt
devices-step-restart = Bytter og starter på nytt
devices-step-trial = Prøver ut den nye versjonen
devices-step-unknown = Pågår
devices-hub-step-check = Sjekker at den kan starte og åpne databasen
devices-hub-step-drain = Venter på at pågående kommandoer skal bli ferdige
devices-hub-step-restart = Bytter og starter på nytt
devices-hub-step-trial = Prøver ut den nye versjonen (omtrent 1 minutt; hvis den ikke kan starte, kommer den forrige versjonen tilbake automatisk)
devices-trial = Prøver ut den nye versjonen (hvis den ikke kan starte, kommer den forrige versjonen tilbake automatisk)
devices-trial-for = Prøver ut den nye versjonen (omtrent { $length }; hvis den ikke kan starte, kommer den forrige versjonen tilbake automatisk)
devices-minutes = { $count ->
    [one] { $count } minutt
   *[other] { $count } minutter
}
devices-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekunder
}

## The cards

devices-hub-version-unknown = gasho-hub · ukjent versjon
devices-version-unknown = ukjent versjon
devices-not-connected-yet = Ikke tilkoblet ennå
devices-this-device = Denne enheten
devices-last-seen = Sist tilkoblet
devices-queued = I kø

## What a card says when something is to be done about it

devices-lost-machine-note = Den startet på nytt for over 2 minutter siden, og det er fortsatt ikke mulig å få kontakt. Sjekk loggen på arbeidsserveren.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Den startet på nytt for over 2 minutter siden, og det er fortsatt ikke mulig å få kontakt. Sjekk loggen på maskinen til Gasho-serveren.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Denne versjonen kan ikke oppdateres fra Gasho. Oppdater den én gang med denne kommandoen, så kan Gasho oppdatere den fra da av.
devices-machine-install-to = Denne versjonen kan ikke oppdateres til { $version } fra Gasho. Oppdater den én gang med denne kommandoen, så kan Gasho oppdatere den fra da av.
devices-hub-install = Denne versjonen kan ikke oppdateres fra Gasho. Kjør denne kommandoen én gang, så kan Gasho oppdatere den fra da av.
devices-cannot-update = Kan ikke oppdateres fra Gasho.
devices-update-failed = Kunne ikke oppdatere til { $version } ({ $ago }). Ingenting ble endret.
devices-rolled-back = { $from } startet ikke, så { $to } ble hentet tilbake automatisk ({ $ago }).
devices-db-failed = Det har ikke vært mulig å skrive til databasen (hub.db) på { $elapsed } (siste feil: { $ago }). Sidene oppdateres og fungerer fortsatt, men hendelser, varsler og handlinger registreres ikke i mellomtiden. Sjekk den ledige diskplassen på maskinen til Gasho-serveren, og om det går an å skrive til hub.db.
devices-codex-old = Eldre enn { $version }, som er versjonen som er testet med Gasho
devices-agy-missing = Finner ikke agy (legg den i PATH, eller la GASHO_AGY_BIN peke på den)
devices-agy-needs-hub = Oppdater Gasho-serveren til { $version } eller nyere for å bruke den

## The menu of a card

devices-menu-update = Oppdater til { $version }
devices-menu-revert = Gå tilbake til { $version }
devices-unregister = Avregistrer

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Vil du oppdatere gasho-daemon på «{ $name }» til { $version }?
devices-revert-machine-title = Vil du gå tilbake til versjon { $version } av gasho-daemon på «{ $name }»?
devices-update-hub-title = Vil du oppdatere Gasho-serveren til { $version }?
devices-revert-hub-title = Vil du gå tilbake til versjon { $version } av Gasho-serveren?
devices-update-all-title = { $count ->
    [one] Vil du oppdatere { $count } element?
   *[other] Vil du oppdatere { $count } elementer?
}
devices-update-all-title-to = { $count ->
    [one] Vil du oppdatere { $count } element til { $version }?
   *[other] Vil du oppdatere { $count } elementer til { $version }?
}
devices-update-run = Oppdater
devices-revert-run = Gå tilbake
devices-update-starting = Starter …
devices-changes-since = Se endringer siden { $version } på GitHub
devices-changes-tip = Se endringene på GitHub
devices-machine-switches = Bytter til { $version }, som allerede er installert, og starter gasho-daemon på nytt.
devices-machine-installs = Installerer { $version }, sjekker at den kan starte, bytter til den og starter gasho-daemon på nytt. Hvis det ikke går, endres ingenting.
devices-machine-restart = Øktene fortsetter å kjøre. Under omstarten (omtrent 10 sekunder) hører ikke Gasho noe fra denne arbeidsserveren.
devices-machine-goes-back = Hvis den nye versjonen ikke starter som den skal (stopper innen { $length }), kommer den forrige versjonen tilbake automatisk.
devices-inputs-wait = { $count ->
    [one] { $count } prompt venter på å bli sendt. Byttet skjer når den er sendt. Hvis den fortsatt venter etter 5 minutter, avbrytes oppdateringen.
   *[other] { $count } prompter venter på å bli sendt. Byttet skjer når de er sendt. Hvis noen fortsatt venter etter 5 minutter, avbrytes oppdateringen.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } prompt venter på å bli sendt. Byttet skjer når den er sendt. Hvis den fortsatt venter etter 5 minutter, avbrytes oppdateringen av denne arbeidsserveren.
   *[other] { $count } prompter venter på å bli sendt. Byttet skjer når de er sendt. Hvis noen fortsatt venter etter 5 minutter, avbrytes oppdateringen av denne arbeidsserveren.
}
devices-requests-wait = { $count ->
    [one] { $count } forespørsel om tillatelse venter. Etter omstarten kan du ikke svare på den fra Gasho, så svar på den i terminalen eller den offisielle appen.
   *[other] { $count } forespørsler om tillatelse venter. Etter omstarten kan du ikke svare på dem fra Gasho, så svar på dem i terminalen eller den offisielle appen.
}
devices-hub-switches = Bytter til { $version }, som allerede er installert, og starter Gasho-serveren på nytt.
devices-hub-installs = Installerer { $version }, sjekker at den kan starte og åpne databasen (en kopi av den), bytter til den og starter Gasho-serveren på nytt. Hvis det ikke går, endres ingenting.
devices-hub-drains = Før omstarten venter den på at pågående kommandoer skal bli ferdige (sending til en økt, start av en økt, installasjon av en plugin og så videre). I mellomtiden tar den ikke imot nye kommandoer, og den avbryter oppdateringen hvis de ikke er ferdige etter 2 minutter.
devices-hub-restart = Under omstarten (noen sekunder) kan du ikke koble til Gasho. Øktene fortsetter å kjøre på arbeidsserverne.
devices-hub-goes-back = Hvis den nye versjonen ikke starter som den skal (stopper innen 1 minutt), kommer den forrige versjonen tilbake automatisk.
devices-hub-reloads = Sider som er åpne, lastes inn på nytt i den nye utgaven når de er tilkoblet igjen. En side med et usendt utkast i meldingsfeltet spør før den lastes inn på nytt.
devices-update-all-note = De oppdateres ovenfra og ned. Øktene fortsetter å kjøre. Hvis du forlater denne siden, oppdateres ikke resten.

## Why an update did not go

devices-already-starting = Oppdateringen er allerede i ferd med å starte
devices-start-unconfirmed = Kunne ikke bekrefte at oppdateringen startet.
devices-start-failed = Kunne ikke starte oppdateringen.
devices-start-failed-why = Kunne ikke starte oppdateringen
devices-not-started = Kunne ikke starte oppdateringen til { $version }. { $why }
devices-gave-up = Oppdateringen til { $version } var ikke ferdig etter 10 minutter, så resten fortsatte uten å vente på den.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Endrer navnet som vises i enhetslisten og sidepanelet. Alle enheter viser det samme navnet.
devices-rename-note = Endrer navnet som vises i enhetslisten. Alle enheter viser det samme navnet.
devices-unregistering = Avregistrerer …
devices-unregister-this-title = Vil du avregistrere denne enheten?
devices-unregister-this-note = Dette er enheten du bruker nå («{ $name }»). Når du avregistrerer den, kommer du tilbake til registreringssiden, og du kan ikke bruke Gasho her før du registrerer den på nytt.
devices-unregister-title = Vil du avregistrere { $device }?
devices-unregister-note = Den kan ikke brukes igjen før den er registrert på nytt.
devices-named = { $kind } «{ $name }»
devices-kind-machine = arbeidsserveren
devices-kind-browser = nettleseren

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Registrer en enhet
devices-tab-browser = Nettleser
devices-tab-machine = Arbeidsserver
devices-code-new = Hent en kode
devices-code-issuing = Henter en kode …
devices-code-failed = Kunne ikke hente en kode.
devices-code-left = { $time } igjen
devices-code-expired = Utløpt
devices-code-again = Hent en ny kode
devices-register-browser = Åpne Gasho på den nye enheten, og skriv inn denne koden.
devices-register-machine = Kjør denne kommandoen på maskinen du vil registrere.
devices-register-copy = Kopier registreringskoden

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Avsluttet Claude Code i { $count } samtale. Du kan åpne den på nytt i Gasho fra de tidligere samtalene, til venstre for fanene.
   *[other] Avsluttet Claude Code i { $count } samtaler. Du kan åpne dem på nytt i Gasho fra de tidligere samtalene, til venstre for fanene.
}
