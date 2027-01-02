# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orkestratie

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Deze sessie wordt de orkestrator: die delegeert werk aan sessies van andere agents en modellen en voegt de resultaten samen.
orchestration-commander-model = Model van de orkestrator
orchestration-launch = Starten met orkestratie…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } van { $agent }
orchestration-limit-of-account = { $limit } van { $agent } ({ $account })
orchestration-limit-of-model = Limiet voor { $model }
orchestration-reached = { $limit } bereikt.
orchestration-used = { $limit } voor { $percent }% gebruikt.
orchestration-near = { $limit } bijna bereikt.
orchestration-as-reached = { $limit } was bereikt
orchestration-as-used = { $limit } was voor { $percent }% gebruikt
orchestration-as-near = { $limit } was bijna bereikt
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }De limiet is inmiddels gereset.
orchestration-stays-once-usable = Je kunt in dit gesprek verdergaan zodra het model weer beschikbaar is
orchestration-stays-after-reset = Je kunt na de reset in dit gesprek verdergaan
orchestration-stays = Je kunt gewoon in dit gesprek verdergaan
orchestration-not-switched = “Niet wisselen”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Overdracht van de orkestratie
orchestration-handoff-about = “Overdragen” maakt het gekozen model de nieuwe orkestrator. Het neemt de voortgang van de stappen en het lopende werk over en gaat daarmee verder. Dit gesprek blijft bewaard.
orchestration-handoff-none = Geen enkel model kan het nu overnemen: de modellen zijn niet beschikbaar of hebben hun limiet bijna bereikt. Dit gesprek blijft bewaard.
orchestration-handoff-best = Aanbevolen
orchestration-handoff-keep = Niet wisselen
orchestration-handoff-go = Overdragen
orchestration-handoff-going = Overdragen…
orchestration-handoff-failed = Dat is niet gelukt. Probeer het opnieuw.
orchestration-handoff-notice = Overdracht van “{ $session }”: { $says }
orchestration-rerouted = Gewisseld van { $from } naar { $to }
orchestration-trust = Vertrouwen in de map
orchestration-trust-asks = Deze map vertrouwen en “{ $name }” starten?
orchestration-trust-about = Als je de map vertrouwt, kan Claude Code de bestanden erin lezen en schrijven en opdrachten uitvoeren. De instellingen en hooks in de map kunnen worden uitgevoerd zonder het je te vragen. Claude Code onthoudt je keuze en vraagt het niet opnieuw.
orchestration-trust-changed = De waarschuwingen van Claude Code zijn gewijzigd, dus de map wordt nog niet vertrouwd. Bekijk de nieuwe waarschuwingen en antwoord opnieuw.
orchestration-trust-refusing = “Niet vertrouwen”: de taak start niet en de orkestrator krijgt dat te horen
orchestration-trust-refuse = Niet vertrouwen
orchestration-trust-go = Vertrouwen en starten
orchestration-trust-going = Starten…
orchestration-trust-notice = Vertrouwen in de map van “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } is niet geïnstalleerd
orchestration-logged-out = Niet ingelogd bij { $agent }
orchestration-untold = Kon de status van { $agent } niet controleren
orchestration-no-account = Deze API-verbinding bestaat niet

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } rol · { $changed }
   *[other] { $count } rollen · { $changed }
}
orchestration-value-built-in = ingebouwde standaard
orchestration-value-changed = gewijzigd
orchestration-needs-update = Update nodig
orchestration-old-hub = Hiervoor is een Gasho-server (gasho-hub) nodig die deze instellingen kan opslaan. Werk gasho-hub bij om ze hier te wijzigen.
orchestration-old-daemon = Geen enkele werkserver heeft een gasho-daemon die deze instellingen ondersteunt. Werk gasho-daemon bij om ze hier te wijzigen.
orchestration-not-saved-yet = Wat je hier ziet, is nog niet opgeslagen. Je andere apparaten en gasho-daemon gebruiken nog de vorige instellingen.
orchestration-not-kept = Opslaan mislukt: { $why }
orchestration-discard = Wijzigingen weggooien
orchestration-save-again = Opnieuw opslaan
orchestration-reset = Standaard herstellen
orchestration-reset-ask = Alle instellingen voor orkestratie wissen en teruggaan naar de ingebouwde standaard? Ook de rollen die je hebt toegevoegd en de sterke punten die je hebt bewerkt, worden gewist.
orchestration-reset-confirm = Ingebouwde standaard herstellen

