# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Oletus ({ $model })
composer-model-default-note = Claude Coden oletusmalli (suositus)
composer-model-opus-note = Vaativaan työhön ja arjen tehtäviin
composer-model-fable-note = Kaikkein vaikeimpiin ongelmiin
composer-model-sonnet-note = Tehokas yksinkertaisiin tehtäviin
composer-model-haiku-note = Nopeimmat vastaukset lyhyisiin kysymyksiin
composer-model-now = Nykyinen malli
composer-model-api-note = API-yhteyden malli (ei vaihdettavissa)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Muut mallit
composer-switches-on-send = Vaihtuu, kun lähetät
composer-switches-on-send-simplify = Vaihtuu, kun lähetät (Yksinkertaista vastaukset: päällä)
composer-switches-on-send-to = Kun lähetät, käyttöön vaihtuu { $names }
composer-effort-low = Nopeus edellä
composer-effort-medium = Normaali
composer-effort-high = Harkitsee huolellisesti
composer-effort-xhigh = Harkitsee vielä huolellisemmin
composer-effort-max = Harkitsee niin huolellisesti kuin voi
composer-effort-and-ultracode = Effort ja Ultracode
composer-tools-heading = Työkalut
composer-tools-both = Ultracode ja Fast
composer-tools-simplify = Yksinkertaista vastaukset
composer-tools-simplify-on = Yksinkertaista vastaukset (päällä)
composer-tools-goal = Tavoite
composer-tools-goal-about = Seuraavasta viestistä tulee tavoite

## The message box

composer-placeholder = Kirjoita kehote agentille…
composer-chat-placeholder = Kirjoita viesti…
composer-read-only = Tähän istuntoon ei voi kirjoittaa Gashosta
composer-shell = Shell
composer-shell-tip = Merkillä ”!” alkava syöte suoritetaan Claude Coden shell-tilassa suoraan shell-komentona
composer-send = Lähetä
composer-send-run = Suorita
composer-send-schedule = Ajasta
composer-send-stop = Pysäytä (Esc)
composer-session-starting = Odotetaan istunnon käynnistymistä…
composer-session-ended = Tämä istunto on päättynyt

## The line under the message box

composer-hint-send = { $keys } lähettää
composer-hint-run = { $keys } suorittaa shell-komennon
composer-hint-break = { $keys } vaihtaa rivin
composer-hint-not-started-here = Istuntoa ei käynnistetty Gashosta, joten siihen ei voi lähettää
composer-too-long = Viesti on liian pitkä. Siinä voi olla enintään 20{ "\u00A0" }000 merkkiä.
composer-waiting-to-send = { $count ->
    [one] { $count } viesti odottaa. Se lähetetään, kun työ on valmis.
   *[other] { $count } viestiä odottaa. Ne lähetetään järjestyksessä, kun työ on valmis.
}
composer-waiting-elsewhere = Tähän pyyntöön ei voi vastata Gashosta. Vastaa päätteessä tai virallisessa sovelluksessa.
composer-unsent = Yhteys katkesi, joten viimeisin kehote ei ehkä mennyt perille.
composer-unsent-put-back = Palauta viestikenttään
composer-unsent-put-back-of = Palauta viestikenttään ({ $count } jäljellä)
composer-session-no-model = Tässä istunnossa ei voi vaihtaa mallia.
composer-session-no-effort = Tässä istunnossa ei voi vaihtaa Effortia.
composer-session-no-ultracode = Tässä istunnossa ei voi käyttää Ultracodea.
composer-session-no-fast = Tässä istunnossa ei voi käyttää Fastia.
composer-model-no-model = Nykyisestä mallista ei voi vaihtaa toiseen malliin.
composer-model-no-effort = Nykyisellä mallilla ei voi vaihtaa Effortia.
composer-model-no-ultracode = Nykyisellä mallilla ei voi käyttää Ultracodea.
composer-model-no-fast = Nykyisellä mallilla ei voi käyttää Fastia.

## Attachments (src/attachment.rs)

