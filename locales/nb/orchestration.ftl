# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orkestrering

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Denne økten blir orkestrator: Den delegerer arbeid til økter med andre agenter og modeller og samler resultatene.
orchestration-commander-model = Modellen til orkestratoren
orchestration-launch = Start med orkestrering …

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } i { $agent }
orchestration-limit-of-account = { $limit } i { $agent } ({ $account })
orchestration-limit-of-model = Grense for { $model }
orchestration-reached = { $limit } nådd.
orchestration-used = { $limit }: { $percent }{ "\u00A0" }% brukt.
orchestration-near = { $limit } nesten nådd.
orchestration-as-reached = { $limit } nådd
orchestration-as-used = { $limit }: { $percent }{ "\u00A0" }% brukt
orchestration-as-near = { $limit } nesten nådd
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Grensen er allerede nullstilt.
orchestration-stays-once-usable = Du kan fortsette i denne samtalen når modellen kan brukes igjen
orchestration-stays-after-reset = Du kan fortsette i denne samtalen etter nullstillingen
orchestration-stays = Du kan fortsette i denne samtalen som før
orchestration-not-switched = «Ikke bytt»: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Overføring til ny orkestrator
orchestration-handoff-about = «Overfør» gjør modellen du velger, til ny orkestrator. Den får vite hvor langt trinnene har kommet, tar over arbeidet som pågår, og fortsetter. Denne samtalen beholdes.
orchestration-handoff-none = Ingen modell kan ta over akkurat nå: Alle er enten utilgjengelige eller nær bruksgrensen. Denne samtalen beholdes.
orchestration-handoff-best = Anbefalt
orchestration-handoff-keep = Ikke bytt
orchestration-handoff-go = Overfør
orchestration-handoff-going = Overfører …
orchestration-handoff-failed = Det gikk ikke. Prøv igjen.
orchestration-handoff-notice = Overføring av «{ $session }»: { $says }
orchestration-rerouted = Byttet fra { $from } til { $to }
orchestration-trust = Tillit til mappen
orchestration-trust-asks = Vil du stole på denne mappen og starte «{ $name }»?
orchestration-trust-about = Hvis du velger å stole på den, kan Claude Code lese og skrive filene i denne mappen og kjøre kommandoer. Innstillingene og hooks i mappen kan kjøre uten å spørre deg. Claude Code husker valget ditt, og du blir ikke spurt igjen.
orchestration-trust-changed = Advarslene fra Claude Code er endret, så Claude Code stoler ikke på mappen ennå. Se på de nye advarslene, og svar på nytt.
orchestration-trust-refusing = «Ikke stol på mappen»: oppgaven starter ikke, og orkestratoren får beskjed
orchestration-trust-refuse = Ikke stol på mappen
orchestration-trust-go = Stol på mappen og start
orchestration-trust-going = Starter …
orchestration-trust-notice = Tillit til mappen for «{ $name }»: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } er ikke installert
orchestration-logged-out = Ikke logget inn på { $agent }
orchestration-untold = Kunne ikke sjekke statusen til { $agent }
orchestration-no-account = Denne API-tilkoblingen finnes ikke

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } rolle · { $changed }
   *[other] { $count } roller · { $changed }
}
orchestration-value-built-in = innebygd standard
orchestration-value-changed = endret
orchestration-needs-update = Må oppdateres
orchestration-old-hub = Dette krever en Gasho-server (gasho-hub) som kan lagre disse innstillingene. Oppdater gasho-hub for å endre dem her.
orchestration-old-daemon = Ingen arbeidsserver har en gasho-daemon som støtter disse innstillingene. Oppdater gasho-daemon for å endre dem her.
orchestration-not-saved-yet = Det som vises her, er ikke lagret ennå. De andre enhetene dine og gasho-daemon bruker fortsatt de forrige innstillingene.
orchestration-not-kept = Kunne ikke lagre: { $why }
orchestration-discard = Forkast endringene
orchestration-save-again = Lagre på nytt
orchestration-reset = Tilbakestill til standard
orchestration-reset-ask = Vil du slette alle innstillingene for orkestrering og gå tilbake til den innebygde standarden? Roller du har lagt til, og styrker du har endret, slettes også.
orchestration-reset-confirm = Gå tilbake til innebygd standard

