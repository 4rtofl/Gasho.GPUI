# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Asetukset
settings-none-found = Ei vastaavia asetuksia.
settings-agents-heading = Uusien istuntojen oletukset
settings-agents = Agentit

## 一般

settings-general = Yleiset
settings-general-value-on = Ctrl+Enter lähettää: päällä
settings-general-value-off = Ctrl+Enter lähettää: pois
settings-general-words = lähetä Ctrl+Enter rivinvaihto uusi rivi Return

settings-ctrl-enter-send = Lähetä painamalla Ctrl+Enter
settings-ctrl-enter-send-description = Kun tämä on päällä, Enter vaihtaa rivin viestikentässä ja Ctrl+Enter (macOS:ssä ⌘+Enter) lähettää. Kun tämä on pois päältä, Enter lähettää ja Shift+Enter vaihtaa rivin. Tämä asetus koskee vain tätä laitetta.
settings-ctrl-enter-send-not-saved = Lähetystavan tallennus ei onnistunut. { $error }

## 表示

settings-display = Ulkoasu
settings-display-value = Keskustelun teksti { $size } px
settings-display-words = keskustelun tekstin koko fontti esimerkki palauta oletus

settings-theme = Teema
settings-theme-description = Koko käyttöliittymän värit. Ennen kuin valitset teeman, värit tulevat käytössä olevasta teemalisäosasta. Tämä asetus koskee vain tätä laitetta.
settings-theme-gasho = Gasho (oletus)
settings-theme-light = Vaalea
settings-theme-not-saved = Teeman tallennus ei onnistunut. { $error }
settings-theme-plugin-note = Voit valita teeman asetusten kohdassa ”Ulkoasu”.
settings-theme-words = teema teemat värit väriteema värimalli

settings-island-header = Näytä yläpalkki Dynamic Islandina
settings-island-header-description = Istunnon sivun yläpalkki kelluu keskustelun päällä Dynamic Islandina. Se on yleensä pienennettynä ja avautuu, kun viet osoittimen sen päälle. Tämä asetus koskee vain tätä laitetta.
settings-island-header-not-saved = Yläpalkin asetuksen tallennus ei onnistunut. { $error }

settings-text-size = Keskustelun tekstikoko
settings-text-size-description = Istuntosivulla näkyvän keskustelun teksti. Viestikenttä ei muutu. Tämä asetus koskee vain tätä laitetta.
settings-text-size-description-plugins = Istuntosivulla näkyvän keskustelun teksti ja lisäosien sivuilla luettava teksti. Viestikenttä ja painikkeet eivät muutu. Tämä asetus koskee vain tätä laitetta.
settings-text-size-standard = { " " }(oletus)
settings-text-size-reset = Palauta oletus
settings-text-size-smaller = Pienennä
settings-text-size-larger = Suurenna
settings-text-size-sample = Esimerkki
settings-text-size-not-saved = Tekstikoon tallennus ei onnistunut. { $error }

