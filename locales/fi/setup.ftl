# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = Aloita
setup-method = Käyttöönottotapa
setup-method-note = Voit aloittaa palvelinten käyttöönoton milloin tahansa.
setup-quick = Pikakäyttöönotto
setup-quick-note-mac = Ottaa Gashon käyttöön tällä Macilla.
setup-quick-note-pc = Ottaa Gashon käyttöön tällä PC:llä.
setup-servers = Palvelinten käyttöönotto
setup-servers-note = Yhdistää palvelimiin SSH:lla ja ottaa Gashon käyttöön niillä.
setup-have-server = Onko Gasho-palvelin jo olemassa?
setup-daemon-stopped = Daemon ei ole käynnissä
setup-daemon-not-ready = Daemonin valmistelu ei onnistunut.
setup-back = Takaisin käyttöönottoon

## The machines

setup-step-machines = Koneet
setup-step-software = Muut ohjelmistot
setup-machines-title = Koneet agenteille
setup-machines-note = Lisää SSH:lla koneet, joilla agentit työskentelevät.
setup-machines-none = Aiemmin yhdistettyjä koneita ei löytynyt.
setup-machine-add = Lisää kone
setup-os-unknown = Tuntematon käyttöjärjestelmä
setup-connecting = Yhdistetään
setup-ssh-unreachable = Yhteys osoitteeseen { $host } ei onnistu. Tarkista osoite ja se, että SSH-palvelin on siellä käynnissä.
setup-next = Seuraava

## Adding a machine

setup-add-title = Lisää kone
setup-add-name = Näyttönimi
setup-add-host = Isäntänimi
setup-add-more = Lisäasetukset
setup-add-port = Portti (valinnainen)
setup-add = Lisää
setup-add-required = Anna näyttönimi ja isäntänimi.
setup-port-invalid = Anna portin numero väliltä 1–65535.
setup-add-already = { $host } on jo lisätty.

## Editing how a machine is connected to

setup-edit = Muokkaa yhteyttä
setup-edit-user = Käyttäjänimi
setup-edit-address = Koneen osoite
setup-edit-port = Portti
setup-edit-rejoins = Tallennuksen jälkeen yhdistetään uudelleen uusilla tiedoilla.
setup-edit-required = Anna käyttäjänimi ja koneen osoite.
setup-edit-listed = { $host } on jo luettelossa.

## Connecting to a machine

setup-connect-title = Yhdistä koneeseen
setup-ssh-going = Yhdistetään SSH:lla…
setup-trust = Tähän koneeseen yhdistetään ensimmäistä kertaa. Tarkista sormenjälki. Jatketaanko yhdistämistä?
setup-trust-yes = Kyllä
setup-trust-no = Ei
setup-checking = Tarkistetaan
setup-print-write = Anna sormenjälki
setup-print-label = Koneella selvitetty sormenjälki
setup-print-match = Vertaa ja yhdistä
setup-print-required = Anna sormenjälki.
setup-print-differs = Sormenjäljet eivät täsmää.
setup-password = Salasana
setup-connect = Yhdistä
setup-password-required = Anna salasana.
setup-password-wrong = Salasana on väärä. Anna se uudelleen.
setup-refused = Yhdistäminen SSH-avaimella ei onnistunut, eikä salasanalla kirjautumista sallita.
setup-refused-mac = Rekisteröi tämän Macin julkinen avain koneelle ja yhdistä sitten uudelleen.
setup-refused-pc = Rekisteröi tämän PC:n julkinen avain koneelle ja yhdistä sitten uudelleen.

## What is to be installed, before it is

