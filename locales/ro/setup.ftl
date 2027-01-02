# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Începe
setup-method = Metoda de configurare
setup-method-note = Puteți face configurarea serverelor oricând.
setup-quick = Configurare rapidă
setup-quick-note-mac = Configurează Gasho pe acest Mac.
setup-quick-note-pc = Configurează Gasho pe acest PC.
setup-servers = Configurarea serverelor
setup-servers-note = Se conectează la servere prin SSH și configurează Gasho pe ele.
setup-have-server = Aveți deja un server Gasho?
setup-daemon-stopped = Daemon nu rulează
setup-daemon-not-ready = Daemon nu a putut fi pregătit.
setup-back = Înapoi la configurare

## The machines

setup-step-machines = Computere
setup-step-software = Alte programe
setup-machines-title = Computere pe care rulează agenții
setup-machines-note = Adăugați prin SSH computerele pe care vor lucra agenții.
setup-machines-none = Nu s-a găsit niciun computer la care v-ați mai conectat.
setup-machine-add = Adaugă un computer
setup-os-unknown = SO necunoscut
setup-connecting = Se conectează
setup-ssh-unreachable = Nu se poate realiza conexiunea la { $host }. Verificați adresa și dacă serverul SSH rulează.
setup-next = Înainte

## Adding a machine

setup-add-title = Adaugă un computer
setup-add-name = Nume afișat
setup-add-host = Nume de gazdă
setup-add-more = Setări avansate
setup-add-port = Port (opțional)
setup-add = Adaugă
setup-add-required = Introduceți un nume afișat și un nume de gazdă.
setup-port-invalid = Introduceți un număr de port de la 1 la 65535.
setup-add-already = { $host } este deja în listă.

## Editing how a machine is connected to

setup-edit = Editează conexiunea
setup-edit-user = Nume de utilizator
setup-edit-address = Adresa computerului
setup-edit-port = Port
setup-edit-rejoins = După salvare, conexiunea se reface cu noile date.
setup-edit-required = Introduceți un nume de utilizator și adresa computerului.
setup-edit-listed = { $host } este deja în listă.

## Connecting to a machine

setup-connect-title = Conectează la computer
setup-ssh-going = Se conectează prin SSH…
setup-trust = Vă conectați pentru prima dată la acest computer. Verificați-i amprenta. Continuați conectarea?
setup-trust-yes = Da
setup-trust-no = Nu
setup-checking = Se verifică
setup-print-write = Introdu amprenta
setup-print-label = Amprenta obținută pe computer
setup-print-match = Compară și conectează
setup-print-required = Introduceți amprenta.
setup-print-differs = Amprentele nu corespund.
setup-password = Parolă
setup-connect = Conectează
setup-password-required = Introduceți parola.
setup-password-wrong = Parola este greșită. Introduceți-o din nou.
setup-refused = Nu s-a putut realiza conexiunea cu o cheie SSH, iar computerul nu permite parole.
setup-refused-mac = Înregistrați pe computer cheia publică a acestui Mac, apoi conectați-vă din nou.
setup-refused-pc = Înregistrați pe computer cheia publică a acestui PC, apoi conectați-vă din nou.

## What is to be installed, before it is

