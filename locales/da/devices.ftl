# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Enheder
devices-machines = Arbejdsservere
devices-browsers = Browsere
devices-add-machine = Registrer en arbejdsserver
devices-add-browser = Registrer en browser
devices-shown-once-connected = Vises, når der er forbindelse til Gasho-serveren.
devices-no-machines = Ingen arbejdsservere endnu
devices-no-senju = Ingen Senju endnu

## The sentence at the top, and what it offers

devices-see-changes = Se ændringer
devices-update-all = Opdater alle ({ $count })
devices-updating-all = Opdaterer ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Opdaterer til { $version }
devices-lost-machine = Kan ikke få forbindelse til { $name }
devices-lost-machine-latin = Kan ikke få forbindelse til { $name }
devices-lost-machine-since = Den genstartede for over 2 minutter siden
devices-lost-hub = Kan ikke få forbindelse til Gasho-serveren
devices-lost-hub-since = Den genstartede for over 2 minutter siden
devices-offline = Ikke forbundet til Gasho-serveren
devices-offline-note = Den aktuelle status vises, når der er forbindelse igen
devices-some-not-updated = Nogle kunne ikke opdateres
devices-some-not-updated-to = Nogle kunne ikke opdateres til { $version }
devices-still-previous = { $count } er stadig på den forrige version
devices-not-logged-in = Ikke logget ind på { $agent }
devices-not-logged-in-note = Kan ikke bruge { $agent } på { $machine }
devices-db-failing = Gasho-serveren kan ikke skrive til sin database
devices-db-failing-note = Imens bliver hændelser, notifikationer og handlinger ikke registreret
devices-checking = Søger efter de nyeste versioner
devices-update-out = { $version } er tilgængelig
devices-can-update = Klar til opdatering: { $names }
devices-update-by-command = Opdater med en kommando på selve maskinen: { $names }
devices-machine-count = { $count ->
    [one] { $count } arbejdsserver
   *[other] { $count } arbejdsservere
}
devices-updated-to = Opdateret til { $version }
devices-does-not-check = Denne Gasho-server søger ikke efter de nyeste versioner
devices-check-failed = Kunne ikke søge efter de nyeste versioner
devices-latest-unknown = De nyeste versioner kendes ikke endnu
devices-all-latest = Alt er opdateret
devices-checked = Tjekket { $ago }
devices-check-now = Tjek nu

## The steps of an update

devices-step-install = Installerer den nye version
devices-step-check = Tjekker, at den kan starte
devices-step-wait = Venter på, at prompts i kø bliver sendt
devices-step-restart = Skifter version og genstarter
devices-step-trial = Afprøver den nye version
devices-step-unknown = I gang
devices-hub-step-check = Tjekker, at den kan starte og åbne databasen
devices-hub-step-drain = Venter på, at igangværende kommandoer bliver færdige
devices-hub-step-restart = Skifter version og genstarter
devices-hub-step-trial = Afprøver den nye version (ca. 1 minut; hvis den ikke kan starte, rulles der automatisk tilbage til den forrige version)
devices-trial = Afprøver den nye version (hvis den ikke kan starte, rulles der automatisk tilbage til den forrige version)
devices-trial-for = Afprøver den nye version (ca. { $length }; hvis den ikke kan starte, rulles der automatisk tilbage til den forrige version)
devices-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minutter
}
devices-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekunder
}

## The cards

devices-hub-version-unknown = gasho-hub · ukendt version
devices-version-unknown = ukendt version
devices-not-connected-yet = Ikke forbundet endnu
devices-this-device = Denne enhed
devices-last-seen = Sidst forbundet
devices-queued = I kø

## What a card says when something is to be done about it

devices-lost-machine-note = Den genstartede for over 2 minutter siden, og der er stadig ingen forbindelse. Tjek arbejdsserverens log.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Den genstartede for over 2 minutter siden, og der er stadig ingen forbindelse. Tjek loggen på Gasho-serverens maskine.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Denne version kan ikke opdateres fra Gasho. Opdater den én gang med denne kommando, så kan Gasho opdatere den fremover.
devices-machine-install-to = Denne version kan ikke opdateres til { $version } fra Gasho. Opdater den én gang med denne kommando, så kan Gasho opdatere den fremover.
devices-hub-install = Denne version kan ikke opdateres fra Gasho. Kør denne kommando én gang, så kan Gasho opdatere den fremover.
devices-cannot-update = Kan ikke opdateres fra Gasho.
devices-update-failed = Kunne ikke opdatere til { $version } ({ $ago }). Intet blev ændret.
devices-rolled-back = { $from } startede ikke, så der blev automatisk rullet tilbage til { $to } ({ $ago }).
devices-db-failed = Der har ikke kunnet skrives til databasen (hub.db) i { $elapsed } (seneste fejl: { $ago }). Siderne opdateres stadig og kan bruges, men imens bliver hændelser, notifikationer og handlinger ikke registreret. Tjek på Gasho-serverens maskine, om der er ledig diskplads, og om der kan skrives til hub.db.
devices-codex-old = Ældre end { $version }, som er testet med Gasho
devices-agy-missing = Kan ikke finde agy (læg den i PATH, eller peg på den med GASHO_AGY_BIN)
devices-agy-needs-hub = Opdater Gasho-serveren til { $version } eller nyere for at bruge den

## The menu of a card

