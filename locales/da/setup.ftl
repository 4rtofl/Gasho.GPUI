# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = Kom i gang
setup-method = Opsætningsmetode
setup-method-note = Du kan starte serveropsætningen når som helst.
setup-quick = Hurtig opsætning
setup-quick-note-mac = Sætter Gasho op på denne Mac.
setup-quick-note-pc = Sætter Gasho op på denne pc.
setup-servers = Serveropsætning
setup-servers-note = Opretter forbindelse til dine servere via SSH og sætter Gasho op på dem.
setup-have-server = Har du allerede en Gasho-server?
setup-daemon-stopped = Daemon kører ikke
setup-daemon-not-ready = Kunne ikke gøre Daemon klar.
setup-back = Tilbage til opsætningen

## The machines

setup-step-machines = Maskiner
setup-step-software = Anden software
setup-machines-title = Maskiner til dine agenter
setup-machines-note = Tilføj via SSH de maskiner, dine agenter skal arbejde på.
setup-machines-none = Der blev ikke fundet nogen maskiner, du har haft forbindelse til.
setup-machine-add = Tilføj en maskine
setup-os-unknown = Ukendt OS
setup-connecting = Opretter forbindelse
setup-ssh-unreachable = Kan ikke oprette forbindelse til { $host }. Tjek adressen, og at der kører en SSH-server på maskinen.
setup-next = Næste

## Adding a machine

setup-add-title = Tilføj en maskine
setup-add-name = Visningsnavn
setup-add-host = Værtsnavn
setup-add-more = Avancerede indstillinger
setup-add-port = Port (valgfrit)
setup-add = Tilføj
setup-add-required = Indtast et visningsnavn og et værtsnavn.
setup-port-invalid = Indtast et portnummer fra 1 til 65535.
setup-add-already = { $host } er allerede tilføjet.

## Editing how a machine is connected to

setup-edit = Rediger forbindelsen
setup-edit-user = Brugernavn
setup-edit-address = Maskinens adresse
setup-edit-port = Port
setup-edit-rejoins = Når du gemmer, oprettes forbindelsen igen med de nye oplysninger.
setup-edit-required = Indtast et brugernavn og maskinens adresse.
setup-edit-listed = { $host } er allerede på listen.

## Connecting to a machine

setup-connect-title = Opret forbindelse til maskinen
setup-ssh-going = Opretter forbindelse via SSH…
setup-trust = Det er første gang, du opretter forbindelse til denne maskine. Tjek fingeraftrykket. Vil du fortsætte?
setup-trust-yes = Ja
setup-trust-no = Nej
setup-checking = Tjekker
setup-print-write = Indtast fingeraftrykket
setup-print-label = Fingeraftryk, du har fundet på maskinen
setup-print-match = Sammenlign og opret forbindelse
setup-print-required = Indtast fingeraftrykket.
setup-print-differs = Fingeraftrykkene stemmer ikke overens.
setup-password = Adgangskode
setup-connect = Opret forbindelse
setup-password-required = Indtast adgangskoden.
setup-password-wrong = Adgangskoden er forkert. Indtast den igen.
setup-refused = Kunne ikke oprette forbindelse med en SSH-nøgle, og login med adgangskode er ikke tilladt.
setup-refused-mac = Registrer denne Macs offentlige nøgle på maskinen, og opret forbindelse igen.
setup-refused-pc = Registrer denne pc’s offentlige nøgle på maskinen, og opret forbindelse igen.

## What is to be installed, before it is

setup-confirm-title = Bekræft installationen
setup-confirm-daemon = Maskiner, som Daemon skal installeres på
setup-confirm-daemon-note = Daemon er en app, der kører hele tiden, så Gasho kan styre agenterne.
setup-confirm-windows = Daemon kan ikke installeres på Windows-maskiner via SSH.
setup-relay = Relæserver
setup-relay-note = Gasho kræver en relæserver, der samler alle Daemons.
setup-relay-windows = På en Windows-maskine installerer du selv relæserveren. Åbn denne fil på den valgte maskine. Hvis andre maskiner skal kunne oprette forbindelse, skal du tillade TCP-port 7742 i Windows Firewall på den.
setup-relay-windows-off = Relæserveren kører ikke på { $machine }. Åbn den hentede fil på maskinen, og prøv igen.
setup-relay-best = Anbefalet
setup-relay-find = Søg efter maskiner
setup-relay-none = Ingen maskiner fundet.
setup-install = Installer
setup-terminal-run = Kør denne kommando i en terminal på { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Installer anden software
setup-software-none = Du skal bruge mindst én af disse: Claude Code, Codex, Antigravity eller Qwen Code.
setup-install-all = Installer på alle
setup-login = Log ind
setup-git-set = Konfigurer
setup-choose-machine = Vælg en maskine til { $product }
setup-do-install = Installer på { $machine }
setup-do-login = Log ind på { $machine }
setup-do-git = Konfigurer på { $machine }
setup-waiting = Venter
setup-installing = Installerer
setup-failed = Mislykkedes
setup-logged-in = Logget ind
setup-git-done = Konfigureret
setup-optional = Valgfrit
setup-left = { $count ->
    [one] { $count } maskine tilbage
   *[other] { $count } maskiner tilbage
}
setup-installing-on = Installerer på { $machines }
setup-core-installing = Installerer relæserveren og Daemon
setup-not-installed = Kunne ikke installere på { $machine }: { $product }
setup-relay-unreachable = Kan ikke oprette forbindelse til { $host }. Tjek adressen, og at relæserveren kører.
setup-relay-shut-out = Relæserveren på { $host } accepterer ikke forbindelser fra Tailscale. Føj GASHO_ALLOW_NETS=lan,tailscale til ~/.config/gasho/hub.env på den maskine, og genstart gasho-hub.
setup-relay-another = { $server } er ikke den valgte relæserver. Tjek adressen.
setup-daemon-left = Daemon på { $machine } kunne ikke afregistreres. Stop Daemon i en terminal dér.
setup-open = Åbn Gasho
setup-quick-title-mac = Gasho på denne Mac
setup-quick-title-pc = Gasho på denne pc
setup-quick-installing-mac = Installerer på denne Mac…
setup-quick-installing-pc = Installerer på denne pc…
setup-quick-agent = Installer en agent
setup-quick-failed = { $count ->
    [one] Kunne ikke installere { $count } element
   *[other] Kunne ikke installere { $count } elementer
}

## The terms agreed to before a product is installed

setup-terms-title = Installer { $product }
setup-terms-note = Når du installerer, accepterer du disse vilkår.
setup-terms-on = Installeres på: { $machines }
setup-terms-use = Vilkår for brug
setup-terms-commercial = Kommercielle vilkår
setup-terms-consumer = Forbrugervilkår
setup-terms-open = Åbn { $terms } ({ $maker })
setup-agree = Acceptér og installer

## Logging in, and Git

setup-login-title = Log ind på { $product } på { $machine }
setup-quick-login = Log ind på { $product }
setup-login-next = Derefter logger du ind på { $machines }.
setup-git-title = Konfigurer Git
setup-git-note = Navnet og e-mailadressen gemmes i dine commits.
setup-git-on = Maskiner: { $machines }
setup-git-name = Navn
setup-git-email = E-mailadresse
setup-git-required = Indtast et navn og en e-mailadresse.
setup-git-email-invalid = Tjek e-mailadressens format.

## The server the person has already

setup-hub-title = Opret forbindelse til en relæserver
setup-hub-address = Relæserverens adresse
setup-hub-required = Indtast relæserverens adresse.
setup-hub-invalid = Tjek adressens format.
