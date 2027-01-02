# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Kezdés
setup-method = A beállítás módja
setup-method-note = A szerverbeállítás bármikor elindítható.
setup-quick = Gyorsbeállítás
setup-quick-note-mac = Beállítja a Gashót ezen a Macen.
setup-quick-note-pc = Beállítja a Gashót ezen a PC-n.
setup-servers = Szerverbeállítás
setup-servers-note = SSH-n csatlakozik a szerverekhez, és beállítja rajtuk a Gashót.
setup-have-server = Már van Gasho-szervere?
setup-daemon-stopped = A Daemon nem fut
setup-daemon-not-ready = Nem sikerült előkészíteni a Daemont.
setup-back = Vissza a szerverbeállításhoz

## The machines

setup-step-machines = Gépek
setup-step-software = Egyéb szoftverek
setup-machines-title = Az ügynököket futtató gépek
setup-machines-note = Adja hozzá SSH-n azokat a gépeket, amelyeken az ügynökök dolgozni fognak.
setup-machines-none = Nem található olyan gép, amelyhez már csatlakozott.
setup-machine-add = Gép hozzáadása
setup-os-unknown = Ismeretlen OS
setup-connecting = Csatlakozás…
setup-ssh-unreachable = Nem lehet csatlakozni ehhez: { $host }. Ellenőrizze a címet, és hogy fut-e ott az SSH-szerver.
setup-next = Tovább

## Adding a machine

setup-add-title = Gép hozzáadása
setup-add-name = Megjelenített név
setup-add-host = Gazdagépnév
setup-add-more = Speciális beállítások
setup-add-port = Port (opcionális)
setup-add = Hozzáadás
setup-add-required = Adja meg a megjelenített nevet és a gazdagépnevet.
setup-port-invalid = A port 1 és 65535 közötti szám legyen.
setup-add-already = Ez a gép már hozzá van adva: { $host }

## Editing how a machine is connected to

setup-edit = Kapcsolat szerkesztése
setup-edit-user = Felhasználónév
setup-edit-address = A gép címe
setup-edit-port = Port
setup-edit-rejoins = Mentés után újracsatlakozik az új adatokkal.
setup-edit-required = Adja meg a felhasználónevet és a gép címét.
setup-edit-listed = Ez a gép már szerepel a listában: { $host }

## Connecting to a machine

setup-connect-title = Csatlakozás a géphez
setup-ssh-going = Csatlakozás SSH-n…
setup-trust = Most csatlakozik először ehhez a géphez. Ellenőrizze az ujjlenyomatot. Folytatja a csatlakozást?
setup-trust-yes = Igen
setup-trust-no = Nem
setup-checking = Ellenőrzés…
setup-print-write = Ujjlenyomat megadása
setup-print-label = A gépen lekérdezett ujjlenyomat
setup-print-match = Összevetés és csatlakozás
setup-print-required = Adja meg az ujjlenyomatot.
setup-print-differs = Az ujjlenyomatok nem egyeznek.
setup-password = Jelszó
setup-connect = Csatlakozás
setup-password-required = Adja meg a jelszót.
setup-password-wrong = A jelszó hibás. Adja meg újra.
setup-refused = Nem sikerült SSH-kulccsal csatlakozni, a jelszavas hitelesítés pedig nincs engedélyezve.
setup-refused-mac = Regisztrálja a gépen ennek a Macnek a nyilvános kulcsát, majd csatlakozzon újra.
setup-refused-pc = Regisztrálja a gépen ennek a PC-nek a nyilvános kulcsát, majd csatlakozzon újra.

## What is to be installed, before it is

setup-confirm-title = Telepítés megerősítése
setup-confirm-daemon = Gépek, amelyekre a Daemon települ
setup-confirm-daemon-note = A Daemon egy folyamatosan futó alkalmazás, amelyen keresztül a Gasho az ügynököket vezérli.
setup-confirm-windows = Windows rendszerű gépre SSH-n nem telepíthető a Daemon.
setup-relay = Közvetítőszerver
setup-relay-note = A Gashóhoz szükség van egy közvetítőszerverre, amely összefogja a Daemonokat.
setup-relay-windows = Windows rendszerű gépre a közvetítőszervert Önnek kell telepítenie. Nyissa meg ezt a fájlt a kiválasztott gépen. Hogy más gépek is csatlakozhassanak, engedélyezze ott a Windows tűzfalban a 7742-es TCP-portot.
setup-relay-windows-off = A közvetítőszerver nem fut ezen a gépen: { $machine }. Nyissa meg ott a letöltött fájlt, majd próbálja újra.
setup-relay-best = Ajánlott
setup-relay-find = Gép keresése
setup-relay-none = Nem található gép.
setup-install = Telepítés
setup-terminal-run = Futtassa ezt a parancsot a gép termináljában ({ $machine }).