devices-menu-update = Opdater til { $version }
devices-menu-revert = Rul tilbage til { $version }
devices-unregister = Afregistrer

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Vil du opdatere gasho-daemon på “{ $name }” til { $version }?
devices-revert-machine-title = Vil du rulle gasho-daemon på “{ $name }” tilbage til { $version }?
devices-update-hub-title = Vil du opdatere Gasho-serveren til { $version }?
devices-revert-hub-title = Vil du rulle Gasho-serveren tilbage til { $version }?
devices-update-all-title = { $count ->
    [one] Vil du opdatere { $count } element?
   *[other] Vil du opdatere { $count } elementer?
}
devices-update-all-title-to = { $count ->
    [one] Vil du opdatere { $count } element til { $version }?
   *[other] Vil du opdatere { $count } elementer til { $version }?
}
devices-update-run = Opdater
devices-revert-run = Rul tilbage
devices-update-starting = Starter…
devices-changes-since = Se ændringerne siden { $version } på GitHub
devices-changes-tip = Se ændringerne på GitHub
devices-machine-switches = Skifter til { $version }, som allerede er installeret, og genstarter gasho-daemon.
devices-machine-installs = Installerer { $version }, tjekker, at den kan starte, skifter så til den og genstarter gasho-daemon. Hvis det ikke lykkes, bliver intet ændret.
devices-machine-restart = Sessionerne kører videre. Under genstarten (ca. 10 sekunder) hører Gasho intet fra denne arbejdsserver.
devices-machine-goes-back = Hvis den nye version ikke starter korrekt (stopper inden for { $length }), rulles der automatisk tilbage til den forrige version.
devices-inputs-wait = { $count ->
    [one] { $count } prompt venter på at blive sendt. Skiftet sker, når den er sendt. Hvis den stadig venter efter 5 minutter, annulleres opdateringen.
   *[other] { $count } prompts venter på at blive sendt. Skiftet sker, når de er sendt. Hvis nogen stadig venter efter 5 minutter, annulleres opdateringen.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } prompt venter på at blive sendt. Skiftet sker, når den er sendt. Hvis den stadig venter efter 5 minutter, annulleres opdateringen af denne arbejdsserver.
   *[other] { $count } prompts venter på at blive sendt. Skiftet sker, når de er sendt. Hvis nogen stadig venter efter 5 minutter, annulleres opdateringen af denne arbejdsserver.
}
devices-requests-wait = { $count ->
    [one] { $count } anmodning om tilladelse venter. Efter genstarten kan du ikke besvare den fra Gasho, så besvar den i terminalen eller den officielle app.
   *[other] { $count } anmodninger om tilladelse venter. Efter genstarten kan du ikke besvare dem fra Gasho, så besvar dem i terminalen eller den officielle app.
}
devices-hub-switches = Skifter til { $version }, som allerede er installeret, og genstarter Gasho-serveren.
devices-hub-installs = Installerer { $version }, tjekker, at den kan starte og åbne databasen (en kopi af den), skifter så til den og genstarter Gasho-serveren. Hvis det ikke lykkes, bliver intet ændret.
devices-hub-drains = Før genstarten ventes der på, at igangværende kommandoer bliver færdige (f.eks. at sende til en session, starte en eller tilføje et plugin). Imens modtages der ingen nye kommandoer, og opdateringen annulleres, hvis de ikke er færdige efter 2 minutter.
devices-hub-restart = Under genstarten (nogle få sekunder) kan du ikke oprette forbindelse til Gasho. Sessionerne kører videre på arbejdsserverne.
devices-hub-goes-back = Hvis den nye version ikke starter korrekt (stopper inden for 1 minut), rulles der automatisk tilbage til den forrige version.
devices-hub-reloads = Åbne sider genindlæses i den nye version, når der er forbindelse igen. En side med en usendt kladde i beskedfeltet spørger, før den genindlæses.
devices-update-all-note = De opdateres oppefra og ned. Sessionerne kører videre. Hvis du forlader denne side, opdateres resten ikke.

## Why an update did not go

devices-already-starting = Opdateringen er allerede ved at starte
devices-start-unconfirmed = Kunne ikke bekræfte, at opdateringen er startet.
devices-start-failed = Kunne ikke starte opdateringen.
devices-start-failed-why = Kunne ikke starte opdateringen
devices-not-started = Kunne ikke starte opdateringen til { $version }. { $why }
devices-gave-up = Opdateringen til { $version } var ikke færdig efter 10 minutter, så resten fortsatte uden at vente på den.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Ændrer det navn, der vises på enhedslisten og i sidepanelet. Alle enheder viser det samme navn.
devices-rename-note = Ændrer det navn, der vises på enhedslisten. Alle enheder viser det samme navn.
devices-unregistering = Afregistrerer…
devices-unregister-this-title = Vil du afregistrere denne enhed?
devices-unregister-this-note = Det er den enhed, du bruger nu (“{ $name }”). Når du afregistrerer den, kommer du tilbage til registreringssiden, og du kan ikke bruge Gasho her, før du registrerer den igen.
devices-unregister-title = Vil du afregistrere { $device }?
devices-unregister-note = Den kan ikke bruges igen, før den er registreret igen.
devices-named = { $kind } “{ $name }”
devices-kind-machine = arbejdsserveren
devices-kind-browser = browseren

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Registrer en enhed
devices-tab-browser = Browser
devices-tab-machine = Arbejdsserver
devices-code-new = Få en kode
devices-code-issuing = Henter en kode…
devices-code-failed = Kunne ikke hente en kode.
devices-code-left = { $time } tilbage
devices-code-expired = Udløbet
devices-code-again = Få en ny kode
devices-register-browser = Åbn Gasho på den nye enhed, og indtast denne kode.
devices-register-machine = Kør denne kommando på den maskine, du vil registrere.
devices-register-copy = Kopiér registreringskoden

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code er afsluttet i { $count } samtale. Du kan genåbne den i Gasho fra de tidligere samtaler til venstre for fanerne.
   *[other] Claude Code er afsluttet i { $count } samtaler. Du kan genåbne dem i Gasho fra de tidligere samtaler til venstre for fanerne.
}