## Its orchestrator

orchestration-commander = Orkestrator
orchestration-commander-about = Het model dat als eerste gekozen is als je “Orkestratie” aanzet bij het starten van een sessie
orchestration-commander-none = Niet ingesteld (kiezen bij het starten)
orchestration-own-model = Standaardmodel
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API-verbinding)
orchestration-api-of = API-verbinding voor { $agent }

## Its roles

orchestration-roles = Modellen per rol
orchestration-roles-about = De rollen voor het werk dat de orkestrator delegeert. Van boven naar beneden krijgt de eerste beschikbare kandidaat de rol. Hetzelfde op elk apparaat.
orchestration-role = Rol
orchestration-role-model = Model
orchestration-role-and-model = Rol en model
orchestration-role-own = Eigen
orchestration-role-changed = Gewijzigd
orchestration-role-no-model = Er is nu geen model beschikbaar
orchestration-role-others = en nog { $count }
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon leest de lijst met modellen van { $agent } zodra { $agent } voor het eerst werk krijgt
orchestration-unread-short = Nog niet bekend of dit model beschikbaar is
orchestration-role-reset = Deze rol herstellen
orchestration-role-delete = Deze rol verwijderen
orchestration-candidate-add = Model toevoegen…
orchestration-candidate-remove = Uit de kandidaten halen
orchestration-role-new = Rol toevoegen
orchestration-role-new-name = Naam van de rol (bijvoorbeeld Vertaling)
orchestration-role-new-model = Model…
orchestration-role-new-add = Toevoegen
orchestration-role-no-name = Voer een naam voor de rol in.
orchestration-role-there = “{ $name }” bestaat al.
orchestration-role-pick-model = Kies een model voor de rol.
orchestration-role-too-many = Je kunt in totaal maximaal { $max } rollen wijzigen of toevoegen.

## The Effort of a role

orchestration-effort-recommended = Aanbevolen
orchestration-effort-recommended-of = Aanbevolen ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Vast
orchestration-effort-as-role = Hetzelfde als de rol
orchestration-effort-fixed-about = Werkt altijd op dit niveau, wat de orkestrator ook beslist. Als het model dit niveau niet heeft, wordt een niveau in de buurt gebruikt.
orchestration-effort-about = De orkestrator bepaalt dit op basis van hoe moeilijk het werk is.
orchestration-effort-usual-about = Normaal { $usual }. De orkestrator kan het niveau aanpassen aan het werk.
orchestration-effort-range-about = Normaal { $usual } en voor moeilijk werk { $hard }. De orkestrator kan het niveau wijzigen.

## What the models are good at

orchestration-models = Sterke punten van de modellen
orchestration-models-about = De orkestrator leest dit om een model voor het werk te kiezen. Hetzelfde op elk apparaat.
orchestration-models-others = Andere modellen ({ $count })
orchestration-models-none = Nog geen sterke punten ingevuld
orchestration-tags = Sterke punten (gescheiden door komma’s)
orchestration-tags-example = Voorbeeld: snel, onderzoek
orchestration-tags-too-many = Je kunt maximaal { $max } sterke punten invoeren.
orchestration-tag-too-long = Elk sterk punt mag maximaal { $max } tekens lang zijn.
orchestration-note = Notities
orchestration-note-example = Voorbeeld: Goed in het reviewen van Rust
orchestration-model-reset = Standaard herstellen
orchestration-model-clear = Wissen

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Als een limiet bijna bereikt is
orchestration-limits-about = Hoeveel van een limiet mag worden gebruikt voordat het werk naar een ander model gaat, zodat het niet stilvalt. Gedelegeerd werk wisselt automatisch, maar bij de orkestrator wordt het je eerst gevraagd. Hetzelfde op elk apparaat.
orchestration-limits-worker = Gedelegeerd werk
orchestration-limits-worker-about = Vanaf dit percentage gaat het werk automatisch naar de volgende kandidaat voor de rol
orchestration-limits-commander-about = Vanaf dit percentage krijg je in het gesprek de vraag of je wilt overdragen aan een ander model
orchestration-limits-default = { $share }% (standaard)
