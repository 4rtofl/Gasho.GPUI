# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = Aan de slag
setup-method = Manier van configureren
setup-method-note = Je kunt de serverconfiguratie op elk moment starten.
setup-quick = Snelle configuratie
setup-quick-note-mac = Configureert Gasho op deze Mac.
setup-quick-note-pc = Configureert Gasho op deze pc.
setup-servers = Serverconfiguratie
setup-servers-note = Maakt via SSH verbinding met je servers en configureert Gasho erop.
setup-have-server = Heb je al een Gasho-server?
setup-daemon-stopped = Daemon is niet actief
setup-daemon-not-ready = Daemon kon niet worden voorbereid.
setup-back = Terug naar configuratie

## The machines

setup-step-machines = Machines
setup-step-software = Overige software
setup-machines-title = Machines voor je agents
setup-machines-note = Voeg via SSH de machines toe waarop je agents gaan werken.
setup-machines-none = Geen machines gevonden waarmee je eerder verbinding hebt gemaakt.
setup-machine-add = Machine toevoegen
setup-os-unknown = Onbekend OS
setup-connecting = Verbinden…
setup-ssh-unreachable = Kan geen verbinding maken met { $host }. Controleer het adres en of daar een SSH-server actief is.
setup-next = Volgende

## Adding a machine

setup-add-title = Machine toevoegen
setup-add-name = Weergavenaam
setup-add-host = Hostnaam
setup-add-more = Geavanceerde instellingen
setup-add-port = Poort (optioneel)
setup-add = Toevoegen
setup-add-required = Voer een weergavenaam en een hostnaam in.
setup-port-invalid = Voer een poortnummer van 1 tot en met 65535 in.
setup-add-already = { $host } is al toegevoegd.

## Editing how a machine is connected to

setup-edit = Verbinding bewerken
setup-edit-user = Gebruikersnaam
setup-edit-address = Adres van de machine
setup-edit-port = Poort
setup-edit-rejoins = Na het opslaan wordt opnieuw verbinding gemaakt met de nieuwe gegevens.
setup-edit-required = Voer een gebruikersnaam en het adres van de machine in.
setup-edit-listed = { $host } staat al in de lijst.

## Connecting to a machine

setup-connect-title = Verbinden met de machine
setup-ssh-going = Verbinden via SSH…
setup-trust = Je maakt voor het eerst verbinding met deze machine. Controleer de vingerafdruk. Doorgaan met verbinden?
setup-trust-yes = Ja
setup-trust-no = Nee
setup-checking = Controleren…
setup-print-write = Vingerafdruk invoeren
setup-print-label = Vingerafdruk die je op de machine hebt opgezocht
setup-print-match = Vergelijken en verbinden
setup-print-required = Voer de vingerafdruk in.
setup-print-differs = De vingerafdrukken komen niet overeen.
setup-password = Wachtwoord
setup-connect = Verbinden
setup-password-required = Voer het wachtwoord in.
setup-password-wrong = Het wachtwoord is onjuist. Voer het opnieuw in.
setup-refused = Kon niet verbinden met een SSH-sleutel, en inloggen met een wachtwoord is niet toegestaan.
setup-refused-mac = Registreer de openbare sleutel van deze Mac op de machine en maak daarna opnieuw verbinding.
setup-refused-pc = Registreer de openbare sleutel van deze pc op de machine en maak daarna opnieuw verbinding.

## What is to be installed, before it is

setup-confirm-title = Installatie bevestigen
setup-confirm-daemon = Machines waarop Daemon wordt geïnstalleerd
setup-confirm-daemon-note = Daemon is een app die continu actief blijft, zodat Gasho de agents kan aansturen.
setup-confirm-windows = Daemon kan niet via SSH op Windows-machines worden geïnstalleerd.
setup-relay = Relayserver
setup-relay-note = Gasho heeft een relayserver nodig die alle Daemons samenbrengt.
setup-relay-windows = Op een Windows-machine installeer je de relayserver zelf. Open dit bestand op de gekozen machine. Sta daar in Windows Firewall TCP-poort 7742 toe, zodat andere machines verbinding kunnen maken.
setup-relay-windows-off = De relayserver draait niet op { $machine }. Open het gedownloade bestand op die machine en probeer het opnieuw.
setup-relay-best = Aanbevolen
setup-relay-find = Machines zoeken
setup-relay-none = Geen machines gevonden.
setup-install = Installeren
setup-terminal-run = Voer deze opdracht uit in een terminal op { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Overige software installeren
setup-software-none = Je hebt minstens één van deze nodig: Claude Code, Codex, Antigravity of Qwen Code.
setup-install-all = Op alle installeren
setup-login = Inloggen
setup-git-set = Instellen
setup-choose-machine = Machine kiezen voor { $product }
setup-do-install = Installeren op { $machine }
setup-do-login = Inloggen op { $machine }
setup-do-git = Instellen op { $machine }
setup-waiting = Wacht
setup-installing = Installeren…
setup-failed = Mislukt
setup-logged-in = Ingelogd
setup-git-done = Ingesteld
setup-optional = Optioneel
setup-left = { $count ->
    [one] Nog { $count } machine
   *[other] Nog { $count } machines
}
setup-installing-on = Installeren op { $machines }…
setup-core-installing = Relayserver en Daemon installeren…
setup-not-installed = Installeren op { $machine } mislukt: { $product }
setup-relay-unreachable = Kan geen verbinding maken met { $host }. Controleer het adres en of de relayserver actief is.
setup-relay-shut-out = De relayserver op { $host } accepteert geen verbindingen via Tailscale. Voeg op die machine GASHO_ALLOW_NETS=lan,tailscale toe aan ~/.config/gasho/hub.env en start gasho-hub opnieuw.
setup-relay-another = { $server } is niet de gekozen relayserver. Controleer het adres.
setup-daemon-left = Kan de registratie van Daemon op { $machine } niet intrekken. Stop Daemon daar in een terminal.
setup-open = Gasho openen
setup-quick-title-mac = Gasho op deze Mac
setup-quick-title-pc = Gasho op deze pc
setup-quick-installing-mac = Installeren op deze Mac…
setup-quick-installing-pc = Installeren op deze pc…
setup-quick-agent = Een agent installeren
setup-quick-failed = { $count ->
    [one] { $count } onderdeel kon niet worden geïnstalleerd
   *[other] { $count } onderdelen konden niet worden geïnstalleerd
}

## The terms agreed to before a product is installed

setup-terms-title = { $product } installeren
setup-terms-note = Door te installeren ga je akkoord met deze voorwaarden.
setup-terms-on = Installeren op: { $machines }
setup-terms-use = Gebruiksvoorwaarden
setup-terms-commercial = Commerciële voorwaarden
setup-terms-consumer = Consumentenvoorwaarden
setup-terms-open = { $terms } van { $maker } openen
setup-agree = Akkoord en installeren

## Logging in, and Git

setup-login-title = Inloggen bij { $product } op { $machine }
setup-quick-login = Inloggen bij { $product }
setup-login-next = Daarna log je in op { $machines }.
setup-git-title = Git instellen
setup-git-note = Deze naam en dit e-mailadres worden in je commits vastgelegd.
setup-git-on = Machines: { $machines }
setup-git-name = Naam
setup-git-email = E-mailadres
setup-git-required = Voer een naam en een e-mailadres in.
setup-git-email-invalid = Controleer de notatie van het e-mailadres.

## The server the person has already

setup-hub-title = Verbinden met een relayserver
setup-hub-address = Adres van de relayserver
setup-hub-required = Voer het adres van de relayserver in.
setup-hub-invalid = Controleer de notatie van het adres.
