# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Valmis
turns-state-ask = Kysymys
turns-state-wait = Odottaa
turns-state-working = Työskentelee
turns-state-progress = Kesken
turns-state-post = Julkaisu

## What the message box says while it is empty

turns-placeholder-reaction = Kirjoita, mitä sen pitää tehdä ja milloin
turns-placeholder-next = Lähetä jatkokehote
turns-placeholder-next-number = Lähetys aloittaa vuoron { $turn } ja siirtää uusimpaan
turns-placeholder-interrupt = Lähetä kehote kesken työn
turns-placeholder-interrupt-number = Lähetys liittyy vuoron { $turn } työhön
turns-placeholder-after-work = Kehote, joka lähetetään tämän työn jälkeen
turns-placeholder-after-work-number = Lähetys aloittaa vuoron { $turn } tämän työn jälkeen

## The button to the latest turn, over the message box

turns-latest = Takaisin uusimpaan (vuoro { $turn })
turns-latest-working = Vuoro { $turn } työn alla · Näytä
turns-latest-waiting = Vuoro { $turn } odottaa sinua · Näytä
turns-latest-ask = Vuorossa { $turn } on kysymys sinulle · Näytä
turns-latest-done = Vuoro { $turn } on valmis · Näytä

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count ->
    [one] { $count } aiempi
   *[other] { $count } aiempaa
}
turns-preview = Vuoro { $turn } · { $from } → { $to }
turns-preview-state = Vuoro { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = Sinä: { $prompt }

## The list of the turns

turns-list = Luettelo
turns-list-all = { $count ->
    [one] { $count } vuoro, uusin ensin
   *[other] { $count } vuoroa, uusin ensin
}
turns-list-found = { $count ->
    [one] { $count } vuoro
   *[other] { $count } vuoroa
}
turns-list-none = Ei vastaavia vuoroja
turns-list-gap = — Ei mitään välillä { $from }–{ $to }

## A turn's page

turns-heading = Vuoro { $turn } · Sinä
turns-heading-at = Vuoro { $turn } · Sinä · { $time }
turns-heading-post = Vuoro { $turn } · { $name } ajettiin · { $time }
turns-post-event = Tapahtuma: { $event }
turns-post-ran = { $name } ajettiin
turns-answers-ask = Vastaa vuoron { $turn } kysymykseen
turns-answered-by = Vastauksesi: ”{ $prompt }” (vuoro { $turn })
turns-took = { $time } · { $minutes } min
turns-added = Lisätty
turns-added-at = Lisätty · saapui klo { $time }
turns-stop-hook = Stop-hook jatkoi työtä
turns-steps-hidden = Piilossa: { $said ->
    [one] { $said } väliviesti
   *[other] { $said } väliviestiä
} ja { $tools ->
    [one] { $tools } työkalukutsu
   *[other] { $tools } työkalukutsua
}
turns-steps-show = Näytä ne
turns-steps-hide = Piilota

## A turn just sent, or under way

turns-sent-sending = Lähetetään…
turns-sent-starting = Aloitetaan työtä…
turns-working-tool = Työskentelee · työkalukutsu { $call }
turns-answer-comes = Vastaus tulee tähän, kun työ on valmis.
turns-waiting = Odottaa sinua
turns-waiting-tip = Vastaa viestikentässä

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = Sallittu: { $what }
turns-answer-always = Sallittu tästä lähtien: { $what }
turns-answer-deny = Kielletty: { $what }
turns-answer-question = Kysymykseen vastattu: { $what }
turns-answer-approve = Suunnitelma hyväksytty
turns-answer-revise = Suunnitelmaan pyydetty muutoksia: { $what }

## Skills

turns-skill = Taito
turns-skill-started = { $skill } aloitettiin
turns-skills-used = Käytetyt taidot
turns-skill-by-person = Kirjoitit itse
turns-skill-by-claude = Claude käytti
turns-skill-args = Argumentit
turns-skill-tools = { $count ->
    [one] { $count } työkalukutsu sen aikana
   *[other] { $count } työkalukutsua sen aikana
}
turns-skill-using = Käytössä { $skill }
turns-skill-using-since = Käytössä { $skill } · klo { $time } alkaen

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Luodaan
turns-reply-complete = Valmis
turns-reply-error = Virhe
turns-reply-cancelled = Keskeytetty
turns-working-since = Työskentelee · klo { $time } alkaen
turns-reply-haiku = Haikun kirjoittama otsikko
turns-reply-regenerate = Luo uudelleen
turns-reply-not-regenerated = Vastausta ei voitu luoda uudelleen: { $error }
turns-reply-not-sent = Kehotteen lähetys ei onnistunut.
turns-reply-maybe-sent = Kehotetta ei ehkä lähetetty. Jos sitä ei näy keskustelussa, yritä uudelleen.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP on päällä tilin asetuksissa
turns-cvp-on = CVP on päällä

## What the agent does while it works

turns-now = Juuri nyt
turns-awaiting-what = Odotetaan
turns-awaiting-then = Sen jälkeen
turns-told = Mitä se kirjoitti
turns-activity-empty = Mitään ei ole vielä tehty
turns-activity-waiting = Valmiudessa
turns-activity-more = { $count ->
    [one] { $count } vaihe lisää
   *[other] { $count } vaihetta lisää
}
turns-activity-less = Näytä vähemmän

## Its steps, and the tool calls in them

turns-steps = Vaiheet
turns-steps-done = { $done }/{ $count } valmiina
turns-waiting-steps = Vaiheet
turns-waiting-steps-at = Vaihe { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } työkalukutsu
   *[other] { $count } työkalukutsua
}
turns-step-errors = { $count ->
    [one] { $count } virhe
   *[other] { $count } virhettä
}
turns-step-running = Käynnissä
turns-step-success = Onnistui
turns-step-error = Virhe
turns-step-stopped = Pysäytetty
turns-step-no-result = Ei tulosta
turns-step-said = Väliviesti
turns-step-args = Argumentit
turns-step-no-args = (Ei mitään)

## What runs in the background

turns-background = Käynnissä taustalla
turns-background-still = Yhä käynnissä
turns-task-monitor = Seuranta
turns-task-agent = Aliagentti
turns-task-workflow = Työnkulku
turns-task-shell = Shell
turns-task-since = jo { $time }
turns-task-stop = Pysäytä
turns-task-stopping = Pysäytetään…
turns-task-stop-tip = Pysäyttää tämän Claude Coden tehtäväluettelossa ja kertoo siitä Claudelle
