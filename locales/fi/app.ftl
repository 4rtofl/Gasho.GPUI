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
app-notification-open = Avaa

## Before the connection (src/ui/auth.rs)

app-connecting = Yhdistetään gasho-hubiin…
app-connect-failed = Yhteys gasho-hubiin ei onnistu
app-connect-failed-note = Tarkista palvelimen URL ja yhdistä uudelleen.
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

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Etusivu
app-worktree-not-listed = Tämä worktree ei ole sivupalkissa.
app-worktree-empty = Tässä worktreessä ei ole istuntoja. Käynnistä uusi istunto välilehtien oikealta puolelta painikkeella + tai avaa aiempi keskustelu vasemmalla olevasta historiasta.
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

app-new-name = Uusi nimi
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
app-no-server-launches = Mikään työpalvelin ei voi käynnistää istuntoa.
app-folder-missing = Anna kansio.
app-launched = Käynnistetty
app-launched-warning = Käynnistetty ({ $warning })
app-launch-failed = Käynnistys ei onnistunut
app-launch-failed-why = Käynnistys ei onnistunut: { $error }
app-not-launched = Käynnistys ei onnistunut.
app-not-launched-in = Uusi istunto worktreessä ”{ $worktree }”: { $why }
app-unknown-reason = syy ei tiedossa
app-register-folder-in-panel = Voit lisätä tämän kansion sivupalkin kohdasta ”Lisää repo”.
app-register-folder-in-menu = Voit lisätä tämän kansion suodatusvalikon kohdasta ”Lisää tai poista repoja…”.

## The open session (src/ui/mod.rs)

app-result-lost = Yhteys katkesi ennen tuloksen saapumista. Jos tämä ei mennyt perille, lähetä se uudelleen.
app-refused = gasho-hub ei hyväksynyt tätä: { $error }
app-send-failed = Lähetys ei onnistunut
app-send-failed-why = Lähetys ei onnistunut: { $error }
app-not-sent = Lähetys ei onnistunut.
app-sent-unknown = Yhteys Gasho-palvelimeen katkesi, joten kehote ei ehkä lähtenyt. Jos kehote saapuu Clauden työskennellessä, se näkyy keskustelussa vasta työn valmistuttua. Jos sitä ei näy, palauta se viestikenttään ja lähetä uudelleen.
app-sent-unknown-unread = Yhteys Gasho-palvelimeen katkesi, joten kehote ei ehkä lähtenyt. Jos kehote saapuu Clauden työskennellessä, se näkyy keskustelussa vasta työn valmistuttua. Yhteyskatkon aikainen keskustelu latautuu, kun vierität ylöspäin. Jos kehotetta ei näy sielläkään, palauta se viestikenttään ja lähetä uudelleen.
app-hub-connection-lost = Yhteys gasho-hubiin katkesi.
app-resume-unknown = Yhteys katkesi, joten istunto ei ehkä jatkunut.
app-stopped = Keskeytetty
app-stop-failed = Keskeytys ei onnistunut
app-task-not-stopped = Pysäytys ei onnistunut.
app-task-stop-failed = Pysäytys ei onnistunut
app-not-answered = Vastauksen lähetys ei onnistunut.
app-cancel-failed = Peruutus ei onnistunut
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
app-history-read-failed = Historian lataus ei onnistunut. { $error }
app-history-resume-failed = Jatkaminen ei onnistunut. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Uloskirjautuminen ei onnistunut: { $error }
app-not-marked-read = Luetuksi merkitseminen ei onnistunut: { $error }
app-worktree-not-moved = Worktreen ”{ $worktree }” siirto ei onnistunut ({ $reason }).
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

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Tämän laitteen rekisteröinti ei ole enää voimassa. Rekisteröi laite uudelleen.
app-hub-too-old = Tämä gasho-hub on liian vanha. Sen protokolla on { $protocol }, ja tämä sovellus tukee versioita { $from }–{ $to }.
app-hub-too-new = Tämä GPUI-sovellus on liian vanha. gasho-hubin protokolla on { $protocol }, ja tämä sovellus tukee versioita { $from }–{ $to }.
app-hub-url = URL:n alussa on oltava http:// tai https://: { $url }
app-hub-not-there = { $url } ei vastaa niin kuin gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, johon { $url } ohjaa, ei vastaa niin kuin gasho-hub ({ $why })
app-hub-no-answer = Yhteys ei onnistu: { $error }
app-hub-unreachable = Yhteys gasho-hubiin ei onnistu: { $error }
app-hub-status = { $what } palautti tilakoodin { $status }
app-hub-status-why = gasho-hub palautti tilakoodin { $status }: { $why }
app-hub-odd-answer = Polun { $path } vastaus ei ole gasho-hubin muodossa
app-hub-not-ok = { $path } palautti ok: false
app-hub-path-unread = Polkua { $path } ei voi lukea: { $error }
app-hub-not-json = Polun { $path } vastaus ei ole JSON, jossa on { "{" }"hub"{ "}" }
app-hub-not-url = Polun { $path } hub-arvo ei ole URL: { $value }
app-hub-no-cookie = gasho-hubin vastauksessa ei ole gasho_device-evästettä
app-hub-answer-unread = Vastausta ei voi lukea: { $error }
app-hub-file-unread = Tiedoston luku ei onnistunut ({ $status })
app-hub-file-unread-why = Tiedoston luku ei onnistunut ({ $status }): { $why }
app-hub-file-cut = Tiedostoa ei voitu lukea kokonaan: { $error }
app-hub-file-too-large = Tiedosto on liian suuri (raja { $limit } MiB)
app-hub-image-failed = Kuvan luku ei onnistunut: { $error }
app-hub-image-unread = Kuvan luku ei onnistunut ({ $status })
app-hub-download-failed = Tiedoston lataus ei onnistunut ({ $status })
app-hub-download-failed-why = Tiedoston lataus ei onnistunut ({ $status }): { $why }
app-hub-save-cut = Tiedostoa ei voitu tallentaa kokonaan: { $error }
app-hub-save-not-placed = Tiedostoa ei voitu siirtää tallennuspaikkaan: { $error }
app-hub-no-temporary = Väliaikaistiedoston luonti ei onnistunut
app-hub-no-temporary-why = Väliaikaistiedoston luonti ei onnistunut: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Yhteys osoitteeseen { $url } ei onnistu: { $error }
app-ws-cookie = Tallennettua tunnistetta ei voi lisätä evästeeseen
app-ws-no-wait = WebSocketin odotusta ei voi valmistella: { $error }
app-ws-no-thread = WebSocketin säiettä ei voi käynnistää: { $error }
app-ws-over = Yhteys gasho-hubiin on suljettu
app-ws-handshake = Kättely aikakatkaistiin
app-ws-ping = gasho-hub ei vastaa pingiin
app-ws-closed = gasho-hub sulki yhteyden
app-ws-closed-code = gasho-hub sulki yhteyden ({ $code })
app-ws-closed-why = gasho-hub sulki yhteyden ({ $code }: { $reason })
app-ws-kind = Tällaista yhteyttä ei voi odottaa
app-ws-address = Osoitetta ei löydy: { $host }
