# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Tilit
accounts-note = Kunkin työpalvelimen tilit: Claude Code, Codex, Antigravity ja API-yhteydet.
accounts-note-two-agents = Kunkin työpalvelimen Claude Code- ja Codex-tilit.
accounts-no-machines = Ei vielä työpalvelimia.
accounts-awaiting-machines = Odotetaan työpalvelinten luetteloa…
accounts-no-agents = Claude Codea tai Codexia ei löytynyt.
accounts-agents-untold = Tämä gasho-daemon ei ilmoita agenttien tilaa.
accounts-daemon-too-old = Tämä gasho-daemon ei tue kirjautumista tai tilin vaihtoa tällä sivulla. Päivitä se, niin voit käyttää niitä.
accounts-log-in-by-command = Kirjaudu suorittamalla tämä komento työpalvelimella.
accounts-none = Ei tilejä.
accounts-none-add = Ei tilejä. Lisää tili painikkeella +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API-yhteys
accounts-how-claude = Kirjaudu selaimessa ja liitä koodi
accounts-how-codex = Anna laitekoodi selaimessa
accounts-how-antigravity = Kirjaudu Googlella ja liitä koodi
accounts-how-api = Rekisteröi URL, malli ja API-avain

## An account

accounts-home = Tämän koneen nykyinen kirjautuminen
accounts-no-address = Tili ilman tunnettua osoitetta
accounts-this-one = tämä tili
accounts-state-ready = Käyttövalmis
accounts-state-logged-out = Ei kirjautuneena
accounts-state-unchecked = Tilan tarkistus ei onnistunut
accounts-state-unknown = Tila ei tiedossa
accounts-no-limits = Ei Claude.ai-tilausta, joten ei käyttörajoja
accounts-reading-usage = Ladataan käyttötietoja…

## The buttons of the list

accounts-add = Lisää tili
accounts-log-in = Kirjaudu
accounts-log-out = Kirjaudu ulos
accounts-make-default = Oletukseksi

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] { $count } Codex-vuoro on nyt käynnissä. Vaihto käynnistää Codexin uudelleen, jolloin vuoro pysähtyy. Vaihdetaanko silti?
   *[other] { $count } Codex-vuoroa on nyt käynnissä. Vaihto käynnistää Codexin uudelleen, jolloin vuorot pysähtyvät. Vaihdetaanko silti?
}
accounts-ask-log-out = Kirjataanko { $name } ulos?
accounts-ask-log-out-default = Kirjataanko { $name } ulos? Se on oletustili, joten oletukseksi palaa tämän koneen nykyinen kirjautuminen.
accounts-ask-log-out-of = Kirjataanko { $name } ulos ({ $provider })?
accounts-ask-log-out-in-use = { $name } on käytössä alla olevissa istunnoissa. Jos kirjaudut ulos, ne eivät voi jatkaa tällä tilillä. Kirjaudutaanko silti ulos?
accounts-ask-remove-api = Poistetaanko API-yhteys ”{ $name }”? Myös sen avain poistetaan tältä koneelta.
accounts-ask-remove-api-in-use = Alla olevat istunnot käyttävät API-yhteyttä ”{ $name }”. Jos poistat sen, ne eivät voi jatkaa sillä. Poistetaanko silti?
accounts-switch-now = Pysäytä ja vaihda
accounts-log-out-now = Kirjaudu ulos
accounts-remove-now = Poista

## What was done, under the accounts

accounts-logged-in = Kirjautuminen onnistui.
accounts-logged-out = { $name } kirjattiin ulos.
accounts-removed = { $name } poistettiin.
accounts-added = { $name } lisättiin.
accounts-cvp-on = CVP otettiin käyttöön: { $name }. Tämän tilin Opus-, Sonnet- ja Mythos-istunnoissa näkyy ”CVP” mallin nimen vieressä.
accounts-cvp-off = CVP poistettiin käytöstä: { $name }.
accounts-switched = Käytössä on nyt { $name }. Uudet istunnot käyttävät sitä.
accounts-switched-stopped = { $count ->
    [one] Käytössä on nyt { $name }. { $count } Codex-vuoro pysäytettiin.
   *[other] Käytössä on nyt { $name }. { $count } Codex-vuoroa pysäytettiin.
}
accounts-default-set = { $name } on nyt oletus ({ $provider }). Uudet istunnot käyttävät sitä.
accounts-default-set-stopped = { $count ->
    [one] { $name } on nyt oletus ({ $provider }). { $count } Codex-vuoro pysäytettiin.
   *[other] { $name } on nyt oletus ({ $provider }). { $count } Codex-vuoroa pysäytettiin.
}
accounts-failed = Toiminto ei onnistunut.