setup-confirm-title = Vahvista asennus
setup-confirm-daemon = Koneet, joille Daemon asennetaan
setup-confirm-daemon-note = Daemon on jatkuvasti käynnissä oleva sovellus, jonka avulla Gasho ohjaa agentteja.
setup-confirm-windows = Daemonia ei voi asentaa Windows-koneille SSH:lla.
setup-relay = Relepalvelin
setup-relay-note = Gasho tarvitsee relepalvelimen, joka kokoaa kaikki Daemonit yhteen.
setup-relay-windows = Windows-koneelle relepalvelin asennetaan itse. Avaa tämä tiedosto valitussa koneessa. Jotta muut koneet voivat yhdistää siihen, salli TCP-portti 7742 sen Windowsin palomuurissa.
setup-relay-windows-off = Relepalvelin ei ole käynnissä koneella { $machine }. Avaa ladattu tiedosto siinä koneessa ja yritä uudelleen.
setup-relay-best = Suositus
setup-relay-find = Hae koneita
setup-relay-none = Koneita ei löytynyt.
setup-install = Asenna
setup-terminal-run = Suorita tämä komento päätteessä koneella { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Asenna muut ohjelmistot
setup-software-none = Tarvitset vähintään yhden näistä: Claude Code, Codex, Antigravity tai Qwen Code.
setup-install-all = Asenna kaikille
setup-login = Kirjaudu
setup-git-set = Määritä
setup-choose-machine = Valitse kone: { $product }
setup-do-install = Asenna koneelle { $machine }
setup-do-login = Kirjaudu koneella { $machine }
setup-do-git = Määritä koneella { $machine }
setup-waiting = Odottaa
setup-installing = Asennetaan
setup-failed = Epäonnistui
setup-logged-in = Kirjauduttu
setup-git-done = Määritetty
setup-optional = Valinnainen
setup-left = { $count ->
    [one] { $count } kone jäljellä
   *[other] { $count } konetta jäljellä
}
setup-installing-on = Asennetaan koneille: { $machines }
setup-core-installing = Asennetaan relepalvelinta ja Daemonia
setup-not-installed = Asennus koneelle { $machine } ei onnistunut: { $product }
setup-relay-unreachable = Yhteys osoitteeseen { $host } ei onnistu. Tarkista osoite ja se, että relepalvelin on käynnissä.
setup-relay-shut-out = Relepalvelin osoitteessa { $host } ei hyväksy yhteyksiä Tailscalesta. Lisää GASHO_ALLOW_NETS=lan,tailscale kyseisen koneen tiedostoon ~/.config/gasho/hub.env ja käynnistä gasho-hub uudelleen.
setup-relay-another = { $server } ei ole valittu relepalvelin. Tarkista osoite.
setup-daemon-left = Daemonin rekisteröintiä koneella { $machine } ei voitu poistaa. Pysäytä Daemon siellä päätteessä.
setup-open = Avaa Gasho
setup-quick-title-mac = Gasho tällä Macilla
setup-quick-title-pc = Gasho tällä PC:llä
setup-quick-installing-mac = Asennetaan tälle Macille
setup-quick-installing-pc = Asennetaan tälle PC:lle
setup-quick-agent = Asenna agentti
setup-quick-failed = { $count ->
    [one] { $count } kohteen asennus ei onnistunut
   *[other] { $count } kohteen asennus ei onnistunut
}

## The terms agreed to before a product is installed

setup-terms-title = Asennus: { $product }
setup-terms-note = Asentamalla hyväksyt nämä ehdot.
setup-terms-on = Asennetaan koneille: { $machines }
setup-terms-use = Käyttöehdot
setup-terms-commercial = Kaupalliset käyttöehdot
setup-terms-consumer = Kuluttajien käyttöehdot
setup-terms-open = Avaa { $terms } ({ $maker })
setup-agree = Hyväksy ja asenna

## Logging in, and Git

setup-login-title = Kirjautuminen koneella { $machine }: { $product }
setup-quick-login = Kirjautuminen: { $product }
setup-login-next = Seuraavaksi kirjaudutaan näillä koneilla: { $machines }.
setup-git-title = Määritä Git
setup-git-note = Tämä nimi ja sähköpostiosoite tallennetaan commiteihin.
setup-git-on = Koneet: { $machines }
setup-git-name = Nimi
setup-git-email = Sähköpostiosoite
setup-git-required = Anna nimi ja sähköpostiosoite.
setup-git-email-invalid = Tarkista sähköpostiosoitteen muoto.

## The server the person has already

setup-hub-title = Yhdistä relepalvelimeen
setup-hub-address = Relepalvelimen osoite
setup-hub-required = Anna relepalvelimen osoite.
setup-hub-invalid = Tarkista osoitteen muoto.
