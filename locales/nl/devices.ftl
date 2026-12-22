# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Apparaten
devices-machines = Werkservers
devices-browsers = Browsers
devices-add-machine = Werkserver registreren
devices-add-browser = Browser registreren
devices-shown-once-connected = Zichtbaar zodra er verbinding is met de Gasho-server.
devices-no-machines = Nog geen werkservers
devices-no-senju = Nog geen Senju

## The sentence at the top, and what it offers

devices-see-changes = Wijzigingen bekijken
devices-update-all = Alles bijwerken ({ $count })
devices-updating-all = Bijwerken ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Bijwerken naar { $version }
devices-lost-machine = { $name } is niet bereikbaar
devices-lost-machine-latin = { $name } is niet bereikbaar
devices-lost-machine-since = Meer dan 2 minuten geleden opnieuw gestart
devices-lost-hub = De Gasho-server is niet bereikbaar
devices-lost-hub-since = Meer dan 2 minuten geleden opnieuw gestart
devices-offline = Niet verbonden met de Gasho-server
devices-offline-note = De huidige status verschijnt zodra er weer verbinding is
devices-some-not-updated = Niet alles kon worden bijgewerkt
devices-some-not-updated-to = Niet alles kon worden bijgewerkt naar { $version }
devices-still-previous = { $count ->
    [one] { $count } staat nog op de vorige versie
   *[other] { $count } staan nog op de vorige versie
}
devices-not-logged-in = Niet ingelogd bij { $agent }
devices-not-logged-in-note = Kan { $agent } niet gebruiken op { $machine }
devices-db-failing = De Gasho-server kan niet naar de database schrijven
devices-db-failing-note = Gebeurtenissen, meldingen en acties worden intussen niet vastgelegd
devices-checking = Zoeken naar de nieuwste versies
devices-update-out = { $version } is beschikbaar
devices-can-update = Bij te werken: { $names }
devices-update-by-command = Bijwerken met een opdracht op de machine zelf: { $names }
devices-machine-count = { $count ->
    [one] { $count } werkserver
   *[other] { $count } werkservers
}
devices-updated-to = Bijgewerkt naar { $version }
devices-does-not-check = Deze Gasho-server zoekt niet naar de nieuwste versies
devices-check-failed = Kon niet naar de nieuwste versies zoeken
devices-latest-unknown = De nieuwste versies zijn nog niet bekend
devices-all-latest = Alles is up-to-date
devices-checked = Laatst gecontroleerd: { $ago }
devices-check-now = Nu controleren

## The steps of an update

devices-step-install = De nieuwe versie wordt geïnstalleerd
devices-step-check = Controleren of de nieuwe versie kan starten
devices-step-wait = Wachten tot de prompts in de wachtrij zijn verstuurd
devices-step-restart = Overschakelen en opnieuw starten
devices-step-trial = De nieuwe versie wordt getest
devices-step-unknown = Bezig
devices-hub-step-check = Controleren of de nieuwe versie kan starten en de database kan openen
devices-hub-step-drain = Wachten tot lopende opdrachten klaar zijn
devices-hub-step-restart = Overschakelen en opnieuw starten
devices-hub-step-trial = De nieuwe versie wordt getest (ongeveer 1 minuut; als die niet kan starten, komt de vorige versie automatisch terug)
devices-trial = De nieuwe versie wordt getest (als die niet kan starten, komt de vorige versie automatisch terug)
devices-trial-for = De nieuwe versie wordt getest (ongeveer { $length }; als die niet kan starten, komt de vorige versie automatisch terug)
devices-minutes = { $count ->
    [one] { $count } minuut
   *[other] { $count } minuten
}
devices-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } seconden
}

## The cards

devices-hub-version-unknown = gasho-hub · versie onbekend
devices-version-unknown = versie onbekend
devices-not-connected-yet = Nog niet verbonden
devices-this-device = Dit apparaat
devices-last-seen = Laatst verbonden
devices-queued = In wachtrij

## What a card says when something is to be done about it

