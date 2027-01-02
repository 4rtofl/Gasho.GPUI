# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orkestrering

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Denne session bliver orkestratoren: Den uddelegerer arbejde til sessioner med andre agenter og modeller og samler resultaterne.
orchestration-commander-model = Orkestratorens model
orchestration-launch = Start med orkestrering…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } i { $agent }
orchestration-limit-of-account = { $limit } i { $agent } ({ $account })
orchestration-limit-of-model = Grænse for { $model }
orchestration-reached = { $limit } er nået.
orchestration-used = { $limit }: { $percent }% er brugt.
orchestration-near = { $limit } er næsten nået.
orchestration-as-reached = { $limit } var nået
orchestration-as-used = { $limit }: { $percent }% var brugt
orchestration-as-near = { $limit } var næsten nået
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Den er allerede nulstillet.
orchestration-stays-once-usable = Du kan fortsætte i denne samtale, når modellen er tilgængelig igen
orchestration-stays-after-reset = Du kan fortsætte i denne samtale efter nulstillingen
orchestration-stays = Du kan bare fortsætte i denne samtale
orchestration-not-switched = “Skift ikke”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Overdragelse af orkestreringen
orchestration-handoff-about = “Overdrag” gør den valgte model til den nye orkestrator. Den overtager trinenes status og det igangværende arbejde og fortsætter derfra. Denne samtale bevares.
orchestration-handoff-none = Ingen model kan tage over lige nu: De er enten ikke tilgængelige, eller også er deres grænse næsten nået. Denne samtale bevares.
orchestration-handoff-best = Anbefalet
orchestration-handoff-keep = Skift ikke
orchestration-handoff-go = Overdrag
orchestration-handoff-going = Overdrager…
orchestration-handoff-failed = Det lykkedes ikke. Prøv igen.
orchestration-handoff-notice = Overdragelse af “{ $session }”: { $says }
orchestration-rerouted = Skiftede fra { $from } til { $to }
orchestration-trust = Tillid til mappen
orchestration-trust-asks = Vil du stole på denne mappe og starte “{ $name }”?
orchestration-trust-about = Hvis du stoler på mappen, kan Claude Code læse og skrive filerne i den og køre kommandoer. Mappens indstillinger og hooks kan køre uden at spørge dig. Claude Code husker dit valg, og du bliver ikke spurgt igen.
orchestration-trust-changed = Advarslerne fra Claude Code er ændret, så Claude Code stoler ikke på mappen endnu. Læs de nye advarsler, og svar igen.
orchestration-trust-refusing = “Stol ikke på mappen”: opgaven starter ikke, og orkestratoren får det at vide
orchestration-trust-refuse = Stol ikke på mappen
orchestration-trust-go = Stol på mappen og start
orchestration-trust-going = Starter…
orchestration-trust-notice = Tillid til mappen for “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } er ikke installeret
orchestration-logged-out = Ikke logget ind på { $agent }
orchestration-untold = Kunne ikke tjekke status for { $agent }
orchestration-no-account = Denne API-forbindelse findes ikke

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } rolle · { $changed }
   *[other] { $count } roller · { $changed }
}
orchestration-value-built-in = indbygget standard
orchestration-value-changed = ændret
orchestration-needs-update = Kræver opdatering
orchestration-old-hub = Det kræver en Gasho-server (gasho-hub), der kan gemme disse indstillinger. Opdater gasho-hub for at ændre dem her.
orchestration-old-daemon = Ingen arbejdsserver har en gasho-daemon, der understøtter disse indstillinger. Opdater gasho-daemon for at ændre dem her.
orchestration-not-saved-yet = Det, der vises her, er ikke gemt endnu. Dine andre enheder og gasho-daemon bruger stadig de tidligere indstillinger.
orchestration-not-kept = Kunne ikke gemme: { $why }
orchestration-discard = Kassér ændringer
orchestration-save-again = Gem igen
orchestration-reset = Nulstil til standard
orchestration-reset-ask = Vil du slette alle indstillinger for orkestrering og gå tilbage til den indbyggede standard? Roller, du har tilføjet, og styrker, du har redigeret, slettes også.
orchestration-reset-confirm = Nulstil til indbygget standard

