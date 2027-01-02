# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orkestrointi

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Tästä istunnosta tulee orkestroija: se delegoi työtä muiden agenttien ja mallien istunnoille ja kokoaa tulokset yhteen.
orchestration-commander-model = Orkestroijan malli
orchestration-launch = Käynnistä orkestrointi…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } ({ $agent })
orchestration-limit-of-account = { $limit } ({ $agent }, { $account })
orchestration-limit-of-model = Raja: { $model }
orchestration-reached = { $limit } on saavutettu.
orchestration-used = { $limit } – käytetty { $percent }{ "\u00A0" }%.
orchestration-near = { $limit } on lähes saavutettu.
orchestration-as-reached = { $limit } oli saavutettu
orchestration-as-used = { $limit } – käytetty { $percent }{ "\u00A0" }%
orchestration-as-near = { $limit } oli lähes saavutettu
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Se on jo nollautunut.
orchestration-stays-once-usable = Voit jatkaa tässä keskustelussa, kun malli on taas käytettävissä
orchestration-stays-after-reset = Voit jatkaa tässä keskustelussa rajan nollauduttua
orchestration-stays = Voit jatkaa tässä keskustelussa entiseen tapaan
orchestration-not-switched = ”Älä vaihda”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Orkestroinnin siirto
orchestration-handoff-about = ”Siirrä ja jatka” tekee valitsemastasi mallista uuden orkestroijan. Se saa tiedon vaiheiden edistymisestä, ottaa käynnissä olevan työn hoitaakseen ja jatkaa siitä. Tämä keskustelu säilyy.
orchestration-handoff-none = Mikään malli ei voi jatkaa työtä juuri nyt: mallit eivät ole käytettävissä tai niiden raja on lähes saavutettu. Tämä keskustelu säilyy.
orchestration-handoff-best = Suositus
orchestration-handoff-keep = Älä vaihda
orchestration-handoff-go = Siirrä ja jatka
orchestration-handoff-going = Siirretään…
orchestration-handoff-failed = Se ei onnistunut. Yritä uudelleen.
orchestration-handoff-notice = Istunnon ”{ $session }” siirto: { $says }
orchestration-rerouted = Malli vaihdettu: { $from } → { $to }
orchestration-trust = Kansioon luottaminen
orchestration-trust-asks = Luotetaanko tähän kansioon ja käynnistetäänkö ”{ $name }”?
orchestration-trust-about = Jos luotat kansioon, Claude Code voi lukea ja kirjoittaa sen tiedostoja ja suorittaa komentoja. Kansion asetukset ja hookit voivat toimia kysymättä sinulta. Claude Code muistaa valintasi, eikä sitä kysytä uudelleen.
orchestration-trust-changed = Claude Coden varoitukset ovat muuttuneet, joten kansioon ei vielä luoteta. Tarkista uudet varoitukset ja vastaa uudelleen.
orchestration-trust-refusing = ”Älä luota”: tehtävä ei käynnisty, ja orkestroija saa siitä tiedon
orchestration-trust-refuse = Älä luota
orchestration-trust-go = Luota ja käynnistä
orchestration-trust-going = Käynnistetään…
orchestration-trust-notice = Luottaminen tehtävän ”{ $name }” kansioon: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } ei ole asennettuna
orchestration-logged-out = Agenttiin { $agent } ei ole kirjauduttu
orchestration-untold = Agentin { $agent } tilan tarkistus ei onnistunut
orchestration-no-account = Tätä API-yhteyttä ei ole

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } rooli · { $changed }
   *[other] { $count } roolia · { $changed }
}
orchestration-value-built-in = sisäänrakennetut oletukset
orchestration-value-changed = muutettu
orchestration-needs-update = Vaatii päivityksen
orchestration-old-hub = Tähän tarvitaan Gasho-palvelin (gasho-hub), joka osaa tallentaa nämä asetukset. Kun päivität gasho-hubin, voit muuttaa niitä täällä.
orchestration-old-daemon = Millään työpalvelimella ei ole gasho-daemonia, joka tukee näitä asetuksia. Kun päivität gasho-daemonin, voit muuttaa niitä täällä.
orchestration-not-saved-yet = Tässä näkyviä asetuksia ei ole vielä tallennettu. Muut laitteesi ja gasho-daemon käyttävät yhä aiempia asetuksia.
orchestration-not-kept = Tallennus ei onnistunut: { $why }
orchestration-discard = Hylkää muutokset
orchestration-save-again = Tallenna uudelleen
orchestration-reset = Palauta oletukset
orchestration-reset-ask = Poistetaanko kaikki orkestroinnin asetukset ja palautetaanko sisäänrakennetut oletukset? Myös lisäämäsi roolit ja muokkaamasi vahvuudet poistetaan.
orchestration-reset-confirm = Palauta sisäänrakennetut oletukset

