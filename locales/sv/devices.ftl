# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Enheter
devices-machines = Arbetsservrar
devices-browsers = Webbläsare
devices-add-machine = Registrera en arbetsserver
devices-add-browser = Registrera en webbläsare
devices-shown-once-connected = Visas när du är ansluten till Gasho-servern.
devices-no-machines = Inga arbetsservrar än
devices-no-senju = Ingen Senju än

## The sentence at the top, and what it offers

devices-see-changes = Visa ändringar
devices-update-all = Uppdatera alla ({ $count })
devices-updating-all = Uppdaterar ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Uppdaterar till { $version }
devices-lost-machine = Kan inte nå { $name }
devices-lost-machine-latin = Kan inte nå { $name }
devices-lost-machine-since = Omstarten gjordes för över 2 minuter sedan
devices-lost-hub = Kan inte nå Gasho-servern
devices-lost-hub-since = Omstarten gjordes för över 2 minuter sedan
devices-offline = Inte ansluten till Gasho-servern
devices-offline-note = Aktuell status visas när anslutningen är tillbaka
devices-some-not-updated = Allt kunde inte uppdateras
devices-some-not-updated-to = Allt kunde inte uppdateras till { $version }
devices-still-previous = { $count } har kvar den tidigare versionen
devices-not-logged-in = Inte inloggad i { $agent }
devices-not-logged-in-note = Det går inte att använda { $agent } på { $machine }
devices-db-failing = Gasho-servern kan inte skriva till sin databas
devices-db-failing-note = Under tiden sparas inga händelser, notiser eller åtgärder
devices-checking = Söker efter de senaste versionerna
devices-update-out = { $version } finns tillgänglig
devices-can-update = Kan uppdateras: { $names }
devices-update-by-command = Uppdateras med ett kommando på själva maskinen: { $names }
devices-machine-count = { $count ->
    [one] { $count } arbetsserver
   *[other] { $count } arbetsservrar
}
devices-updated-to = Uppdaterat till { $version }
devices-does-not-check = Den här Gasho-servern söker inte efter de senaste versionerna
devices-check-failed = Kunde inte söka efter de senaste versionerna
devices-latest-unknown = De senaste versionerna är inte kända än
devices-all-latest = Allt är uppdaterat
devices-checked = Kontrollerades { $ago }
devices-check-now = Kontrollera nu

## The steps of an update

devices-step-install = Installerar den nya versionen
devices-step-check = Kontrollerar att den kan starta
devices-step-wait = Väntar på att köade prompter ska skickas
devices-step-restart = Byter version och startar om
devices-step-trial = Provar den nya versionen
devices-step-unknown = Pågår
devices-hub-step-check = Kontrollerar att den kan starta och öppna databasen
devices-hub-step-drain = Väntar på att pågående kommandon ska bli klara
devices-hub-step-restart = Byter version och startar om
devices-hub-step-trial = Provar den nya versionen (cirka 1 minut; om den inte kan starta återställs den tidigare versionen automatiskt)
devices-trial = Provar den nya versionen (om den inte kan starta återställs den tidigare versionen automatiskt)
devices-trial-for = Provar den nya versionen (cirka { $length }; om den inte kan starta återställs den tidigare versionen automatiskt)
devices-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minuter
}
devices-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekunder
}

## The cards

devices-hub-version-unknown = gasho-hub · okänd version
devices-version-unknown = okänd version
devices-not-connected-yet = Inte ansluten än
devices-this-device = Den här enheten
devices-last-seen = Senast ansluten
devices-queued = I kö

## What a card says when something is to be done about it

devices-lost-machine-note = Omstarten gjordes för över 2 minuter sedan, men arbetsservern går fortfarande inte att nå. Kontrollera arbetsserverns logg.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Omstarten gjordes för över 2 minuter sedan, men servern går fortfarande inte att nå. Kontrollera loggen på Gasho-serverns maskin.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Den här versionen kan inte uppdateras från Gasho. Uppdatera en gång med det här kommandot, så kan Gasho sköta uppdateringarna sedan.
devices-machine-install-to = Den här versionen kan inte uppdateras till { $version } från Gasho. Uppdatera en gång med det här kommandot, så kan Gasho sköta uppdateringarna sedan.
devices-hub-install = Den här versionen kan inte uppdateras från Gasho. Kör det här kommandot en gång, så kan Gasho sköta uppdateringarna sedan.
devices-cannot-update = Kan inte uppdateras från Gasho.
devices-update-failed = Kunde inte uppdatera till { $version } ({ $ago }). Inget har ändrats.
devices-rolled-back = { $from } startade inte, så { $to } återställdes automatiskt ({ $ago }).
devices-db-failed = Det har inte gått att skriva till databasen (hub.db) på { $elapsed } (senaste felet: { $ago }). Sidorna uppdateras och fungerar fortfarande, men under tiden sparas inga händelser, notiser eller åtgärder. Kontrollera ledigt diskutrymme på Gasho-serverns maskin och om det går att skriva till hub.db.
devices-codex-old = Äldre än { $version }, versionen som har testats med Gasho
devices-agy-missing = Hittar inte agy (lägg det i PATH eller peka ut det med GASHO_AGY_BIN)
devices-agy-needs-hub = Uppdatera Gasho-servern till { $version } eller senare för att använda agenten

## The menu of a card

