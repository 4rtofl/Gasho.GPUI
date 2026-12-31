# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho-palvelin
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } työpalvelin
   *[other] { $count } työpalvelinta
}
together-names-senju = { $count ->
    [one] { $count } Senju
   *[other] { $count } Senjua
}
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = Versio { $version } on saatavilla
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Päivitettävissä: { $names }
# …or does not.
together-summary-can-close = Päivitettävissä: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] Päivitetäänkö { $count } kohde versioon { $version }?
   *[other] Päivitetäänkö { $count } kohdetta versioon { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] Päivitetäänkö { $count } kohde?
   *[other] Päivitetäänkö { $count } kohdetta?
}
together-ask-together = Päivitykset tehdään samanaikaisesti. Gashoa ei voi käyttää, ennen kuin ne ovat valmiit (1–2 minuuttia). Istunnot jatkuvat.
together-ask-back = Jos jokin ei käynnisty kunnolla, sen edellinen versio palautetaan automaattisesti.
# Only when this app is one of them.
together-ask-app-last = Lopuksi tämä sovellus käynnistetään uudelleen. Jos tekstiä on lähettämättä, siitä kysytään ensin.
# The last line of the dialog of one card's update.
together-ask-lock = Gashoa ei voi käyttää, ennen kuin päivitys on valmis.
together-ask-senju = Päivitetäänkö gasho-senju laitteessa ”{ $name }” versioon { $version }?
together-ask-senju-does = Asentaa version { $version }, vaihtaa siihen ja käynnistää gasho-senjun uudelleen. Jos tämä ei onnistu, mitään ei muuteta.
together-ask-senju-meanwhile = Uudelleenkäynnistyksen aikana (muutama sekunti) istunnot eivät voi ohjata tätä Senjua.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } kehote odottaa lähetystä. Vaihto tehdään, kun se on lähetetty. Jos se odottaa vielä 5 minuutin kuluttua, tämän työpalvelimen päivitys perutaan.
   *[other] { $count } kehotetta odottaa lähetystä. Vaihto tehdään, kun ne on lähetetty. Jos yksikin odottaa vielä 5 minuutin kuluttua, tämän työpalvelimen päivitys perutaan.
}
together-ask-requests = { $count ->
    [one] { $count } lupapyyntö odottaa. Uudelleenkäynnistyksen jälkeen siihen ei voi vastata Gashosta, joten vastaa päätteessä tai virallisessa sovelluksessa.
   *[other] { $count } lupapyyntöä odottaa. Uudelleenkäynnistyksen jälkeen niihin ei voi vastata Gashosta, joten vastaa päätteessä tai virallisessa sovelluksessa.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Katso muutokset GitHubista
together-ask-run = Päivitä

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] Päivitetään { $count } kohde
   *[other] Päivitetään { $count } kohdetta
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Päivitetään: { $name }
# …or does not.
together-lock-title-one-close = Päivitetään: { $name }
together-lock-sub = Gashoa ei voi käyttää, ennen kuin päivitys on valmis. Istunnot jatkuvat.
together-lock-leaving = Käynnistetään uudelleen versiolla { $version }…
together-lock-failed = Kaikkea ei voitu päivittää versioon { $version }
together-lock-failed-sub = { $count } on yhä edellisessä versiossa
together-lock-ready = Versio { $version } on valmiina
together-lock-ready-sub = Kun käynnistät sovelluksen uudelleen, lähettämättömät tekstit katoavat.
together-lock-ready-sub-files = Kun käynnistät sovelluksen uudelleen, lähettämättömät tekstit ja tallentamattomat tiedostomuutokset katoavat.
together-lock-done = Päivitetty versioon { $version }
together-lock-later = Myöhemmin
together-lock-reopen = Käynnistä uudelleen
together-lock-close = Sulje

## A line of the panel: the step one update is at

together-step-starting = Aloitetaan päivitystä
together-step-install = Asennetaan uutta versiota
together-step-check = Tarkistetaan, että se käynnistyy
together-step-check-hub = Tarkistetaan, että se käynnistyy ja avaa tietokannan
together-step-wait = Odotetaan jonossa olevien kehotteiden lähetystä
together-step-drain = Odotetaan käynnissä olevien komentojen valmistumista
together-step-restart = Vaihdetaan ja käynnistetään uudelleen
together-step-restart-hub = Vaihdetaan ja käynnistetään uudelleen
together-step-trial = Kokeillaan uutta versiota
# A step this version of the app does not know.
together-step-other = Käynnissä
together-step-download = Ladataan versiota { $version } ({ $percent }{ "\u00A0" }%)
together-step-checking = Tarkistetaan versiota { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Odotetaan muiden päivitysten valmistumista
together-step-ready = Versio { $version } on valmiina
together-step-leaving = Käynnistetään uudelleen versiolla { $version }…
together-step-done = Päivitetty

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Päivitys versioon { $version } ei onnistunut ({ $error }). Mitään ei muutettu.
together-failed-plain = Päivitys versioon { $version } ei onnistunut. Mitään ei muutettu.
together-rolled-back = Versio { $from } ei käynnistynyt, joten versio { $to } palautettiin automaattisesti.
together-timed-out = Päivitys versioon { $version } ei valmistunut 10 minuutissa, joten sen odottaminen lopetettiin.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Päivityksen aloitus versioon { $version } ei onnistunut. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Versio { $version } on nyt saatavilla. Päivitä uudelleen.
together-not-answered = Vastausta ei saatu.
together-gone = Päivitys ei onnistunut, koska rekisteröinti on poistettu.

## A Senju's card

# In its 「…」.
together-senju-update = Päivitä versioon { $version }
together-senju-cannot = Päivitys ei onnistu Gashosta.