## A login under way

accounts-open-login-page = Avaa kirjautumissivu
accounts-copy-url = Kopioi URL
accounts-login-page = 1. Avaa kirjautumissivu ja kirjaudu.
accounts-login-enter-code = 2. Anna tämä koodi sivulla.
accounts-login-paste-code = 2. Liitä koodi, jonka sivu näyttää kirjautumisen jälkeen.
accounts-code = Koodi
accounts-send-code = Lähetä
accounts-login-waiting = Odotetaan kirjautumista…
accounts-cancel-login = Peruuta

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Lisää tili: { $provider }
accounts-add-api-title = Rekisteröi API-yhteys
accounts-add-saved-on = Tallennetaan työpalvelimelle { $machine }
accounts-add-done = Lisätty: { $detail }
accounts-step-page = Avaa kirjautumissivu ja kirjaudu
accounts-step-google = Kirjaudu Google-tililläsi
accounts-step-enter-code = Anna tämä koodi sivulla
accounts-step-paste-code = Liitä koodi, jonka sivu näyttää kirjautumisen jälkeen
accounts-step-paste-code-google = Liitä sivun näyttämä valtuutuskoodi
accounts-step-wait = Odota, että kirjautuminen valmistuu
accounts-login-starting = Aloitetaan kirjautumista…
accounts-login-again = Aloita uudelleen
accounts-login-not-started = Kirjautumisen aloitus ei onnistunut.
accounts-code-refused = Koodi ei kelvannut.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = Anthropic-yhteensopivan API:n URL
accounts-api-model = Mallin nimi
accounts-api-context = Konteksti, valinnainen
accounts-api-key = API-avain
accounts-api-key-note = Tallennetaan vain tälle työpalvelimelle. Gasho-palvelin ei säilytä sitä.
accounts-api-key-show = Näytä avain
accounts-api-key-hide = Piilota avain
accounts-api-name-wrong = Nimessä on oltava 1–{ $max } merkkiä, eikä siinä saa olla ohjausmerkkejä.
accounts-api-model-wrong = Mallin nimessä on oltava 1–{ $max } merkkiä, eikä siinä saa olla ohjausmerkkejä.
accounts-api-context-wrong = Kontekstin on oltava 1–{ $max } tokenia.
accounts-api-key-wrong = API-avaimen on oltava yksi 1–{ $max } tavun rivi ilman välilyöntejä ja ohjausmerkkejä.
accounts-api-url-wrong = URL ei kelpaa.
accounts-api-url-scheme = URL:n alussa on oltava https:// tai http://.
accounts-api-url-login = URL ei saa sisältää käyttäjänimeä tai salasanaa.
accounts-api-url-far = http-URL toimii vain tälle koneelle, yksityiselle osoitteelle tai Tailscale-osoitteelle. Käytä muulloin https-osoitetta.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Vaihda tiliä
accounts-switch-about = Tauottaa tämän istunnon ja jatkaa samaa keskustelua valitsemallasi tilillä. Kehotteiden välimuisti tyhjenee, joten seuraava vastaus kestää kauemmin ja kuluttaa käyttörajaa enemmän.
accounts-switch-about-paused = Tämä istunto on tauolla. Kun se seuraavan kerran jatkuu, se käyttää valitsemaasi tiliä.
accounts-switch-current = Nykyinen tili: { $name }
accounts-switch-run = Vaihda
accounts-switch-running = Vaihdetaan…
accounts-switch-failed = Tilin vaihto ei onnistunut.
accounts-switch-not-claude = Vain Claude Code -istunnot voivat vaihtaa tiliä.
accounts-switch-api-stays = API-yhteyttä käyttävä keskustelu ei voi vaihtaa toiseen tiliin (jotta sen sisältöä ei lähetetä toiseen palveluun).
accounts-switch-in-turn = Tiliä ei voi vaihtaa kesken vuoron. Vaihda, kun istunto on valmis uuteen kehotteeseen.
accounts-switch-input-waits = Kehote odottaa vuoroaan lähetettäväksi. Vaihda, kun se on lähetetty ja istunto on valmis uuteen kehotteeseen.
accounts-switch-background = Taustalla on työ käynnissä. Vaihda, kun se on valmis tai olet pysäyttänyt sen.
accounts-switch-no-target = Ei tiliä, johon vaihtaa. Kirjaudu Tilit-sivulla.