## Its orchestrator

orchestration-commander = Orkestrator
orchestration-commander-about = Modellen som er forhåndsvalgt når du slår på «Orkestrering» for en ny økt
orchestration-commander-none = Ikke angitt (velges når økten startes)
orchestration-own-model = Standardmodell
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API-tilkobling)
orchestration-api-of = API-tilkobling for { $agent }

## Its roles

orchestration-roles = Modeller for hver rolle
orchestration-roles-about = Rollene for arbeidet orkestratoren delegerer. Den første kandidaten ovenfra som kan brukes, får rollen. Likt på alle enheter.
orchestration-role = Rolle
orchestration-role-model = Modell
orchestration-role-and-model = Rolle og modell
orchestration-role-own = Egendefinert
orchestration-role-changed = Endret
orchestration-role-no-model = Ingen modell kan brukes akkurat nå
orchestration-role-others = +{ $count } til
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon leser modellisten til { $agent } første gang arbeid delegeres dit
orchestration-unread-short = Ennå uvisst om den kan brukes
orchestration-role-reset = Tilbakestill denne rollen
orchestration-role-delete = Slett denne rollen
orchestration-candidate-add = Legg til en modell …
orchestration-candidate-remove = Fjern fra kandidatene
orchestration-role-new = Legg til en rolle
orchestration-role-new-name = Navn på rollen (f.eks. Oversettelse)
orchestration-role-new-model = Modell …
orchestration-role-new-add = Legg til
orchestration-role-no-name = Skriv inn et navn på rollen.
orchestration-role-there = «{ $name }» finnes allerede.
orchestration-role-pick-model = Velg en modell for rollen.
orchestration-role-too-many = Du kan endre eller legge til opptil { $max } roller til sammen.

## The Effort of a role

orchestration-effort-recommended = Anbefalt
orchestration-effort-recommended-of = Anbefalt ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Låst
orchestration-effort-as-role = Samme som rollen
orchestration-effort-fixed-about = Kjører på dette nivået uansett hva orkestratoren bestemmer, eller på et nivå i nærheten hvis modellen ikke har det.
orchestration-effort-about = Orkestratoren bestemmer ut fra hvor vanskelig arbeidet er.
orchestration-effort-usual-about = Vanligvis { $usual }. Orkestratoren kan endre nivået så det passer til arbeidet.
orchestration-effort-range-about = Vanligvis { $usual }, og { $hard } for vanskelig arbeid. Orkestratoren kan endre nivået.

## What the models are good at

orchestration-models = Styrkene til modellene
orchestration-models-about = Orkestratoren leser dette når den velger en modell til arbeidet. Likt på alle enheter.
orchestration-models-others = Andre modeller ({ $count })
orchestration-models-none = Ingenting er skrevet ennå
orchestration-tags = Styrker (skill med komma)
orchestration-tags-example = f.eks. hastighet, research
orchestration-tags-too-many = Du kan angi opptil { $max } styrker.
orchestration-tag-too-long = Hver styrke kan ha opptil { $max } tegn.
orchestration-note = Notater
orchestration-note-example = f.eks. God på gjennomgang av Rust-kode
orchestration-model-reset = Tilbakestill til innebygd
orchestration-model-clear = Tøm

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Når bruksgrensen nærmer seg
orchestration-limits-about = Hvor mye av en grense som kan brukes før arbeidet går over til en annen modell, så det ikke stopper opp. Delegert arbeid bytter modell automatisk. For orkestratoren blir du spurt først. Likt på alle enheter.
orchestration-limits-worker = Delegert arbeid
orchestration-limits-worker-about = Når så mye er brukt, går arbeidet automatisk over til den neste kandidaten for rollen
orchestration-limits-commander-about = Når så mye er brukt, blir du spurt i samtalen om du vil overføre til en annen modell
orchestration-limits-default = { $share }{ "\u00A0" }% (standard)
