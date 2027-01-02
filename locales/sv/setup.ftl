# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = Kom igång
setup-method = Konfigurationssätt
setup-method-note = Du kan starta serverkonfigurationen när som helst.
setup-quick = Snabbkonfiguration
setup-quick-note-mac = Konfigurerar Gasho på den här Mac-datorn.
setup-quick-note-pc = Konfigurerar Gasho på den här datorn.
setup-servers = Serverkonfiguration
setup-servers-note = Ansluter till dina servrar via SSH och konfigurerar Gasho på dem.
setup-have-server = Har du redan en Gasho-server?
setup-daemon-stopped = Daemon körs inte
setup-daemon-not-ready = Kunde inte förbereda Daemon.
setup-back = Tillbaka till konfigurationen

## The machines

setup-step-machines = Maskiner
setup-step-software = Övrig programvara
setup-machines-title = Maskiner för dina agenter
setup-machines-note = Lägg till maskinerna som dina agenter ska arbeta på, via SSH.
setup-machines-none = Hittade inga maskiner som du har varit ansluten till.
setup-machine-add = Lägg till en maskin
setup-os-unknown = Okänt OS
setup-connecting = Ansluter
setup-ssh-unreachable = Kan inte ansluta till { $host }. Kontrollera adressen och att en SSH-server körs där.
setup-next = Nästa

## Adding a machine

setup-add-title = Lägg till en maskin
setup-add-name = Visningsnamn
setup-add-host = Värdnamn
setup-add-more = Avancerade inställningar
setup-add-port = Port (valfritt)
setup-add = Lägg till
setup-add-required = Ange ett visningsnamn och ett värdnamn.
setup-port-invalid = Ange ett portnummer från 1 till 65535.
setup-add-already = { $host } har redan lagts till.

## Editing how a machine is connected to

setup-edit = Redigera anslutningen
setup-edit-user = Användarnamn
setup-edit-address = Maskinens adress
setup-edit-port = Port
setup-edit-rejoins = När du sparar görs en ny anslutning med de nya uppgifterna.
setup-edit-required = Ange ett användarnamn och maskinens adress.
setup-edit-listed = { $host } finns redan i listan.

## Connecting to a machine

setup-connect-title = Anslut till maskinen
setup-ssh-going = Ansluter via SSH…
setup-trust = Det är första gången du ansluter till den här maskinen. Kontrollera fingeravtrycket. Vill du fortsätta?
setup-trust-yes = Ja
setup-trust-no = Nej
setup-checking = Kontrollerar
setup-print-write = Ange fingeravtrycket
setup-print-label = Fingeravtrycket du tog fram på maskinen
setup-print-match = Jämför och anslut
setup-print-required = Ange fingeravtrycket.
setup-print-differs = Fingeravtrycken stämmer inte överens.
setup-password = Lösenord
setup-connect = Anslut
setup-password-required = Ange lösenordet.
setup-password-wrong = Fel lösenord. Ange det igen.
setup-refused = Kunde inte ansluta med en SSH-nyckel, och inloggning med lösenord är inte tillåten.
setup-refused-mac = Registrera den här Mac-datorns publika nyckel på maskinen och anslut sedan igen.
setup-refused-pc = Registrera den här datorns publika nyckel på maskinen och anslut sedan igen.

## What is to be installed, before it is

setup-confirm-title = Bekräfta installationen
setup-confirm-daemon = Maskiner som Daemon ska installeras på
setup-confirm-daemon-note = Daemon är en app som alltid är igång så att Gasho kan styra agenterna.
setup-confirm-windows = Daemon kan inte installeras på Windows-maskiner via SSH.
setup-relay = Reläserver
setup-relay-note = Gasho behöver en reläserver som samlar alla Daemon.
setup-relay-windows = På en Windows-maskin installerar du reläservern själv. Öppna den här filen på den valda maskinen. För att andra maskiner ska kunna ansluta behöver du tillåta TCP-port 7742 i Windows-brandväggen där.
setup-relay-windows-off = Reläservern körs inte på { $machine }. Öppna den hämtade filen på den maskinen och försök igen.
setup-relay-best = Rekommenderas
setup-relay-find = Sök maskiner
setup-relay-none = Hittade inga maskiner.
setup-install = Installera
setup-terminal-run = Kör det här kommandot i en terminal på { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Installera övrig programvara
setup-software-none = Du behöver minst en av dessa: Claude Code, Codex, Antigravity eller Qwen Code.
setup-install-all = Installera på alla
setup-login = Logga in
setup-git-set = Konfigurera
setup-choose-machine = Välj en maskin för { $product }
setup-do-install = Installera på { $machine }
setup-do-login = Logga in på { $machine }
setup-do-git = Konfigurera på { $machine }
setup-waiting = Väntar
setup-installing = Installerar
setup-failed = Misslyckades
setup-logged-in = Inloggad
setup-git-done = Konfigurerat
setup-optional = Valfritt
setup-left = { $count ->
    [one] { $count } maskin kvar
   *[other] { $count } maskiner kvar
}
setup-installing-on = Installerar på { $machines }
setup-core-installing = Installerar reläservern och Daemon
setup-not-installed = Kunde inte installera på { $machine }: { $product }
setup-relay-unreachable = Kan inte ansluta till { $host }. Kontrollera adressen och att reläservern är igång.
setup-relay-shut-out = Reläservern på { $host } tar inte emot anslutningar från Tailscale. Lägg till GASHO_ALLOW_NETS=lan,tailscale i ~/.config/gasho/hub.env på den maskinen och starta om gasho-hub.
setup-relay-another = { $server } är inte den valda reläservern. Kontrollera adressen.
setup-daemon-left = Det gick inte att avregistrera Daemon på { $machine }. Stoppa Daemon i en terminal där.
setup-open = Öppna Gasho
setup-quick-title-mac = Gasho på den här Mac-datorn
setup-quick-title-pc = Gasho på den här datorn
setup-quick-installing-mac = Installerar på den här Mac-datorn…
setup-quick-installing-pc = Installerar på den här datorn…
setup-quick-agent = Installera en agent
setup-quick-failed = { $count ->
    [one] Kunde inte installera { $count } objekt
   *[other] Kunde inte installera { $count } objekt
}

## The terms agreed to before a product is installed

setup-terms-title = Installera { $product }
setup-terms-note = Genom att installera godkänner du de här villkoren.
setup-terms-on = Installeras på: { $machines }
setup-terms-use = Användarvillkor
setup-terms-commercial = Kommersiella villkor
setup-terms-consumer = Konsumentvillkor
setup-terms-open = Öppna { $terms } ({ $maker })
setup-agree = Godkänn och installera

## Logging in, and Git

setup-login-title = Logga in i { $product } på { $machine }
setup-quick-login = Logga in i { $product }
setup-login-next = Därefter loggar du in på { $machines }.
setup-git-title = Konfigurera Git
setup-git-note = Namnet och e-postadressen sparas i dina commits.
setup-git-on = Maskiner: { $machines }
setup-git-name = Namn
setup-git-email = E-postadress
setup-git-required = Ange ett namn och en e-postadress.
setup-git-email-invalid = Kontrollera e-postadressens format.

## The server the person has already

setup-hub-title = Anslut till en reläserver
setup-hub-address = Reläserverns adress
setup-hub-required = Ange reläserverns adress.
setup-hub-invalid = Kontrollera adressens format.
