# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Automaatiot
reactions-automations-list = Kaikki automaatiot
reactions-automations-none = Automaatioita ei ole. Voit luoda sellaisen pyytämällä sitä istunnossa, esimerkiksi ”Kun PR katselmoidaan, aja /auto-review-triage.”
reactions-with-chrome = Käyttää Chromea
reactions-with-chrome-tip = Sen käynnistämissä istunnoissa on Claude in Chrome
reactions-draft = Luonnos (tehtävää ja ajankohtaa ei ole vielä päätetty)
reactions-conditions = Ehdot: { $conditions }
reactions-folder-undecided = Ei vielä päätetty
reactions-prompt = Kehote
reactions-working-server = Työpalvelin
reactions-last-run = Viime ajo
reactions-never-ran = Ei koskaan

## The list of the Reactions

reactions-new = Uusi Reaction
reactions-group-draft = Luonnokset
reactions-group-enabled = Käytössä
reactions-group-paused = Tauolla
reactions-enabled = Käytössä
reactions-paused = Tauolla
reactions-none-yet = Ei vielä Reactioneja
reactions-none-yet-how = Luo Reaction valitsemalla emoji ja nimi. Päätä sitten sen keskustelussa, mitä se tekee ja milloin.
reactions-older-daemon = gasho-daemon on vanhentunut ({ $names }), joten siellä olevia automaatioita ei näytetä tässä. Päivitä se, niin ne näkyvät Reactioneina.

## A Reaction and its conversation

reactions-not-found = Reactionia ei löydy. Se on poistettu, tai sen työpalvelin on offline-tilassa.
reactions-chat-preparing = Valmistellaan keskustelua…
reactions-chat-failed = Keskustelun valmistelu ei onnistunut.
reactions-offline = Työpalvelin { $server } on offline-tilassa. Voit jatkaa keskustelua, kun yhteys palaa.
reactions-intro-draft = Päätä tässä keskustelussa, mitä se tekee ja milloin. Kirjoita esimerkiksi ”Kun katselmoinnissa pyydetään muutoksia repon 4rtofl/Gasho.Epic PR:ään, aja /auto-review-triage sen worktreessä.”
reactions-intro = Tässä keskustelussa voit muuttaa sen tapahtumaa, ehtoja ja kehotetta tai tauottaa sen. Jokaisen ajon tulos julkaistaan täällä.
reactions-pause = Tauota
reactions-resume = Jatka
reactions-resume-undecided = Voit ottaa sen käyttöön, kun on päätetty, mitä se tekee ja milloin
reactions-run-now = Aja nyt
reactions-run-undecided = Voit ajaa sen, kun on päätetty, mitä se tekee ja milloin
reactions-run-needs-pr = Tämä Reaction toimii PR:n haaran worktreessä, joten sitä ei voi ajaa nyt ilman PR:ää
reactions-run-needs-session = Tämä Reaction toimii pysähtyneen istunnon kansiossa, joten sitä ei voi ajaa nyt ilman pysähtynyttä istuntoa
reactions-edit = Vaihda nimi ja emoji
reactions-delete-note = Poistaa myös sen keskustelun.

## Its dialog

reactions-new-note = Valitse sivupalkissa ja luettelossa näkyvä emoji ja nimi. Luonnin jälkeen päätät keskustelussa, mitä se tekee ja milloin.
reactions-edit-note = Vaihda sivupalkissa ja luettelossa näkyvä emoji ja nimi.
reactions-emoji = Kuvakkeen emoji
reactions-no-emoji = Ei emojia (nimen alkukirjaimet)
reactions-create = Luo
reactions-creating = Luodaan…
reactions-name-empty = Anna nimi.
reactions-name-long = Nimessä voi olla enintään { $max } merkkiä.
reactions-name-taken = Tällä työpalvelimella on jo samanniminen Reaction.
reactions-not-created = Luonti ei onnistunut.
reactions-not-run = Ajo ei onnistunut.

## What starts it (src/automation.rs)