setup-confirm-title = Confirmă instalarea
setup-confirm-daemon = Computere pe care se instalează Daemon
setup-confirm-daemon-note = Daemon este o aplicație care rulează permanent, pentru ca Gasho să poată controla agenții.
setup-confirm-windows = Daemon nu poate fi instalat prin SSH pe computere cu Windows.
setup-relay = Server de retransmisie
setup-relay-note = Gasho are nevoie de un server de retransmisie care să reunească toate instanțele Daemon.
setup-relay-windows = Pe un computer cu Windows, serverul de retransmisie se instalează manual. Deschideți acest fișier pe computerul ales. Pentru ca alte computere să se poată conecta, permiteți pe el portul TCP 7742 în Paravanul de protecție Windows.
setup-relay-windows-off = Serverul de retransmisie nu rulează pe { $machine }. Deschideți pe acel computer fișierul descărcat, apoi încercați din nou.
setup-relay-best = Recomandat
setup-relay-find = Caută computere
setup-relay-none = Nu s-a găsit niciun computer.
setup-install = Instalează
setup-terminal-run = Rulați această comandă într-un terminal pe { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Instalează alte programe
setup-software-none = Aveți nevoie de cel puțin unul dintre agenții Claude Code, Codex, Antigravity și Qwen Code.
setup-install-all = Instalează pe toate
setup-login = Autentificare
setup-git-set = Configurează
setup-choose-machine = Alege un computer pentru { $product }
setup-do-install = Instalează pe { $machine }
setup-do-login = Autentificare pe { $machine }
setup-do-git = Configurează pe { $machine }
setup-waiting = În așteptare
setup-installing = Se instalează
setup-failed = Eșuat
setup-logged-in = Autentificat
setup-git-done = Configurat
setup-optional = Opțional
setup-left = { $count ->
    [one] { $count } computer rămas
    [few] { $count } computere rămase
   *[other] { $count } de computere rămase
}
setup-installing-on = Se instalează pe { $machines }
setup-core-installing = Se instalează serverul de retransmisie și Daemon
setup-not-installed = Nu s-a putut instala pe { $machine }: { $product }
setup-relay-unreachable = Nu se poate realiza conexiunea la { $host }. Verificați adresa și dacă serverul de retransmisie rulează.
setup-relay-shut-out = Serverul de retransmisie de pe { $host } nu acceptă conexiuni din Tailscale. Adăugați GASHO_ALLOW_NETS=lan,tailscale în ~/.config/gasho/hub.env pe acea mașină, apoi reporniți gasho-hub.
setup-relay-another = { $server } nu este serverul de retransmisie ales. Verificați adresa.
setup-daemon-left = Înregistrarea Daemon pe { $machine } nu a putut fi anulată. Opriți Daemon acolo, într-un terminal.
setup-open = Deschide Gasho
setup-quick-title-mac = Gasho pe acest Mac
setup-quick-title-pc = Gasho pe acest PC
setup-quick-installing-mac = Se instalează pe acest Mac…
setup-quick-installing-pc = Se instalează pe acest PC…
setup-quick-agent = Instalează un agent
setup-quick-failed = { $count ->
    [one] Nu s-a putut instala { $count } element
    [few] Nu s-au putut instala { $count } elemente
   *[other] Nu s-au putut instala { $count } de elemente
}

## The terms agreed to before a product is installed

setup-terms-title = Instalează { $product }
setup-terms-note = Prin instalare, acceptați acești termeni.
setup-terms-on = Instalare pe: { $machines }
setup-terms-use = Termeni de utilizare
setup-terms-commercial = Termeni comerciali
setup-terms-consumer = Termeni pentru consumatori
setup-terms-open = Deschide „{ $terms }” ({ $maker })
setup-agree = Acceptă și instalează

## Logging in, and Git

setup-login-title = Autentificare în { $product } pe { $machine }
setup-quick-login = Autentificare în { $product }
setup-login-next = Apoi vă veți autentifica pe { $machines }.
setup-git-title = Configurează Git
setup-git-note = Acest nume și această adresă de e-mail se înregistrează în commituri.
setup-git-on = Computere: { $machines }
setup-git-name = Nume
setup-git-email = Adresă de e-mail
setup-git-required = Introduceți un nume și o adresă de e-mail.
setup-git-email-invalid = Verificați formatul adresei de e-mail.

## The server the person has already

setup-hub-title = Conectează la un server de retransmisie
setup-hub-address = Adresa serverului de retransmisie
setup-hub-required = Introduceți adresa serverului de retransmisie.
setup-hub-invalid = Verificați formatul adresei.
