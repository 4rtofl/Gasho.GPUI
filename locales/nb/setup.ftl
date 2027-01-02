# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = Kom i gang
setup-method = Oppsettsmetode
setup-method-note = Du kan starte serveroppsettet når som helst.
setup-quick = Hurtigoppsett
setup-quick-note-mac = Setter opp Gasho på denne Mac-en.
setup-quick-note-pc = Setter opp Gasho på denne PC-en.
setup-servers = Serveroppsett
setup-servers-note = Kobler til serverne dine via SSH og setter opp Gasho på dem.
setup-have-server = Har du allerede en Gasho-server?
setup-daemon-stopped = Daemon kjører ikke
setup-daemon-not-ready = Kunne ikke gjøre Daemon klar.
setup-back = Tilbake til oppsettet

## The machines

setup-step-machines = Maskiner
setup-step-software = Annen programvare
setup-machines-title = Maskiner for agentene dine
setup-machines-note = Legg til maskinene agentene dine skal jobbe på, via SSH.
setup-machines-none = Fant ingen maskiner du har vært koblet til før.
setup-machine-add = Legg til maskin
setup-os-unknown = Ukjent OS
setup-connecting = Kobler til
setup-ssh-unreachable = Kan ikke koble til { $host }. Sjekk adressen og at en SSH-server kjører der.
setup-next = Neste

## Adding a machine

setup-add-title = Legg til maskin
setup-add-name = Visningsnavn
setup-add-host = Vertsnavn
setup-add-more = Avanserte innstillinger
setup-add-port = Port (valgfritt)
setup-add = Legg til
setup-add-required = Skriv inn et visningsnavn og et vertsnavn.
setup-port-invalid = Skriv inn et portnummer fra 1 til 65535.
setup-add-already = { $host } er allerede lagt til.

## Editing how a machine is connected to

setup-edit = Rediger tilkoblingen
setup-edit-user = Brukernavn
setup-edit-address = Adressen til maskinen
setup-edit-port = Port
setup-edit-rejoins = Når du lagrer, kobles det til på nytt med de nye opplysningene.
setup-edit-required = Skriv inn et brukernavn og adressen til maskinen.
setup-edit-listed = { $host } er allerede på listen.

## Connecting to a machine

setup-connect-title = Koble til maskinen
setup-ssh-going = Kobler til via SSH …
setup-trust = Det er første gang du kobler til denne maskinen. Sjekk fingeravtrykket. Vil du fortsette?
setup-trust-yes = Ja
setup-trust-no = Nei
setup-checking = Sjekker
setup-print-write = Skriv inn fingeravtrykket
setup-print-label = Fingeravtrykket du fant på maskinen
setup-print-match = Sammenlign og koble til
setup-print-required = Skriv inn fingeravtrykket.
setup-print-differs = Fingeravtrykkene stemmer ikke overens.
setup-password = Passord
setup-connect = Koble til
setup-password-required = Skriv inn passordet.
setup-password-wrong = Passordet er feil. Skriv det inn på nytt.
setup-refused = Kunne ikke koble til med en SSH-nøkkel, og innlogging med passord er ikke tillatt.
setup-refused-mac = Registrer den offentlige nøkkelen til denne Mac-en på maskinen, og koble til på nytt.
setup-refused-pc = Registrer den offentlige nøkkelen til denne PC-en på maskinen, og koble til på nytt.

## What is to be installed, before it is

setup-confirm-title = Bekreft installasjonen
setup-confirm-daemon = Maskiner Daemon skal installeres på
setup-confirm-daemon-note = Daemon er en app som kjører hele tiden, slik at Gasho kan styre agentene.
setup-confirm-windows = Daemon kan ikke installeres på Windows-maskiner via SSH.
setup-relay = Reléserver
setup-relay-note = Gasho trenger en reléserver som samler alle Daemon-ene.
setup-relay-windows = På en Windows-maskin installerer du reléserveren selv. Åpne denne filen på den valgte maskinen. For at andre maskiner skal kunne koble til, må du tillate TCP-port 7742 i Windows-brannmuren der.
setup-relay-windows-off = Reléserveren kjører ikke på { $machine }. Åpne den nedlastede filen på den maskinen, og prøv igjen.
setup-relay-best = Anbefalt
setup-relay-find = Søk etter maskiner
setup-relay-none = Fant ingen maskiner.
setup-install = Installer
setup-terminal-run = Kjør denne kommandoen i en terminal på { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Installer annen programvare
setup-software-none = Du trenger minst én av disse: Claude Code, Codex, Antigravity eller Qwen Code.
setup-install-all = Installer på alle
setup-login = Logg inn
setup-git-set = Konfigurer
setup-choose-machine = Velg en maskin for { $product }
setup-do-install = Installer på { $machine }
setup-do-login = Logg inn på { $machine }
setup-do-git = Konfigurer på { $machine }
setup-waiting = Venter
setup-installing = Installerer
setup-failed = Mislyktes
setup-logged-in = Logget inn
setup-git-done = Konfigurert
setup-optional = Valgfritt
setup-left = { $count ->
    [one] { $count } maskin igjen
   *[other] { $count } maskiner igjen
}
setup-installing-on = Installerer på { $machines }
setup-core-installing = Installerer reléserveren og Daemon
setup-not-installed = Kunne ikke installere på { $machine }: { $product }
setup-relay-unreachable = Kan ikke koble til { $host }. Sjekk adressen og at reléserveren kjører.
setup-relay-shut-out = Reléserveren på { $host } godtar ikke tilkoblinger fra Tailscale. Legg til GASHO_ALLOW_NETS=lan,tailscale i ~/.config/gasho/hub.env på den maskinen, og start gasho-hub på nytt.
setup-relay-another = { $server } er ikke den valgte reléserveren. Sjekk adressen.
setup-daemon-left = Kunne ikke avregistrere Daemon på { $machine }. Stopp Daemon i en terminal der.
setup-open = Åpne Gasho
setup-quick-title-mac = Gasho på denne Mac-en
setup-quick-title-pc = Gasho på denne PC-en
setup-quick-installing-mac = Installerer på denne Mac-en…
setup-quick-installing-pc = Installerer på denne PC-en…
setup-quick-agent = Installer en agent
setup-quick-failed = { $count ->
    [one] Kunne ikke installere { $count } element
   *[other] Kunne ikke installere { $count } elementer
}

## The terms agreed to before a product is installed

setup-terms-title = Installer { $product }
setup-terms-note = Når du installerer, godtar du disse vilkårene.
setup-terms-on = Installeres på: { $machines }
setup-terms-use = Bruksvilkår
setup-terms-commercial = Kommersielle vilkår
setup-terms-consumer = Forbrukervilkår
setup-terms-open = Åpne { $terms } ({ $maker })
setup-agree = Godta og installer

## Logging in, and Git

setup-login-title = Logg inn på { $product } på { $machine }
setup-quick-login = Logg inn på { $product }
setup-login-next = Deretter logger du inn på { $machines }.
setup-git-title = Konfigurer Git
setup-git-note = Navnet og e-postadressen lagres i commitsene dine.
setup-git-on = Maskiner: { $machines }
setup-git-name = Navn
setup-git-email = E-postadresse
setup-git-required = Skriv inn et navn og en e-postadresse.
setup-git-email-invalid = Sjekk formatet på e-postadressen.

## The server the person has already

setup-hub-title = Koble til en reléserver
setup-hub-address = Adressen til reléserveren
setup-hub-required = Skriv inn adressen til reléserveren.
setup-hub-invalid = Sjekk formatet på adressen.