settings-sample-request = Joskus kirjautumispainiketta ei voi painaa. Selvitä syy ja korjaa se
settings-sample-cause = Syy oli ehto, joka poistaa painikkeen käytöstä. Jos sähköpostiosoitteen edessä tai perässä oli **välilyöntejä**, osoitetta pidettiin virheellisenä.
settings-sample-trimmed = Osoitteen edessä ja perässä olevat välilyönnit poistetaan nyt ennen tarkistusta
settings-sample-tested = Lisäsin testin kohteelle `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Selitys: { $title }

## 通知

settings-notifications = Ilmoitukset
settings-notifications-on = { $count ->
    [one] Päällä · { $count } laji
   *[other] Päällä · { $count } lajia
}
settings-notifications-off = Pois päältä
settings-notifications-words = kello työpöytäilmoitukset ilmoita tällä laitteella etusivun ilmoitukset valmis odottaa sinua valmis uuteen kehotteeseen virhe

settings-notify = Ilmoita tällä laitteella
settings-notify-description = Kun Gasho on käynnissä, järjestelmän ilmoituksissa näkyvät vain istunnon nimi ja ilmoituksen laji, ei koskaan keskustelun sisältöä. Tämä laite ei ilmoita, kun Gasho on edustalla. Tämä asetus koskee vain tätä laitetta.
settings-notify-choose = Kun otat tämän käyttöön, voit valita, mistä ilmoitetaan.
settings-notify-not-saved = Ilmoitusasetusten tallennus ei onnistunut. { $error }
settings-notify-not-shown = Ilmoitusta ei voitu näyttää tällä laitteella: { $why }

settings-home-notify = Etusivun ilmoitukset
settings-home-notify-description = Lajit, jotka näkyvät etusivun luettelossa, ”Etusivu”-kohdan vieressä olevassa luvussa sekä sivupalkin ja välilehtien kelloissa. Myös pois päältä otettujen lajien ilmoitukset säilyvät. Tälle laitteelle tulevat ilmoitukset määrää ”Ilmoita tällä laitteella”. Sama kaikilla laitteilla.

settings-notify-done = Valmis
settings-notify-done-note = Kun agentti on vastannut loppuun
settings-notify-permission = Odottaa sinua
settings-notify-permission-note = Kun lupapyyntö, kysymys tai suunnitelma vaatii vastauksesi
settings-notify-idle = Valmis uuteen kehotteeseen
settings-notify-idle-note = Kun vastauksen jälkeen ei vähään aikaan tule syötettä
settings-notify-error = Virhe
settings-notify-error-note = Kun istunto pysähtyy virheeseen

## The agents' defaults

settings-agent-default = Agentin { $agent } oletus
settings-no-effort = Ei Effortia
settings-claude-words = oletusagentti oletusmalli oletus Effort Opus Fable Sonnet Haiku
settings-agent-words = oletusagentti malli Effort
settings-qwen-words = oletusagentti malli Effort ei ajattelua
settings-defaults-words = oletusagentti malli Effort hinnat

settings-default-agent = Aseta oletusagentiksi
settings-default-agent-claude = ”+” käynnistää Claude Coden. Tämä menee pois päältä, kun asetat oletukseksi toisen agentin. Sama kaikilla laitteilla.
settings-default-agent-other = ”+” käynnistää agentin { $agent } tai Claude Coden, jos { $agent } ei ole käytettävissä työpalvelimella. Palaa Claude Codeen ottamalla tämä pois päältä. Sama kaikilla laitteilla.
settings-defaults-agent = Oletusagentti
settings-defaults-agent-description = Agentti, jonka ”+” käynnistää. Jos valitsemasi agentti ei ole käytettävissä työpalvelimella, siellä käynnistyy Claude Code. Sama kaikilla laitteilla.
settings-defaults-claude-description = Uusien Claude Code -istuntojen malli ja Effort, käynnistitpä ne sovelluksesta, lisäosasta tai komennolla gasho-daemon session launch. Jos mallissa ei ole valittua Effortia, istunto käynnistyy mallin lähimmällä Effortilla. Käynnistyksen jälkeen voit vaihtaa istunnon mallin ja Effortin viestikentässä. Ei käytetä, kun avaat istunnon uudelleen tai forkkaat sen. Sama kaikilla laitteilla.
settings-defaults-pick-model = Valitse malli
settings-defaults-models = Agentin { $agent } mallit
settings-defaults-price = syöte { $input } $ · tuloste { $output } $
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Uusien Claude Code -istuntojen malli, käynnistitpä ne sovelluksesta, lisäosasta tai komennolla gasho-daemon session launch. Käynnistyksen jälkeen voit vaihtaa istunnon mallin viestikentässä. Ei käytetä, kun avaat istunnon uudelleen tai forkkaat sen. Sama kaikilla laitteilla.
settings-claude-effort-description = Uusien Claude Code -istuntojen Effort. Jos mallissa ei ole sitä, istunto käynnistyy mallin lähimmällä Effortilla. Ei käytetä, kun avaat istunnon uudelleen tai forkkaat sen. Sama kaikilla laitteilla.
settings-agent-model-description = Uusien istuntojen malli ja Effort ({ $agent }), käynnistitpä ne sovelluksesta, lisäosasta tai komennolla gasho-daemon session launch. Jos jompaakumpaa ei ole työpalvelimen agentissa { $agent }, istunto käynnistyy ilman sitä ja siitä kerrotaan sivulla. Ei käytetä, kun avaat istunnon uudelleen tai forkkaat sen. Sama kaikilla laitteilla.
settings-agent-model-description-near = Uusien istuntojen malli ja Effort ({ $agent }), käynnistitpä ne sovelluksesta, lisäosasta tai komennolla gasho-daemon session launch. Jos mallia ei ole työpalvelimen agentissa { $agent }, istunto käynnistyy ilman sitä. Jos mallissa ei ole valittua Effortia, käytetään lähintä. Kummastakin kerrotaan sivulla. Ei käytetä, kun avaat istunnon uudelleen tai forkkaat sen. Sama kaikilla laitteilla.

settings-model-own = Työpalvelimen asetuksen mukaan ({ $agent })
settings-model-not-listed = Ei luettelossa
settings-model-not-anywhere = Ei minkään työpalvelimen luettelossa
settings-model-not-on-pro = Ei saatavilla Pro-tilauksessa
settings-more-models = Muut mallit
settings-no-fable-on-pro = Fablea ei voi käyttää työpalvelimella, jolla on Pro-tilaus. Vaikka oletusmalli olisi Fable, istunnot käynnistyvät siellä Claude Coden oletusmallilla.
settings-no-models-yet = Kun avaat istunnon ({ $agent }), voit valita mallin tästä.

settings-claude-effort-own = Käynnistyy työpalvelimen Claude Coden asetuksella (effortLevel).
settings-agent-effort-own = Käynnistyy agentin { $agent } omalla asetuksella.
settings-model-without-effort = Mallissa { $model } ei ole Effort-tasoja.
settings-effort-none = Ei ajattelua
settings-effort-none-note = Vastaa ajattelematta
settings-effort-minimal-note = Vastaa lähes ajattelematta
settings-effort-ultra-note = Ajattelee pisimpään ja jakaa työn osiin itse

settings-default-model-gone = Oletusmalli ”{ $model }” ei ole minkään työpalvelimen luettelossa ({ $agent }). Istunnot käynnistyvät sen sijaan agentin omalla oletusmallilla.
settings-default-effort-without = Mallissa { $model } ei ole Effort-tasoja. Istunnot käynnistyvät ilman oletus-Effortia ”{ $effort }”.
settings-default-effort-near = Mallissa { $model } ei ole oletus-Effortia ”{ $effort }”. Istunnot käynnistyvät mallin lähimmällä Effortilla.
settings-default-effort-not-on-model = Oletus-Effortia ”{ $effort }” ei voi käyttää mallissa { $model }. Istunnot käynnistyvät sen sijaan agentin { $agent } omalla oletus-Effortilla.
settings-default-effort-not-on-any = Oletus-Effortia ”{ $effort }” ei voi käyttää missään agentin { $agent } mallissa. Istunnot käynnistyvät sen sijaan agentin omalla oletus-Effortilla.

## サイドバー

settings-sidebar = Sivupalkki
settings-sidebar-value-no-headings = Ei worktree-otsikoita
settings-sidebar-value-headings = { $count ->
    [one] { $count } worktree-otsikko
   *[other] { $count } worktree-otsikkoa
}
settings-sidebar-value-items = { $count ->
    [one] { $count } kohde · { $hidden } piilossa
   *[other] { $count } kohdetta · { $hidden } piilossa
}
settings-sidebar-words = worktree-otsikot omat tilat sivupalkin kohteet järjestys muut työkalut palauta alkuperäinen järjestys

settings-item-look = Sivupalkin kohteiden näyttötapa
settings-item-look-description = Miten sivupalkin yläosan kohteet Etusivusta Asetuksiin näytetään. Tämä asetus koskee vain tätä laitetta.
settings-item-look-names = Nimien kanssa
settings-item-look-standard = (oletus)
settings-item-look-tiles = Vain kuvakkeet
settings-item-look-not-saved = Sivupalkin kohteiden näyttötavan tallennus ei onnistunut. { $error }
settings-item-look-words = sivupalkin kohteiden näyttötapa nimien kanssa vain kuvakkeet ikonit ruudut laatat

settings-items = Sivupalkin kohteet
settings-items-description = Muuta järjestystä vetämällä tai painikkeilla ↑↓. Kun poistat lisäosan lisäämän kohteen käytöstä, se piilotetaan sivupalkista. Voit silti avata sen kohdasta ”Muut työkalut”, joka on ”Asetukset”-kohdan yläpuolella. Sama kaikilla laitteilla.
settings-items-reset = Palauta alkuperäinen järjestys
settings-items-drag = Järjestä vetämällä
settings-items-show = Näytä sivupalkissa: { $item }
settings-items-of-gasho = Osa Gashoa
settings-items-of-plugin = Lisäosa: { $plugin }
settings-items-of-plugin-hidden = Lisäosa: { $plugin } · Kohdassa ”Muut työkalut”
settings-items-more = Muut työkalut
settings-items-more-holds = { $count ->
    [one] Sisältää { $count } piilotetun kohteen. Aina ”Asetukset”-kohdan yläpuolella
   *[other] Sisältää { $count } piilotettua kohdetta. Aina ”Asetukset”-kohdan yläpuolella
}
settings-items-more-empty = Näkyy vain, kun kohteita on piilotettu
settings-items-last = Aina viimeisenä

settings-headings = Worktree-otsikot
settings-headings-description = Otsikot, joita käytetään, kun sivupalkki ryhmittelee worktreet valinnalla ”Omat tilat”. Näet otsikot tässä järjestyksessä, kun avaat sivupalkin worktree-luettelon ▤-valikon ja valitset ryhmittelyksi ”Omat tilat”. Sijoita worktree otsikon alle vetämällä se otsikon päälle. Worktreet, joita et ole sijoittanut minkään otsikon alle tai joiden otsikko on poistettu, näkyvät lopussa kohdassa ”Muut”. Otsikot ja niiden alla olevat worktreet ovat samat kaikilla laitteilla.
settings-headings-count = { $count ->
    [one] { $count } otsikko
   *[other] { $count } otsikkoa
}
settings-headings-none = Ei vielä otsikoita. Kaikki worktreet näkyvät kohdassa ”Muut”.
settings-headings-add = Lisää otsikko
settings-headings-delete = Poista
settings-headings-too-long = Otsikon nimessä voi olla enintään { $max } merkkiä.
settings-move-up = Siirrä ylös
settings-move-down = Siirrä alas

## プラグイン

settings-plugins = Lisäosat
settings-plugins-words = lisäosien asetukset
settings-orchestration-words = orkestroija roolien mallit ehdokkaat Effort lisää rooli raja lähes saavutettu käyttö käyttörajat mallien vahvuudet palauta oletukset

## バージョン

settings-versions = Versiot
settings-versions-words = versiot gasho-hub gasho-daemon gasho-gpui lisäosa-API kopioi päivitä
settings-versions-hub = Gasho-palvelin (gasho-hub)
settings-versions-build = Sovellusversio
settings-versions-plugin-api = Lisäosa-API
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = Lisäosa-API { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Kopioi versiot
settings-versions-copied = Kopioitu
settings-versions-update = Päivitä versioon { $version }
settings-versions-newer = { $version } on julkaistu
settings-versions-open-updates = Avaa päivitykset Laitteet-sivulla

## ログ

settings-logs = Lokit
settings-logs-words = loki tallenne virhe varoitus vienti
settings-logs-source = Näytettävä loki
settings-logs-level = Taso
settings-logs-level-all = Kaikki tasot
settings-logs-level-info = Tiedot ja vakavammat
settings-logs-level-warn = Varoitukset ja vakavammat
settings-logs-level-error = Vain virheet
settings-logs-since = Ensimmäinen päivä
settings-logs-since-all = Alusta alkaen
settings-logs-since-day = Alkaen: { $day }
settings-logs-until = Viimeinen päivä
settings-logs-until-all = Uusimpaan asti
settings-logs-until-day = Päättyen: { $day }
settings-logs-search = Suodata sanoilla
settings-logs-refresh = Lataa uudelleen
settings-logs-export = Vie
settings-logs-offline = Lokia ei voi lukea, koska yhteyttä ei ole.
settings-logs-outdated = Loki näkyy, kun nämä on päivitetty: { $programs }
settings-logs-off = Lokin tallennus on poistettu käytöstä asetuksissa.
settings-logs-unreadable = Lokia ei voitu lukea.
settings-logs-no-answer = Vastausta ei tullut.
settings-logs-none = Ei osumia.
settings-logs-empty = Ei vielä lokeja.
settings-logs-end = Ei vanhempia lokeja.
settings-logs-searched = Ei osumia tähän mennessä.
settings-logs-search-on = Jatka hakua
settings-logs-skipped = Rivejä, joita ei voitu lukea: { $count }
settings-logs-saved = Tallennettu: { $file }
settings-logs-not-saved = Tallennus ei onnistunut: { $error }

## モニタ

settings-monitor = Valvonta
settings-monitor-words = laitteisto valvonta CPU GPU muisti levy verkko kuorma käyttö
settings-monitor-every = Päivittyy 2 sekunnin välein
settings-monitor-outdated = Arvot näkyvät, kun gasho-daemon ja Gasho-palvelin on päivitetty.
settings-monitor-outdated-direct = Arvot näkyvät, kun gasho-daemon on päivitetty.
settings-monitor-behind = Päivitys on keskeytetty, kun ikkuna on toisen takana.
settings-monitor-stopped = Päivitys on pysähtynyt.
settings-monitor-cores = { $count ->
    [one] { $count } ydin
   *[other] { $count } ydintä
}
settings-monitor-load = Kuorma { $load }
settings-monitor-disk = Levy
settings-monitor-network = Verkko
settings-monitor-read = Luku { $speed }
settings-monitor-written = Kirjoitus { $speed }
settings-monitor-received = Vastaanotettu { $speed }
settings-monitor-sent = Lähetetty { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Huippu { $speed }
settings-monitor-graph = Viimeiset 5 minuuttia: { $values }
settings-monitor-range = { $low } – { $high }
settings-monitor-gpus-unreadable = GPU:n arvoja ei voi lukea
settings-monitor-no-gpu = Ei GPU:ta
settings-monitor-gpu-driver = Käyttöä ei voi lukea, koska nvidia-smi ei ole käytettävissä
settings-monitor-gpu-permission = Käyttöä ei voi lukea ilman oikeuksia
settings-monitor-gpu-unsupported = Tämän GPU:n käyttöä ei voi lukea
settings-monitor-unreadable = Ei voi lukea
settings-monitor-disk-space-unreadable = Käytettyä tilaa ei voi lukea
settings-monitor-disk-speed-unreadable = Luku- ja kirjoitusnopeutta ei voi lukea

## Errors

settings-file-missing = Asetustiedostoa ei löytynyt.
settings-not-saved = Tallennus ei onnistunut: { $error }
settings-refused = Gasho-palvelin ei hyväksynyt muutosta.
settings-no-answer = Vastausta ei saatu.
