# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } on valmis
app-notification-error = { $session } pysähtyi virheeseen
app-notification-question = { $session } esitti kysymyksen
app-notification-plan = { $session } odottaa suunnitelman hyväksyntää
app-notification-permission = { $session } odottaa lupaa
app-notification-idle = { $session } on valmis uuteen kehotteeseen
app-notice-done = Valmis
app-notice-permission = Odottaa sinua
app-notice-idle = Valmis uuteen kehotteeseen
app-notice-error = Pysähtyi virheeseen
app-notification-open = Avaa

## Before the connection (src/ui/auth.rs)

app-connecting = Yhdistetään Gasho-palvelimeen…
app-connect-failed = Yhteys Gasho-palvelimeen ei onnistu
app-connect-failed-note = Yritetään automaattisesti uudelleen. Jos vaihdoit URL:n, paina ”Yhdistä uudelleen”.
app-server-url = Palvelimen URL
app-reconnect = Yhdistä uudelleen
app-register-again = Rekisteröi uudelleen
app-register-title = Rekisteröi tämä laite
app-register-note = Gashon käyttö edellyttää, että rekisteröit tämän laitteen rekisteröintikoodilla.
app-registration-code = Rekisteröintikoodi
app-device-name = Tämän laitteen nimi
app-code-how = Hanki rekisteröintikoodi jommallakummalla näistä tavoista. Koodi toimii kerran ja on voimassa 10 minuuttia.
app-code-by-command = Suorita { $command } Gasho-palvelimella
app-code-by-device = Avaa Gashon Laitteet-sivu jo rekisteröidyllä laitteella
app-connects-to = Palvelin: { $url }
app-change-server = Vaihda

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho-palvelin (gasho-hub) on vanhempi kuin tämä sovellus, joten kaikki ei toimi oikein. Päivitä Gasho-palvelin Laitteet-sivulla.
app-outdated = GPUI-sovellus (gasho-gpui) on vanhempi kuin Gasho-palvelin, joten kaikki ei toimi oikein. Päivitä GPUI-sovellus.
app-open-devices = Avaa Laitteet
app-open-releases = Avaa GPUI-sovelluksen julkaisut
app-list-unread-newer = Gasho-palvelimen (gasho-hub) uuden luettelon luku ei onnistunut. Näkyvissä on edellinen luettelo, joten osa tiedoista on vanhentunut.
app-list-unread-first = Gasho-palvelimen (gasho-hub) luettelon luku ei onnistunut, joten työpalvelimia ja istuntoja ei voi näyttää.
app-list-unread-update = { $told } Päivitä GPUI-sovellus ja Gasho-palvelin uusimpaan versioon.
app-list-unread = Luettelon luku ei onnistunut.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = Versio { $version } on saatavilla. Päivitä sovellus samalla tavalla kuin asensit sen.
app-update-by-package = Versio { $version } on saatavilla. Päivitä sovellus tällä komennolla.
app-update-move-app = Versio { $version } on saatavilla. Jos haluat päivittää täältä, siirrä { $app }.app Apit-kansioon ja käynnistä sovellus uudelleen.
app-update-downloading = Ladataan versiota { $version } ({ $percent }{ "\u00A0" }%)
app-update-checking = Tarkistetaan versiota { $version }…
app-update-ready = Versio { $version } on valmiina. Kun käynnistät sovelluksen uudelleen, lähettämättömät tekstit katoavat.
app-update-ready-unsaved = Versio { $version } on valmiina. Kun käynnistät sovelluksen uudelleen, lähettämättömät tekstit ja tallentamattomat tiedostomuutokset katoavat.
app-update-leave = Käynnistä uudelleen
app-update-leaving = Käynnistetään uudelleen versiolla { $version }…
app-update-failed = Päivitys versioon { $version } ei onnistunut. { $why }.
app-update-again = Yritä uudelleen
app-update-open-release = Avaa julkaisu
app-update-did-not-start = Versio { $version } ei käynnistynyt, joten versio { $this } palautettiin.
app-update-not-put = Sovelluksen vaihto versioon { $version } ei onnistunut, joten versio { $this } käynnistettiin uudelleen.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Etusivu
app-worktree-not-listed = Tämä worktree ei ole sivupalkissa.
app-worktree-empty = Tässä worktreessä ei ole istuntoja. Käynnistä uusi istunto välilehtien oikealta puolelta painikkeella + tai avaa aiempi keskustelu vasemmalla olevasta historiasta.
app-worktree-empty-without-tabs = Tässä worktreessä ei ole istuntoja. Käynnistä uusi istunto tai avaa aiempi keskustelu historiasta, joka on yläpuolella olevan rivin vasemmassa reunassa.
app-worktree-of-registered = Tämä on lisäämäsi repon worktree, joten se näkyy sivupalkissa niin kauan kuin se on Gitin luettelossa.
app-worktree-of-registered-named = Tämä on lisäämäsi repon ({ $repo }) worktree, joten se näkyy sivupalkissa niin kauan kuin se on Gitin luettelossa.
app-worktree-forget = Poista sivupalkista
app-session-starting = Istuntoa käynnistetään. Se tulee pian näkyviin.
app-session-not-gasho = Tätä istuntoa ei näytetä, koska sitä ei käynnistetty Gashosta.
app-session-missing = Istuntoa ei löydy. Se on päättynyt, tai tämän työpalvelimen gasho-daemon ei ole yhteydessä.
app-session-missing-on = Istuntoa ei löydy. Se on päättynyt, tai työpalvelimen { $server } gasho-daemon ei ole yhteydessä.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Etsi worktreitä, istuntoja ja toimintoja
app-palette-none = Ei tuloksia haulle ”{ $query }”
app-palette-move = Siirry
app-palette-run = Suorita
app-palette-toggle = Avaa tai sulje
app-palette-actions = Toiminnot
app-palette-pages = Sivut
app-palette-worktrees = Worktreet
app-palette-sessions = Istunnot
app-palette-open-sidebar = Avaa sivupalkki
app-palette-fold-sidebar = Tiivistä sivupalkki
app-palette-next = Siirry seuraavaan worktreeseen
app-palette-no-next = Tämä on sivupalkin viimeinen worktree.
app-palette-previous = Siirry edelliseen worktreeseen
app-palette-no-previous = Tämä on sivupalkin ensimmäinen worktree.
app-palette-next-session = Siirry seuraavaan istuntoon
app-palette-no-next-session = Tämä on sivupalkin viimeinen istunto.
app-palette-previous-session = Siirry edelliseen istuntoon
app-palette-no-previous-session = Tämä on sivupalkin ensimmäinen istunto.
app-palette-delete-session = Poista avoin istunto…
app-palette-no-session = Käytettävissä, kun istunto on auki.
app-palette-new-session = Uusi istunto…
app-palette-repos = Lisää tai poista repoja…
app-palette-clone = Kloonaa repo…
app-palette-settings = Asetukset
app-palette-accounts = Tilit
app-palette-branch = Haara { $branch }
app-palette-folder = Kansio { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Uuden otsikon nimi
app-heading-name = Otsikon nimi
app-filter-conversations = Suodata kehotteen tai ensimmäisen rivin mukaan
app-search-settings = Etsi asetuksista
app-login-code = Koodi
app-api-name = Esim. yrityksen tekoälypalvelin
app-reaction-name = Esim. epic-review
app-folder-name = Esim. my-workspace
app-clone-repo = owner/name tai GitHubin URL
app-clone-folder = Tyhjänä käytetään repon nimeä
app-other-answer = Muu (vastaa omin sanoin)
app-plan-feedback = Kerro, mitä pitää muuttaa, niin Claude tekee uuden suunnitelman
app-screen-feedback = Kerro agentille { $agent }, miksi kiellät tai mitä tehdä sen sijaan (valinnainen)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Käyttö edellyttää mallia ja API-avainta: määritä ne kansiossa ~/.qwen/ työpalvelimella { $server }.
app-agent-needs-login = Ota käyttöön suorittamalla { $command } työpalvelimella { $server }.
app-agent-not-checked = Agentin { $agent } tilaa ei voi tarkistaa työpalvelimella { $server }.
app-launch-tip = { $action }: { $agent } (valitse agentti napsauttamalla hiiren oikealla painikkeella tai painamalla pitkään)
app-folder-missing = Anna kansio.
app-launched = Käynnistetty
app-launched-warning = Käynnistetty ({ $warning })
app-not-launched = Käynnistys ei onnistunut.
app-not-launched-in = Uusi istunto worktreessä ”{ $worktree }”: { $why }
app-unknown-reason = syy ei tiedossa
app-register-folder-in-panel = Voit lisätä tämän kansion sivupalkin kohdasta ”Lisää repo”.
app-register-folder-in-menu = Voit lisätä tämän kansion suodatusvalikon kohdasta ”Lisää tai poista repoja…”.

## The open session (src/ui/mod.rs)

app-send-failed = Lähetys ei onnistunut
app-not-sent = Lähetys ei onnistunut.
app-task-not-stopped = Pysäytys ei onnistunut.
app-not-answered = Vastauksen lähetys ei onnistunut.
app-cancel-failed = Peruutus ei onnistunut.
app-background-not-kept = Ei voitu tallentaa, onko taustaluettelo auki. { $error }
app-skills-outdated = Tämän työpalvelimen gasho-daemon on liian vanha ehdottamaan taitoja. Päivitä gasho-daemon.
app-skills-failed = Taitojen lataus ei onnistunut: { $error }
app-skills-not-loaded = syy ei tiedossa
app-skills-loading = Ladataan taitoja…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Tähän istuntoon ei voi liittää tiedostoja.
app-attach-remove = Tähän istuntoon ei voi liittää tiedostoja. Poista liitteet.
app-attach-pick = Valitse liitettävät tiedostot
app-attach-pick-failed = Tiedostovalitsimen avaus ei onnistunut: { $error }
app-save-where-failed = Tallennusikkunan avaus ei onnistunut: { $error }
app-file-saved = Tallennettu: { $path }
app-file-not-saved = Tallennus ei onnistunut: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Aiempien keskustelujen lataus ei onnistunut.
app-history-not-reopened = Keskustelun avaus ei onnistunut.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Uloskirjautuminen ei onnistunut: { $error }
app-worktree-not-moved = Siirto ei onnistunut: { $worktrees } ({ $reason }).
app-worktree-not-moved-first = ”{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, ”{ $worktree }”
app-sidebar-not-kept = Sivupalkin tilan tallennus ei onnistunut. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Käytettävissä
app-agent-logged-out = Ei kirjautuneena
app-agent-unknown = Tarkistus ei onnistunut
app-agy-missing = Ohjelmaa agy ei löydy (lisää se PATH-polkuun tai anna sen sijainti muuttujassa GASHO_AGY_BIN)
app-agy-hub-outdated = Käyttö edellyttää Gasho-palvelimen päivitystä vähintään versioon { $version }

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Avoin
app-ref-draft = Luonnos
app-ref-done = Valmis
app-ref-not-planned = Ei suunnitteilla
app-ref-merged = Yhdistetty
app-ref-closed = Suljettu
app-ref-issue-opened = avasi tämän { $date }
app-ref-pr-opened = avasi tämän { $date }
app-ref-pr-merged = · suljettu { $date }
app-ref-files = { $count ->
    [one] { $count } tiedosto
   *[other] { $count } tiedostoa
}
app-ref-no-changes = Ei muutoksia
app-ref-sub-issues = Sub-issuet { $done }/{ $total }
app-ref-no-sub-issues = Ei sub-issueita
app-ref-comments = { $count ->
    [one] { $count } kommentti
   *[other] { $count } kommenttia
}
app-ref-closed-on = Suljettu { $date }
app-ref-missing = Kohdetta #{ $number } ei löydy
app-ref-failed = Lataus GitHubista ei onnistunut
app-ref-gh-logged-out = gh ei ole kirjautunut tällä koneella. Suorita päätteessä gh auth login, niin tiedot näkyvät.
app-ref-rate-limit = API:n raja tuli täyteen. Yritä hetken kuluttua uudelleen.
app-ref-gh-missing = Tälle koneelle ei ole asennettu gh:ta.

## Small parts

app-resize-tip = Muuta leveyttä vetämällä (palauta kaksoisnapsauttamalla)
app-undo = Kumoa
app-badge = { $count ->
    [one] { $count } istunto odottaa sinua
   *[other] { $count } istuntoa odottaa sinua
}
app-desktop-comment = { $name } natiivina sovelluksena

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Asetustiedoston sijaintia ei voi päätellä (aseta { $variable })
app-config-failed = Asetustiedostoa ei voi lukea tai kirjoittaa: { $error }
app-settings-not-kept = Asetusten tallennus ei onnistunut. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Tätä laitetta ei ole rekisteröity.
app-hub-shuts-out = Gasho-palvelin ei salli yhteyksiä tämän laitteen verkosta. Tarkista palvelimen asetukset (GASHO_ALLOW_NETS) tai käytä https://-alkuista URL:ää.
app-hub-too-old = Tämä gasho-hub on liian vanha. Sen protokolla on { $protocol }, ja tämä sovellus tukee versioita { $from }–{ $to }.
app-hub-too-new = Tämä GPUI-sovellus on liian vanha. gasho-hubin protokolla on { $protocol }, ja tämä sovellus tukee versioita { $from }–{ $to }.
app-hub-url = URL:n alussa on oltava http:// tai https://: { $url }
app-hub-not-there = { $url } ei vastaa niin kuin Gasho-palvelin ({ $why }). { $then }
app-hub-not-where-told = { $hub }, johon { $url } ohjaa, ei vastaa niin kuin Gasho-palvelin ({ $why })
app-hub-unreachable = Yhteys Gasho-palvelimeen ei onnistu.
app-hub-status = { $path } palautti tilakoodin { $status }
app-hub-status-alone = Gasho-palvelin palautti tilakoodin { $status }
app-hub-status-why = Gasho-palvelin palautti tilakoodin { $status }: { $why }
app-hub-odd-answer = Polun { $path } vastaus ei ole Gasho-palvelimen muodossa
app-hub-not-ok = { $path } palautti ok: false
app-hub-not-json = Polun { $path } vastaus ei ole JSON, jossa on { "{" }"hub"{ "}" }
app-hub-not-url = Polun { $path } hub-arvo ei ole URL: { $value }
app-hub-redirect-not-followed = Sovellus ei vaihda automaattisesti osoitteeseen, johon { $path } ohjaa. Jos siirsit palvelimen, rekisteröi tämä laite uudelleen uutta URL:ää käyttäen.
app-hub-not-followed = Sovellus ei vaihda automaattisesti osoitteeseen { $hub }, johon { $path } ohjaa. Jos siirsit palvelimen, rekisteröi tämä laite uudelleen uutta URL:ää käyttäen.
app-hub-no-cookie = Gasho-palvelimen vastauksessa ei ole gasho_device-evästettä
app-hub-refused-too-often = Liian monta yritystä. Odota muutama minuutti ja anna koodi sitten uudelleen.
app-hub-refused-code = Koodi on virheellinen, jo käytetty tai vanhentunut.
app-hub-refused = Virhe ({ $status }): { $why }
app-hub-answer-unread = Vastausta ei voi lukea: { $error }
app-hub-file-unread = Tiedoston luku ei onnistunut ({ $status })
app-hub-file-unread-why = Tiedoston luku ei onnistunut ({ $status }): { $why }
app-hub-file-cut = Tiedostoa ei voitu lukea kokonaan: { $error }
app-hub-file-cut-or-changed = Yhteys katkesi kesken tai tiedosto muuttui lukemisen aikana
app-hub-file-size-unknown = Tiedoston kokoa ei saatu selville
app-hub-file-refused = Työpalvelin ei voinut lukea tätä tiedostoa (403)
app-hub-file-gone = Tiedostoa ei ole (se on poistettu tai siirretty)
app-hub-file-offline = Tiedostoa ei voitu lukea, koska työpalvelin on offline-tilassa (503)
app-hub-file-no-answer = Työpalvelin ei vastannut (504)
app-hub-file-too-large = Tiedosto on liian suuri (raja { $limit } MiB)
app-hub-image-failed = Kuvan luku ei onnistunut: { $error }
app-hub-image-unread = Kuvan luku ei onnistunut ({ $status })
app-hub-download-failed = Tiedoston lataus ei onnistunut ({ $status })
app-hub-download-failed-why = Tiedoston lataus ei onnistunut ({ $status }): { $why }
app-hub-save-cut = Tiedostoa ei voitu tallentaa kokonaan: { $error }
app-hub-save-not-placed = Tiedostoa ei voitu siirtää tallennuspaikkaan: { $error }
app-hub-no-temporary = Väliaikaistiedoston luonti ei onnistunut
app-hub-no-temporary-why = Väliaikaistiedoston luonti ei onnistunut: { $error }
app-hub-no-connection = Yhteys gasho-hubiin ei onnistu: { $error }
app-hub-component-refused = Komponentin lataus ei onnistunut ({ $status })
app-hub-component-refused-why = Komponentin lataus ei onnistunut ({ $status }): { $why }
app-hub-component-failed = Komponentin lataus ei onnistunut: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Toinen päivitys on käynnissä. Odota, että se valmistuu.
app-update-unreachable = Yhteys lataussivustoon ei onnistu: { $error }
app-update-status = Lataussivusto palautti tilakoodin { $status }
app-update-answer-unread = Lataussivuston vastausta ei voi lukea: { $error }
app-update-cut = Lataus katkesi kesken: { $error }
app-update-no-folder = Päivitykselle ei voi luoda kansiota: { $error }
app-update-no-lock = Päivityksen lukitus ei onnistu: { $error }
app-update-not-written = Ladattua tiedostoa ei voi tallentaa: { $error }
app-update-wrong-size = Tiedoston { $file } koko on { $came }{ "\u00A0" }t, mutta lataussivuston mukaan sen pitäisi olla { $told }{ "\u00A0" }t
app-update-wrong-sha256 = Tiedoston { $file } SHA-256 ei vastaa lataussivuston ilmoittamaa
app-update-not-unpacked = Tiedostoa { $file } ei voi purkaa: { $error }
app-update-bad-path = Arkistossa on linkki tai arkiston ulkopuolelle johtava polku: { $path }
app-update-without-app = Tiedostossa { $file } ei ole tätä sovellusta
app-update-no-program = Arkistossa ei ole suoritettavaa ohjelmaa
app-update-not-run = Uutta versiota ei voi suorittaa: { $error }
app-update-run-failed = Uutta versiota ei voi suorittaa ({ $status })
app-update-says-nothing = Uusi versio ei kerro, mikä sovellus se on
app-update-says-unread = Uuden version vastausta ei voi lukea
app-update-other-app = Arkistossa on { $found } eikä { $told }
app-update-not-started = Päivitysprosessia ei voi käynnistää: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Yhteys osoitteeseen { $url } ei onnistu: { $error }
app-ws-cookie = Tallennettua tunnistetta ei voi lisätä evästeeseen
app-ws-no-wait = WebSocketin odotusta ei voi valmistella: { $error }
app-ws-no-thread = WebSocketin säiettä ei voi käynnistää: { $error }
app-ws-handshake = Kättely aikakatkaistiin
app-ws-ping = gasho-hub ei vastaa pingiin
app-ws-closed = gasho-hub sulki yhteyden
app-ws-closed-code = gasho-hub sulki yhteyden ({ $code })
app-ws-closed-why = gasho-hub sulki yhteyden ({ $code }: { $reason })
app-ws-cut = Yhteys gasho-hubiin katkesi
app-ws-kind = Tällaista yhteyttä ei voi odottaa
app-ws-address = Osoitetta ei löydy: { $host }
app-ws-full = Ei voitu lähettää, koska gasho-hub ei ota viestejä vastaan
app-ws-too-large = Viestiä ei voitu lähettää, koska se on liian suuri

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Sivulta puuttuu gashoHost
app-page-version = gashoHostin versiot eivät täsmää (sivu: { $page }, tämä sovellus: { $app })
app-page-stopped = Sovellus pysähtyi: { $error }
app-page-no-reason = Sivu ei kertonut syytä
app-page-no-answer = Sivu ei vastannut
app-direct-registers-both = Myös tämän koneen gasho-daemon rekisteröidään, ja otsikot ja asetukset säilyvät.
app-direct-back = Käytä rekisteröimättä
app-direct-moved = Tämän koneen gasho-daemon on rekisteröity Gasho-palvelimeen. Rekisteröi myös tämä laite, niin voit jatkaa siitä, mihin jäit.
app-direct-not-registered = Tämän koneen gasho-daemonin rekisteröinti ei onnistunut: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Android-sovellus ei antanut hostia