## Its orchestrator

orchestration-commander = Orkestrator
orchestration-commander-about = Den model, der er valgt på forhånd, når du slår “Orkestrering” til ved start af en session
orchestration-commander-none = Ikke angivet (vælg ved start)
orchestration-own-model = Standardmodel
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API-forbindelse)
orchestration-api-of = API-forbindelse til { $agent }

## Its roles

orchestration-roles = Modeller til hver rolle
orchestration-roles-about = Rollerne for det arbejde, orkestratoren uddelegerer. Den første tilgængelige kandidat oppefra får rollen. Ens på alle enheder.
orchestration-role = Rolle
orchestration-role-model = Model
orchestration-role-and-model = Rolle og model
orchestration-role-own = Egen
orchestration-role-changed = Ændret
orchestration-role-no-model = Ingen model er tilgængelig lige nu
orchestration-role-others = og { $count } til
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon læser listen over modeller i { $agent }, første gang { $agent } får arbejde
orchestration-unread-short = Endnu uvist, om den kan bruges
orchestration-role-reset = Nulstil denne rolle
orchestration-role-delete = Slet denne rolle
orchestration-candidate-add = Tilføj en model…
orchestration-candidate-remove = Fjern fra kandidaterne
orchestration-role-new = Tilføj rolle
orchestration-role-new-name = Rollens navn (f.eks. Oversættelse)
orchestration-role-new-model = Model…
orchestration-role-new-add = Tilføj
orchestration-role-no-name = Angiv et navn til rollen.
orchestration-role-there = “{ $name }” findes allerede.
orchestration-role-pick-model = Vælg en model til rollen.
orchestration-role-too-many = Du kan højst ændre eller tilføje { $max } roller i alt.

## The Effort of a role

orchestration-effort-recommended = Anbefalet
orchestration-effort-recommended-of = Anbefalet ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Låst
orchestration-effort-as-role = Samme som rollen
orchestration-effort-fixed-about = Kører altid på dette niveau, uanset hvad orkestratoren beslutter. Hvis modellen ikke har niveauet, bruges et, der er tæt på.
orchestration-effort-about = Orkestratoren bestemmer ud fra, hvor svært arbejdet er.
orchestration-effort-usual-about = Normalt { $usual }. Orkestratoren kan tilpasse niveauet til arbejdet.
orchestration-effort-range-about = Normalt { $usual } og { $hard } til svært arbejde. Orkestratoren kan ændre niveauet.

## What the models are good at

orchestration-models = Modellernes styrker
orchestration-models-about = Orkestratoren læser dem, når den vælger en model til arbejdet. Ens på alle enheder.
orchestration-models-others = Andre modeller ({ $count })
orchestration-models-none = Ingen styrker skrevet endnu
orchestration-tags = Styrker (adskil med komma)
orchestration-tags-example = Eksempel: hurtig, research
orchestration-tags-too-many = Du kan højst angive { $max } styrker.
orchestration-tag-too-long = Hver styrke må højst være på { $max } tegn.
orchestration-note = Noter
orchestration-note-example = Eksempel: God til review af Rust
orchestration-model-reset = Nulstil til standard
orchestration-model-clear = Ryd

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Når en grænse næsten er nået
orchestration-limits-about = Hvor meget af en grænse der må bruges, før arbejdet går videre til en anden model, så det ikke går i stå. Uddelegeret arbejde skifter automatisk, men du bliver spurgt, før orkestratoren skiftes. Ens på alle enheder.
orchestration-limits-worker = Uddelegeret arbejde
orchestration-limits-worker-about = Fra denne andel går arbejdet automatisk videre til rollens næste kandidat
orchestration-limits-commander-about = Fra denne andel bliver du spurgt i samtalen, om du vil overdrage til en anden model
orchestration-limits-default = { $share }% (standard)