composer-attach = Liitä tiedostoja
composer-plus-tip = Liitä tiedostoja ja muuta
composer-drop = Liitä pudottamalla
composer-attach-not-to-shell = Shell-komentoon ei voi liittää tiedostoja
composer-attach-shell = Shell-komentoon ei voi liittää tiedostoja.
composer-attach-shell-remove = Shell-komentoon ei voi liittää tiedostoja. Poista liitteet.
composer-attach-too-many = { $count ->
    [one] Voit liittää vain { $count } tiedoston
   *[other] Voit liittää enintään { $count } tiedostoa
}
composer-attach-too-large = { $name } on yli { $size } Mt
composer-attach-too-large-together = Liitteitä voi olla yhteensä enintään { $size } Mt
composer-attach-too-large-to-send = Liitteitä voi olla yhteensä enintään { $size } Mt.
composer-attach-unreadable = Tiedoston { $name } luku ei onnistunut: { $error }
composer-attach-folder = { $name } on kansio, joten sitä ei voi liittää
composer-attach-not-a-file = { $name } ei ole tavallinen tiedosto, joten sitä ei voi liittää
composer-attach-problems = { $count ->
    [one] { $first } (ja { $count } muu)
   *[other] { $first } (ja { $count } muuta)
}

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } kehote lähetetty
   *[other] { $count } kehotetta lähetetty
}
composer-waiting-cancel = Peruuta
composer-waiting-sending = Lähetetään…
composer-waiting-until-done = Lähetetään, kun työ on valmis
composer-waiting-until-done-turn = Lähetetään, kun työ on valmis · siitä tulee vuoro { $turn }
composer-waiting-for-step = Menee perille nykyisen vaiheen jälkeen · ei voi peruuttaa
composer-waiting-until-step = Menee perille nykyisen vaiheen jälkeen
composer-waiting-for-answer = Menee perille, kun vastaat pyyntöön
composer-waiting-to-join = Liittyy edellisen kehotteen työhön

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Ajasta viesti
composer-schedule-at = { $date } klo { $hour }:{ $minute }
composer-schedule-sending = Lähetetään { $time } ({ $left })
composer-schedule-soon = hetken kuluttua
composer-schedule-in-minutes = { $count } min kuluttua
composer-schedule-in-hours = { $count } h kuluttua
composer-schedule-in-hours-minutes = { $hours } h { $minutes } min kuluttua
composer-schedule-in-days = { $count } päivän kuluttua
composer-schedule-in-days-hours = { $days } päivän { $hours } h kuluttua
composer-schedule-sends-note = { $sending }, vaikka Gasho olisi suljettu.
composer-schedule-failed = Ajastetun viestin lähetys ei onnistunut ({ $time })
composer-schedule-change = Muuta
composer-schedule-cancel = Peruuta
composer-schedule-dismiss = Ohita
composer-schedule-no-files = Viestiä, jossa on liitteitä, ei voi ajastaa. Poista liitteet tai älä ajasta.
composer-schedule-no-goal = Tavoitetta ei voi ajastaa. Poista Tavoite käytöstä tai älä ajasta.
composer-schedule-past = Lähetysaika on jo mennyt. Valitse toinen aika.
composer-schedule-not-kept = Ajastus ei onnistunut.
composer-schedule-not-canceled = Peruutus ei onnistunut.
composer-schedule-heading = Ajasta viesti
composer-schedule-edit-heading = Muuta lähetysaikaa
composer-schedule-time = Aika
composer-schedule-pick-later = Mennyttä aikaa ei voi valita.
composer-schedule-confirm = Vahvista
composer-schedule-not-changed = Ajan muutos ei onnistunut.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Vuoro { $turn } · { $heading }
composer-next-if-stopped = Jos pysäytät vastaamatta, seuraavaksi tulee ensimmäinen lähettämäsi kehote
composer-next-if-denied = Jos kiellät, seuraavaksi tulee ensimmäinen lähettämäsi kehote

## A permission request