## Its orchestrator

orchestration-commander = Orkestroija
orchestration-commander-about = Malli, joka on valmiiksi valittuna, kun otat käyttöön kohdan ”Orkestrointi” istuntoa käynnistäessäsi
orchestration-commander-none = Ei asetettu (valitaan käynnistettäessä)
orchestration-own-model = Oletusmalli
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API-yhteys)
orchestration-api-of = API-yhteys ({ $agent })

## Its roles

orchestration-roles = Roolien mallit
orchestration-roles-about = Roolit töille, joita orkestroija delegoi. Roolin saa ylhäältä lukien ensimmäinen ehdokas, joka on käytettävissä. Sama kaikilla laitteilla.
orchestration-role = Rooli
orchestration-role-model = Malli
orchestration-role-and-model = Rooli ja malli
orchestration-role-own = Oma
orchestration-role-changed = Muutettu
orchestration-role-no-model = Yhtään mallia ei ole nyt käytettävissä
orchestration-role-others = { $count ->
    [one] ja { $count } muu
   *[other] ja { $count } muuta
}
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon lukee agentin { $agent } malliluettelon, kun agentille annetaan työtä ensimmäisen kerran
orchestration-unread-short = Käytettävyys ei ole vielä tiedossa
orchestration-role-reset = Palauta tämä rooli
orchestration-role-delete = Poista tämä rooli
orchestration-candidate-add = Lisää malli…
orchestration-candidate-remove = Poista ehdokkaista
orchestration-role-new = Lisää rooli
orchestration-role-new-name = Roolin nimi (esim. Käännös)
orchestration-role-new-model = Malli…
orchestration-role-new-add = Lisää
orchestration-role-no-name = Anna roolille nimi.
orchestration-role-there = ”{ $name }” on jo olemassa.
orchestration-role-pick-model = Valitse roolille malli.
orchestration-role-too-many = Voit muuttaa ja lisätä yhteensä enintään { $max } roolia.

## The Effort of a role

orchestration-effort-recommended = Suositus
orchestration-effort-recommended-of = Suositus ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Kiinteä
orchestration-effort-as-role = Sama kuin roolilla
orchestration-effort-fixed-about = Käyttää aina tätä tasoa, päättipä orkestroija mitä tahansa. Jos mallissa ei ole sitä, käytetään lähellä olevaa tasoa.
orchestration-effort-about = Orkestroija päättää tason työn vaikeuden mukaan.
orchestration-effort-usual-about = Tavallisesti { $usual }. Orkestroija voi vaihtaa tasoa työn mukaan.
orchestration-effort-range-about = Tavallisesti { $usual }, vaikeissa töissä { $hard }. Orkestroija voi vaihtaa tasoa.

## What the models are good at

orchestration-models = Mallien vahvuudet
orchestration-models-about = Orkestroija lukee nämä, kun se valitsee työlle mallin. Sama kaikilla laitteilla.
orchestration-models-others = Muut mallit ({ $count })
orchestration-models-none = Vahvuuksia ei ole vielä kirjattu
orchestration-tags = Vahvuudet (erota pilkuilla)
orchestration-tags-example = Esim. nopea, selvitystyö
orchestration-tags-too-many = Voit antaa enintään { $max } vahvuutta.
orchestration-tag-too-long = Yhdessä vahvuudessa voi olla enintään { $max } merkkiä.
orchestration-note = Muistiinpanot
orchestration-note-example = Esim. hyvä Rust-koodin katselmoinnissa
orchestration-model-reset = Palauta oletus
orchestration-model-clear = Tyhjennä

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Kun raja on lähes saavutettu
orchestration-limits-about = Kuinka suuren osan rajasta saa käyttää, ennen kuin työ siirtyy toiselle mallille, jotta se ei pysähdy rajaan. Delegoitu työ siirtyy automaattisesti, mutta orkestroijan vaihtamisesta kysytään ensin. Sama kaikilla laitteilla.
orchestration-limits-worker = Delegoitu työ
orchestration-limits-worker-about = Kun tämä osuus on käytetty, työ siirtyy automaattisesti roolin seuraavalle ehdokkaalle
orchestration-limits-commander-about = Kun tämä osuus on käytetty, keskustelussa kysytään, siirretäänkö orkestrointi toiselle mallille
orchestration-limits-default = { $share }{ "\u00A0" }% (oletus)