devices-lost-machine-note = Meer dan 2 minuten geleden opnieuw gestart en nog steeds niet bereikbaar. Bekijk het logboek van de werkserver.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Meer dan 2 minuten geleden opnieuw gestart en nog steeds niet bereikbaar. Bekijk het logboek op de machine van de Gasho-server.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Deze versie kan niet vanuit Gasho worden bijgewerkt. Werk één keer bij met deze opdracht, daarna kan Gasho het zelf.
devices-machine-install-to = Deze versie kan niet vanuit Gasho worden bijgewerkt naar { $version }. Werk één keer bij met deze opdracht, daarna kan Gasho het zelf.
devices-hub-install = Deze versie kan niet vanuit Gasho worden bijgewerkt. Voer deze opdracht één keer uit, daarna kan Gasho het zelf.
devices-cannot-update = Bijwerken vanuit Gasho is niet mogelijk.
devices-update-failed = Bijwerken naar { $version } is niet gelukt ({ $ago }). Er is niets gewijzigd.
devices-rolled-back = { $from } startte niet, dus { $to } is automatisch teruggezet ({ $ago }).
devices-db-failed = Er kan al { $elapsed } niet naar de database (hub.db) worden geschreven (laatste fout: { $ago }). De schermen worden nog bijgewerkt en blijven werken, maar gebeurtenissen, meldingen en acties worden intussen niet vastgelegd. Controleer op de machine van de Gasho-server de vrije schijfruimte en of er naar hub.db kan worden geschreven.
devices-codex-old = Ouder dan { $version }, de versie die met Gasho is getest
devices-agy-missing = Kan agy niet vinden (zet het in het PATH of laat GASHO_AGY_BIN ernaar verwijzen)
devices-agy-needs-hub = Werk de Gasho-server bij naar { $version } of later om dit te gebruiken

## The menu of a card

devices-menu-update = Bijwerken naar { $version }
devices-menu-revert = Terugzetten naar { $version }
devices-unregister = Registratie intrekken

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = gasho-daemon op “{ $name }” bijwerken naar { $version }?
devices-revert-machine-title = gasho-daemon op “{ $name }” terugzetten naar { $version }?
devices-update-hub-title = Gasho-server bijwerken naar { $version }?
devices-revert-hub-title = Gasho-server terugzetten naar { $version }?
devices-update-all-title = { $count ->
    [one] { $count } onderdeel bijwerken?
   *[other] { $count } onderdelen bijwerken?
}
devices-update-all-title-to = { $count ->
    [one] { $count } onderdeel bijwerken naar { $version }?
   *[other] { $count } onderdelen bijwerken naar { $version }?
}
devices-update-run = Bijwerken
devices-revert-run = Terugzetten
devices-update-starting = Starten…
devices-changes-since = Bekijk op GitHub wat er sinds { $version } is gewijzigd
devices-changes-tip = Wijzigingen bekijken op GitHub
devices-machine-switches = Schakelt over naar de al geïnstalleerde { $version } en start gasho-daemon opnieuw.
devices-machine-installs = Installeert { $version }, controleert of die kan starten, schakelt dan over en start gasho-daemon opnieuw. Als dat niet lukt, verandert er niets.
devices-machine-restart = Sessies blijven draaien. Tijdens het herstarten (ongeveer 10 seconden) krijgt Gasho niets door van deze werkserver.
devices-machine-goes-back = Als de nieuwe versie niet goed start (binnen { $length } stopt), komt de vorige versie automatisch terug.
devices-inputs-wait = { $count ->
    [one] Er wacht { $count } prompt om verstuurd te worden. Pas daarna wordt overgeschakeld. Als de prompt na 5 minuten nog steeds wacht, wordt de update geannuleerd.
   *[other] Er wachten { $count } prompts om verstuurd te worden. Pas daarna wordt overgeschakeld. Als er na 5 minuten nog steeds prompts wachten, wordt de update geannuleerd.
}
devices-inputs-wait-one = { $count ->
    [one] Er wacht { $count } prompt om verstuurd te worden. Pas daarna wordt overgeschakeld. Als de prompt na 5 minuten nog steeds wacht, wordt de update van deze werkserver geannuleerd.
   *[other] Er wachten { $count } prompts om verstuurd te worden. Pas daarna wordt overgeschakeld. Als er na 5 minuten nog steeds prompts wachten, wordt de update van deze werkserver geannuleerd.
}
devices-requests-wait = { $count ->
    [one] Er wacht { $count } toestemmingsverzoek. Na het herstarten kun je het niet meer vanuit Gasho beantwoorden, dus doe dat in de terminal of de officiële app.
   *[other] Er wachten { $count } toestemmingsverzoeken. Na het herstarten kun je ze niet meer vanuit Gasho beantwoorden, dus doe dat in de terminal of de officiële app.
}
devices-hub-switches = Schakelt over naar de al geïnstalleerde { $version } en start de Gasho-server opnieuw.
devices-hub-installs = Installeert { $version }, controleert of die kan starten en (een kopie van) de database kan openen, schakelt dan over en start de Gasho-server opnieuw. Als dat niet lukt, verandert er niets.
devices-hub-drains = Vóór het herstarten wacht de server tot lopende opdrachten klaar zijn (versturen naar een sessie, een sessie starten, een plug-in toevoegen enzovoort). Intussen neemt hij geen nieuwe opdrachten aan, en als ze na 2 minuten nog niet klaar zijn, wordt de update geannuleerd.
devices-hub-restart = Tijdens het herstarten (een paar seconden) kun je geen verbinding maken met Gasho. Sessies blijven draaien op de werkservers.
devices-hub-goes-back = Als de nieuwe versie niet goed start (binnen 1 minuut stopt), komt de vorige versie automatisch terug.
devices-hub-reloads = Geopende pagina’s laden de nieuwe schermen zodra er weer verbinding is. Een pagina met niet-verstuurde tekst in het berichtveld vraagt het eerst.
devices-update-all-note = Ze worden van boven naar beneden bijgewerkt. Sessies blijven draaien. Als je dit scherm verlaat, wordt de rest niet bijgewerkt.

