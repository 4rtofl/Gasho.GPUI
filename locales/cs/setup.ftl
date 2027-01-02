# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Začít
setup-method = Způsob nastavení
setup-method-note = Nastavení serverů můžete spustit kdykoli.
setup-quick = Rychlé nastavení
setup-quick-note-mac = Nastaví Gasho na tomto Macu.
setup-quick-note-pc = Nastaví Gasho na tomto PC.
setup-servers = Nastavení serverů
setup-servers-note = Připojí se k serverům přes SSH a nastaví na nich Gasho.
setup-have-server = Už máte server Gasho?
setup-daemon-stopped = Daemon neběží
setup-daemon-not-ready = Daemon se nepodařilo připravit.
setup-back = Zpět k nastavení serverů

## The machines

setup-step-machines = Počítače
setup-step-software = Další software
setup-machines-title = Počítače, na kterých poběží agenti
setup-machines-note = Přidejte přes SSH počítače, na kterých budou agenti pracovat.
setup-machines-none = Nenašel se žádný počítač, ke kterému jste se už připojovali.
setup-machine-add = Přidat počítač
setup-os-unknown = Neznámý OS
setup-connecting = Připojuje se…
setup-ssh-unreachable = K počítači { $host } se nelze připojit. Zkontrolujte adresu a to, zda na něm běží server SSH.
setup-next = Další

## Adding a machine

setup-add-title = Přidat počítač
setup-add-name = Zobrazovaný název
setup-add-host = Název hostitele
setup-add-more = Podrobné nastavení
setup-add-port = Port (nepovinné)
setup-add = Přidat
setup-add-required = Zadejte zobrazovaný název a název hostitele.
setup-port-invalid = Zadejte port jako číslo od 1 do 65535.
setup-add-already = Tento počítač už je přidaný: { $host }

## Editing how a machine is connected to

setup-edit = Upravit připojení
setup-edit-user = Uživatelské jméno
setup-edit-address = Adresa počítače
setup-edit-port = Port
setup-edit-rejoins = Po uložení se připojí znovu s novými údaji.
setup-edit-required = Zadejte uživatelské jméno a adresu počítače.
setup-edit-listed = Tento počítač už je v seznamu: { $host }

## Connecting to a machine

setup-connect-title = Připojit se k počítači
setup-ssh-going = Připojuje se přes SSH…
setup-trust = K tomuto počítači se připojujete poprvé. Zkontrolujte otisk klíče. Pokračovat v připojování?
setup-trust-yes = Ano
setup-trust-no = Ne
setup-checking = Ověřuje se…
setup-print-write = Zadat otisk klíče
setup-print-label = Otisk klíče zjištěný na počítači
setup-print-match = Porovnat a připojit
setup-print-required = Zadejte otisk klíče.
setup-print-differs = Otisky klíče se neshodují.
setup-password = Heslo
setup-connect = Připojit
setup-password-required = Zadejte heslo.
setup-password-wrong = Nesprávné heslo. Zadejte ho znovu.
setup-refused = Klíčem SSH se nepodařilo připojit a přihlášení heslem není povolené.
setup-refused-mac = Zaregistrujte na počítači veřejný klíč tohoto Macu a připojte se znovu.
setup-refused-pc = Zaregistrujte na počítači veřejný klíč tohoto PC a připojte se znovu.

## What is to be installed, before it is

setup-confirm-title = Potvrzení instalace
setup-confirm-daemon = Počítače, na které se nainstaluje Daemon
setup-confirm-daemon-note = Daemon je aplikace, která stále běží na pozadí a přes kterou Gasho řídí agenty.
setup-confirm-windows = Na počítače s Windows nelze Daemon nainstalovat přes SSH.
setup-relay = Předávací server
setup-relay-note = Gasho potřebuje předávací server, ke kterému se připojuje každý Daemon.
setup-relay-windows = Na počítač s Windows si předávací server nainstalujete sami. Otevřete na vybraném počítači tento soubor. Aby se mohly připojit ostatní počítače, povolte na něm v bráně Windows Firewall port TCP 7742.
setup-relay-windows-off = Na počítači { $machine } předávací server neběží. Otevřete na něm stažený soubor a zkuste to znovu.
setup-relay-best = Doporučeno
setup-relay-find = Hledat počítač
setup-relay-none = Nenašel se žádný počítač.
setup-install = Nainstalovat
setup-terminal-run = V terminálu na počítači { $machine } spusťte tento příkaz.