devices-menu-update = Uppdatera till { $version }
devices-menu-revert = Återgå till { $version }
devices-unregister = Avregistrera

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Vill du uppdatera gasho-daemon på ”{ $name }” till { $version }?
devices-revert-machine-title = Vill du återgå till { $version } av gasho-daemon på ”{ $name }”?
devices-update-hub-title = Vill du uppdatera Gasho-servern till { $version }?
devices-revert-hub-title = Vill du återgå till { $version } på Gasho-servern?
devices-update-all-title = Vill du uppdatera { $count } objekt?
devices-update-all-title-to = Vill du uppdatera { $count } objekt till { $version }?
devices-update-run = Uppdatera
devices-revert-run = Återgå
devices-update-starting = Startar…
devices-changes-since = Visa vad som har ändrats sedan { $version } på GitHub
devices-changes-tip = Visa ändringarna på GitHub
devices-machine-switches = Byter till { $version }, som redan är installerad, och startar om gasho-daemon.
devices-machine-installs = Installerar { $version }, kontrollerar att den kan starta, byter sedan till den och startar om gasho-daemon. Om det inte fungerar ändras inget.
devices-machine-restart = Sessionerna fortsätter att köras. Under omstarten (cirka 10 sekunder) får Gasho ingen information från den här arbetsservern.
devices-machine-goes-back = Om den nya versionen inte startar som den ska (stannar inom { $length }) återställs den tidigare versionen automatiskt.
devices-inputs-wait = { $count ->
    [one] { $count } prompt väntar på att skickas. Bytet sker när den har skickats. Om den fortfarande väntar efter 5 minuter avbryts uppdateringen.
   *[other] { $count } prompter väntar på att skickas. Bytet sker när de har skickats. Om någon fortfarande väntar efter 5 minuter avbryts uppdateringen.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } prompt väntar på att skickas. Bytet sker när den har skickats. Om den fortfarande väntar efter 5 minuter avbryts uppdateringen av den här arbetsservern.
   *[other] { $count } prompter väntar på att skickas. Bytet sker när de har skickats. Om någon fortfarande väntar efter 5 minuter avbryts uppdateringen av den här arbetsservern.
}
devices-requests-wait = { $count ->
    [one] { $count } behörighetsbegäran väntar. Efter omstarten kan du inte svara på den från Gasho, så svara i terminalen eller den officiella appen.
   *[other] { $count } behörighetsbegäranden väntar. Efter omstarten kan du inte svara på dem från Gasho, så svara i terminalen eller den officiella appen.
}
devices-hub-switches = Byter till { $version }, som redan är installerad, och startar om Gasho-servern.
devices-hub-installs = Installerar { $version }, kontrollerar att den kan starta och öppna databasen (en kopia av den), byter sedan till den och startar om Gasho-servern. Om det inte fungerar ändras inget.
devices-hub-drains = Före omstarten väntar Gasho-servern på att pågående kommandon ska bli klara (till exempel att skicka till en session, starta en session eller installera ett tillägg). Under tiden tar den inte emot nya kommandon, och om de pågående inte är klara efter 2 minuter avbryts uppdateringen.
devices-hub-restart = Under omstarten (några sekunder) kan du inte ansluta till Gasho. Sessionerna fortsätter att köras på arbetsservrarna.
devices-hub-goes-back = Om den nya versionen inte startar som den ska (stannar inom 1 minut) återställs den tidigare versionen automatiskt.
devices-hub-reloads = Sidor som är öppna laddas om till den nya versionen när de är anslutna igen. En sida med ett oskickat utkast i meddelandefältet frågar innan den laddas om.
devices-update-all-note = De uppdateras uppifrån och ned. Sessionerna fortsätter att köras. Om du lämnar den här sidan uppdateras inte resten.

## Why an update did not go

devices-already-starting = Uppdateringen håller redan på att startas
devices-start-unconfirmed = Kunde inte bekräfta att uppdateringen har startat.
devices-start-failed = Kunde inte starta uppdateringen.
devices-start-failed-why = Kunde inte starta uppdateringen
devices-not-started = Kunde inte starta uppdateringen till { $version }. { $why }
devices-gave-up = Uppdateringen till { $version } var inte klar efter 10 minuter, så resten fortsatte utan att vänta på den.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Ändrar namnet som visas i enhetslistan och sidofältet. Alla enheter visar samma namn.
devices-rename-note = Ändrar namnet som visas i enhetslistan. Alla enheter visar samma namn.
devices-unregistering = Avregistrerar…
devices-unregister-this-title = Vill du avregistrera den här enheten?
devices-unregister-this-note = Det här är enheten du använder nu (”{ $name }”). När du avregistrerar den kommer du tillbaka till registreringssidan, och du kan inte använda Gasho här förrän du registrerar den igen.
devices-unregister-title = Vill du avregistrera { $device }?
devices-unregister-note = Den kan inte användas förrän den har registrerats igen.
devices-named = { $kind } ”{ $name }”
devices-kind-machine = arbetsservern
devices-kind-browser = webbläsaren

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Registrera en enhet
devices-tab-browser = Webbläsare
devices-tab-machine = Arbetsserver
devices-code-new = Hämta en kod
devices-code-issuing = Hämtar en kod…
devices-code-failed = Kunde inte hämta en kod.
devices-code-left = { $time } kvar
devices-code-expired = Koden har gått ut
devices-code-again = Hämta en ny kod
devices-register-browser = Öppna Gasho på den nya enheten och ange den här koden.
devices-register-machine = Kör det här kommandot på maskinen du vill registrera.
devices-register-copy = Kopiera registreringskoden

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code har avslutats i { $count } konversation. Du kan öppna den igen i Gasho från de tidigare konversationerna, till vänster om flikarna.
   *[other] Claude Code har avslutats i { $count } konversationer. Du kan öppna dem igen i Gasho från de tidigare konversationerna, till vänster om flikarna.
}