## The agents, Git and the GitHub CLI

setup-software-title = Egyéb szoftverek telepítése
setup-software-none = Ezek közül legalább egy szükséges: Claude Code, Codex, Antigravity, Qwen Code.
setup-install-all = Telepítés mindegyikre
setup-login = Bejelentkezés
setup-git-set = Beállítás
setup-choose-machine = Gép kiválasztása ehhez: { $product }
setup-do-install = Telepítés ide: { $machine }
setup-do-login = Bejelentkezés itt: { $machine }
setup-do-git = Beállítás itt: { $machine }
setup-waiting = Várakozik
setup-installing = Telepítés…
setup-failed = Sikertelen
setup-logged-in = Bejelentkezve
setup-git-done = Beállítva
setup-optional = Opcionális
setup-left = Még { $count } gép van hátra
setup-installing-on = Telepítés ide: { $machines }
setup-core-installing = A közvetítőszerver és a Daemon telepítése…
setup-not-installed = Nem sikerült a telepítés ({ $machine }): { $product }
setup-relay-unreachable = Nem lehet csatlakozni ehhez: { $host }. Ellenőrizze a címet, és hogy fut-e a közvetítőszerver.
setup-relay-shut-out = A közvetítőszerver itt: { $host } nem fogad csatlakozást a Tailscale felől. Írja be ezt azon a gépen a ~/.config/gasho/hub.env fájlba: GASHO_ALLOW_NETS=lan,tailscale, majd indítsa újra a gasho-hubot.
setup-relay-another = { $server } nem a kiválasztott közvetítőszerver. Ellenőrizze a címet.
setup-daemon-left = Nem sikerült visszavonni a Daemon regisztrációját ezen a gépen: { $machine }. Állítsa le ott a Daemont egy terminálban.
setup-open = A Gasho megnyitása
setup-quick-title-mac = Gasho ezen a Macen
setup-quick-title-pc = Gasho ezen a PC-n
setup-quick-installing-mac = Telepítés erre a Macre…
setup-quick-installing-pc = Telepítés erre a PC-re…
setup-quick-agent = Ügynök telepítése
setup-quick-failed = { $count ->
    [one] { $count } elemet nem sikerült telepíteni
   *[other] { $count } elemet nem sikerült telepíteni
}

## The terms agreed to before a product is installed

setup-terms-title = { $product } telepítése
setup-terms-note = A telepítéssel elfogadja ezeket a feltételeket.
setup-terms-on = Telepítés ide: { $machines }
setup-terms-use = Felhasználási feltételek
setup-terms-commercial = Kereskedelmi feltételek
setup-terms-consumer = Fogyasztói feltételek
setup-terms-open = Megnyitás: { $terms } ({ $maker })
setup-agree = Elfogadás és telepítés

## Logging in, and Git

setup-login-title = Bejelentkezés: { $product } ({ $machine })
setup-quick-login = Bejelentkezés: { $product }
setup-login-next = A következő bejelentkezés itt: { $machines }
setup-git-title = A Git beállítása
setup-git-note = Ez a név és e-mail-cím bekerül a commitokba.
setup-git-on = Gépek: { $machines }
setup-git-name = Név
setup-git-email = E-mail-cím
setup-git-required = Adja meg a nevet és az e-mail-címet.
setup-git-email-invalid = Ellenőrizze az e-mail-cím formátumát.

## The server the person has already

setup-hub-title = Csatlakozás közvetítőszerverhez
setup-hub-address = A közvetítőszerver címe
setup-hub-required = Adja meg a közvetítőszerver címét.
setup-hub-invalid = Ellenőrizze a cím formátumát.