## The agents, Git and the GitHub CLI

setup-software-title = Nainstalovat další software
setup-software-none = Je potřeba alespoň jeden z těchto nástrojů: Claude Code, Codex, Antigravity, Qwen Code.
setup-install-all = Nainstalovat na všechny
setup-login = Přihlásit se
setup-git-set = Nastavit
setup-choose-machine = Vybrat počítač pro { $product }
setup-do-install = Nainstalovat na: { $machine }
setup-do-login = Přihlásit se na: { $machine }
setup-do-git = Nastavit na: { $machine }
setup-waiting = Čeká
setup-installing = Instaluje se…
setup-failed = Selhalo
setup-logged-in = Přihlášeno
setup-git-done = Nastaveno
setup-optional = Nepovinné
setup-left = { $count ->
    [one] Zbývá { $count } počítač
    [few] Zbývají { $count } počítače
   *[other] Zbývá { $count } počítačů
}
setup-installing-on = Instaluje se na: { $machines }
setup-core-installing = Instaluje se předávací server a Daemon…
setup-not-installed = Na počítač { $machine } se nepodařilo nainstalovat: { $product }
setup-relay-unreachable = K serveru { $host } se nelze připojit. Zkontrolujte adresu a to, zda předávací server běží.
setup-relay-shut-out = Předávací server na { $host } nepřijímá připojení z Tailscale. Přidejte na tom počítači do ~/.config/gasho/hub.env řádek GASHO_ALLOW_NETS=lan,tailscale a restartujte gasho-hub.
setup-relay-another = { $server } není vybraný předávací server. Zkontrolujte adresu.
setup-daemon-left = Registraci programu Daemon na { $machine } se nepodařilo zrušit. Zastavte Daemon v tamním terminálu.
setup-open = Otevřít Gasho
setup-quick-title-mac = Gasho na tomto Macu
setup-quick-title-pc = Gasho na tomto PC
setup-quick-installing-mac = Instaluje se na tomto Macu…
setup-quick-installing-pc = Instaluje se na tomto PC…
setup-quick-agent = Nainstalovat agenta
setup-quick-failed = { $count ->
    [one] Nepodařilo se nainstalovat { $count } položku
    [few] Nepodařilo se nainstalovat { $count } položky
    [many] Nepodařilo se nainstalovat { $count } položky
   *[other] Nepodařilo se nainstalovat { $count } položek
}

## The terms agreed to before a product is installed

setup-terms-title = Nainstalovat { $product }
setup-terms-note = Instalací souhlasíte s těmito podmínkami.
setup-terms-on = Nainstaluje se na: { $machines }
setup-terms-use = Podmínky použití
setup-terms-commercial = Podmínky pro komerční použití
setup-terms-consumer = Podmínky pro spotřebitele
setup-terms-open = Otevřít: { $terms } ({ $maker })
setup-agree = Souhlasit a nainstalovat

## Logging in, and Git

setup-login-title = { $product }: přihlášení na počítači { $machine }
setup-quick-login = { $product }: přihlášení
setup-login-next = Potom se přihlásíte na: { $machines }
setup-git-title = Nastavit Git
setup-git-note = Toto jméno a e-mailová adresa se zapisují do commitů.
setup-git-on = Počítače: { $machines }
setup-git-name = Jméno
setup-git-email = E-mailová adresa
setup-git-required = Zadejte jméno a e-mailovou adresu.
setup-git-email-invalid = Zkontrolujte tvar e-mailové adresy.

## The server the person has already

setup-hub-title = Připojit se k předávacímu serveru
setup-hub-address = Adresa předávacího serveru
setup-hub-required = Zadejte adresu předávacího serveru.
setup-hub-invalid = Zkontrolujte tvar adresy.