## Why an update did not go

devices-already-starting = De update wordt al gestart
devices-start-unconfirmed = Kon niet bevestigen dat de update is gestart.
devices-start-failed = Kon de update niet starten.
devices-start-failed-why = Kon de update niet starten
devices-not-started = Kon de update naar { $version } niet starten. { $why }
devices-gave-up = De update naar { $version } was na 10 minuten nog niet klaar, dus de rest is zonder te wachten doorgegaan.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Wijzigt de naam in de lijst met apparaten en in de zijbalk. Elk apparaat toont dezelfde naam.
devices-rename-note = Wijzigt de naam in de lijst met apparaten. Elk apparaat toont dezelfde naam.
devices-unregistering = Intrekken…
devices-unregister-this-title = Registratie van dit apparaat intrekken?
devices-unregister-this-note = Dit is het apparaat dat je nu gebruikt (“{ $name }”). Als je de registratie intrekt, ga je terug naar het registratiescherm en kun je Gasho hier pas weer gebruiken als je opnieuw registreert.
devices-unregister-title = Registratie van { $device } intrekken?
devices-unregister-note = Daarna is gebruik pas weer mogelijk na een nieuwe registratie.
devices-named = { $kind } “{ $name }”
devices-kind-machine = werkserver
devices-kind-browser = browser

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Apparaat registreren
devices-tab-browser = Browser
devices-tab-machine = Werkserver
devices-code-new = Code ophalen
devices-code-issuing = Code ophalen…
devices-code-failed = Kon geen code ophalen.
devices-code-left = nog { $time }
devices-code-expired = Verlopen
devices-code-again = Nieuwe code ophalen
devices-register-browser = Open Gasho op het nieuwe apparaat en voer deze code in.
devices-register-machine = Voer deze opdracht uit op de machine die je wilt registreren.
devices-register-copy = Registratiecode kopiëren

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code is beëindigd in { $count } gesprek. Je kunt het in Gasho heropenen via de eerdere gesprekken, links van de tabbladen.
   *[other] Claude Code is beëindigd in { $count } gesprekken. Je kunt ze in Gasho heropenen via de eerdere gesprekken, links van de tabbladen.
}