composer-permission-heading = Lupapyyntö
composer-permission-input = Syöte
composer-permission-allow = Salli
composer-permission-always = Salli aina ({ $what })
composer-permission-always-tip = Sallii tästä lähtien kysymättä: { $what }
composer-permission-deny = Kiellä
composer-permission-deny-claude = Claude lopettaa työn ja odottaa seuraavaa kehotettasi
composer-permission-deny-agent = Kertoo agentille { $agent }, että kielsit, ja se vastaa siihen
composer-permission-old-daemon = Gashosta ei voi vastata, koska tämän työpalvelimen gasho-daemon on liian vanha. Vastaa päätteessä tai virallisessa sovelluksessa.

## A question

composer-question-from = { $agent } kysyy
composer-question-many = Voit valita useita
composer-question-as-message = Tähän kysymykseen ei voi vastata suoraan Gashosta. Kun vastaat, päätteessä oleva kysymys suljetaan ja vastauksesi lähetetään Claudelle seuraavana viestinä.
composer-question-answered = { $answered }/{ $total } vastattu
composer-question-sent = Lähetetty
composer-question-answer = Vastaa
composer-question-answer-all = Vastaa kaikkiin kysymyksiin
composer-question-stop = Pysäytä vastaamatta
composer-question-stop-claude = Pysäyttää Clauden vastaamatta. Claude odottaa seuraavaa kehotettasi.
composer-question-stop-agent = Palaa agentille { $agent } ilman vastausta
composer-question-bubble = ✋ Kysymys

## A question to answer in the terminal

composer-terminal-badge = Vastaa päätteessä
composer-terminal-expired = Kysymys vanheni, joten siihen ei voi enää vastata Gashosta. Vastaa päätteessä.
composer-terminal-undelivered = Tämä kysymys ei tullut Gashoon, joten siihen ei voi vastata täältä. Vastaa päätteessä.
composer-terminal-unanswerable = Tähän kysymykseen ei voi enää vastata Gashosta. Vastaa päätteessä.
composer-terminal-attach = Avaa tämän istunnon pääte suorittamalla tämä komento työpalvelimella (poistu painamalla Ctrl+]).
composer-terminal-list = Näytä istuntojen päätteet suorittamalla tämä komento työpalvelimella.
composer-terminal-pick = Etsi luettelosta tämän istunnon kansion ({ $folder }) nimi ja avaa se: { $command } (poistu painamalla Ctrl+]).
composer-terminal-pick-command = gasho-daemon attach <nimi>
composer-open-official-app = Avaa virallisessa sovelluksessa

## A plan to approve

composer-plan-heading = Suunnitelman hyväksyntä
composer-plan-question = { $agent } teki suunnitelman. Edetäänkö sen mukaan?
composer-plan-auto = Kyllä, auto-tilassa
composer-plan-edits = Kyllä, hyväksyn jokaisen muokkauksen
composer-plan-edits-tip = Pyytää luvan aina, kun tiedostoa muokataan
composer-plan-revise = Kerro, mitä muutetaan
composer-plan-send = Lähetä
composer-plan-stop = Pysäytä
composer-plan-stop-tip = Pysäyttää Clauden hyväksymättä suunnitelmaa. Claude odottaa seuraavaa kehotettasi.

## The work running in the background

composer-background-heading = Käynnissä taustalla
composer-background-show = Näytä taustalla käynnissä olevat
composer-background-hide = Piilota taustalla käynnissä olevat
composer-background-stop = Pysäytä
composer-background-stop-tip = Pysäyttää tämän Claude Coden tehtäväluettelossa. Claudelle kerrotaan, että se pysäytettiin.
composer-background-stop-all = Pysäytä kaikki
composer-background-stop-all-tip = Pysäyttää kaiken, mikä on käynnissä taustalla
composer-background-stopping = Pysäytetään…

## A paused session coming back

composer-resuming = Jatketaan: { $agent }.
composer-not-resumed = Jatkaminen ei onnistunut: { $error }
composer-resume-again = Yritä uudelleen