reactions-when-review = Kun repon { $repo } PR katselmoidaan
reactions-when-checks = Kun CI valmistuu repon { $repo } PR:ssä
reactions-when-comment-issue = Kun repon { $repo } issue saa kommentin
reactions-when-comment-pr = Kun repon { $repo } PR saa kommentin
reactions-when-comment = Kun repon { $repo } issue tai PR saa kommentin
reactions-when-review-request = Kun repon { $repo } PR:lle pyydetään katselmointia
reactions-when-days = Viikoittain { $days } klo { $time }
reactions-when-every-day = Joka päivä klo { $time }
reactions-when-stopped-question = Kun istunto pysähtyy kysymykseen
reactions-when-stopped-ended = Kun istunnon vuoro päättyy
reactions-when-stopped-either = Kun istunto pysähtyy kysymykseen tai sen vuoro päättyy
reactions-when-stopped = Kun istunto pysähtyy
reactions-when-unknown = Tämä Gashon versio ei osaa lukea tätä käynnistintä
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = PR:n haaran worktree
reactions-folder-of-stopped = Pysähtyneen istunnon kansio

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = katselmoija { $author }
reactions-if-approved = hyväksytty
reactions-if-changes-requested = muutoksia pyydetty
reactions-if-commented = kommentoitu
reactions-if-verdict = arvio on { $state }
reactions-if-body = tekstissä on ”{ $body }”
reactions-if-success = tarkistukset läpäisty
reactions-if-failure = tarkistukset epäonnistuivat
reactions-if-result = tulos on { $state }
reactions-if-comment-by = kommentoija { $author }
reactions-requested-of = pyydetty käyttäjältä { $reviewer }
reactions-requested-of-me = pyydetty sinulta
reactions-pr-of = PR:n tekijä { $author }
reactions-if-session-in = istunto kansiossa { $folder }
reactions-if-question = kysymyksessä on ”{ $body }”
reactions-if-last-reply = viimeisessä vastauksessa on ”{ $body }”
reactions-if-question-or-reply = kysymyksessä tai viimeisessä vastauksessa on ”{ $body }”

## The event that ran it

reactions-event-review = Katselmointi
reactions-event-checks = CI valmistui
reactions-event-comment = Kommentti
reactions-event-review-request = Katselmointipyyntö
reactions-event-question = Istunnon kysymys
reactions-event-turn-ended = Vuoro päättyi
reactions-event-stopped = Istunto pysähtyi
reactions-event-schedule = Ajastus: { $time }
reactions-event-manual = Ajettu käsin
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = hyväksytty
reactions-verdict-changes-requested = muutoksia pyydetty
reactions-verdict-commented = kommentoitu
reactions-result-success = läpäisty
reactions-result-failure = epäonnistui

## What came of a run

reactions-skipped-no-worktree = Ohitettu, koska worktreetä ei ole
reactions-skipped-daily-limit = Ohitettu, koska päiväraja tuli täyteen
reactions-not-started = Käynnistys ei onnistunut
reactions-running = Käynnissä
reactions-no-reply = Ei vastaustekstiä
reactions-open-session = Avaa istunto
reactions-session-ended = Istunto päättynyt

## The records of the runs

reactions-history = Historia
reactions-history-note = Mitä Reactionit tekivät kullakin ajokerralla
reactions-filter-automations = Suodata nimen tai tapahtuman mukaan
reactions-filter = Suodata nimen tai tapahtuman mukaan
reactions-runs = { $count ->
    [one] { $count } ajo
   *[other] { $count } ajoa
}
reactions-no-runs = Ei vielä ajoja.
reactions-runs-shown = Näytetään { $shown }/{ $total }
reactions-runs-more = Näytä { $count } lisää
reactions-column-time = Aika
reactions-column-automation = Automaatio
reactions-column-event = Tapahtuma
reactions-column-result = Tulos
reactions-sort-none = Lajittelu: oletus
reactions-sort-time = Lajittelu: aika
reactions-sort-automation = Lajittelu: automaatio
reactions-sort-reaction = Lajittelu: Reaction
reactions-name-deleted = { $name } (poistettu)
reactions-history-not-loaded = Historian lataus ei onnistunut.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Tapahtuma:{ " " }
reactions-post-skipped = Ohitettu
reactions-post-done = Valmis
reactions-post-working = Työskentelee…
reactions-post-no-reply = Vastaustekstiä ei ole.
