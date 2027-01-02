# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orkestrering

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Den här sessionen blir orkestrerare: den delegerar arbete till sessioner med andra agenter och modeller och sammanställer resultaten.
orchestration-commander-model = Orkestrerarens modell
orchestration-launch = Starta med orkestrering…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } i { $agent }
orchestration-limit-of-account = { $limit } i { $agent } ({ $account })
orchestration-limit-of-model = Gräns för { $model }
orchestration-reached = { $limit } nådd.
orchestration-used = { $limit }: { $percent }{ "\u00A0" }% använt.
orchestration-near = { $limit } nästan nådd.
orchestration-as-reached = { $limit } nådd
orchestration-as-used = { $limit }: { $percent }{ "\u00A0" }% använt
orchestration-as-near = { $limit } nästan nådd
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Gränsen har redan återställts.
orchestration-stays-once-usable = Du kan fortsätta i den här konversationen när modellen går att använda igen
orchestration-stays-after-reset = Du kan fortsätta i den här konversationen efter återställningen
orchestration-stays = Du kan fortsätta i den här konversationen som förut
orchestration-not-switched = ”Byt inte”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Överlämning till ny orkestrerare
orchestration-handoff-about = ”Lämna över” gör modellen du väljer till ny orkestrerare. Den får veta hur långt stegen har kommit, tar över det pågående arbetet och fortsätter. Den här konversationen finns kvar.
orchestration-handoff-none = Ingen modell kan ta över just nu: alla är antingen otillgängliga eller nära sin användningsgräns. Den här konversationen finns kvar.
orchestration-handoff-best = Rekommenderas
orchestration-handoff-keep = Byt inte
orchestration-handoff-go = Lämna över
orchestration-handoff-going = Lämnar över…
orchestration-handoff-failed = Det gick inte. Försök igen.
orchestration-handoff-notice = Överlämning av ”{ $session }”: { $says }
orchestration-rerouted = Bytte från { $from } till { $to }
orchestration-trust = Förtroende för mappen
orchestration-trust-asks = Vill du lita på den här mappen och starta ”{ $name }”?
orchestration-trust-about = Om du litar på mappen kan Claude Code läsa och skriva filerna i den och köra kommandon. Mappens inställningar och hooks kan köras utan att du tillfrågas. Claude Code kommer ihåg ditt val, så du får inte frågan igen.
orchestration-trust-changed = Varningarna från Claude Code har ändrats, så mappen är inte betrodd än. Läs de nya varningarna och svara igen.
orchestration-trust-refusing = ”Lita inte på mappen”: uppgiften startar inte, och orkestreraren får veta det
orchestration-trust-refuse = Lita inte på mappen
orchestration-trust-go = Lita på mappen och starta
orchestration-trust-going = Startar…
orchestration-trust-notice = Förtroende för mappen till ”{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } är inte installerat
orchestration-logged-out = Inte inloggad i { $agent }
orchestration-untold = Kunde inte kontrollera statusen för { $agent }
orchestration-no-account = Den här API-anslutningen finns inte

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } roll · { $changed }
   *[other] { $count } roller · { $changed }
}
orchestration-value-built-in = inbyggd standard
orchestration-value-changed = ändrat
orchestration-needs-update = Behöver uppdateras
orchestration-old-hub = Det här kräver en Gasho-server (gasho-hub) som kan spara de här inställningarna. Uppdatera gasho-hub för att ändra dem här.
orchestration-old-daemon = Ingen arbetsserver har en gasho-daemon med stöd för de här inställningarna. Uppdatera gasho-daemon för att ändra dem här.
orchestration-not-saved-yet = Det som visas här är inte sparat än. Dina andra enheter och gasho-daemon använder fortfarande de tidigare inställningarna.
orchestration-not-kept = Kunde inte spara: { $why }
orchestration-discard = Förkasta ändringarna
orchestration-save-again = Spara igen
orchestration-reset = Återställ till standard
orchestration-reset-ask = Vill du radera alla inställningar för orkestrering och återställa den inbyggda standarden? Roller du har lagt till och styrkor du har ändrat raderas också.
orchestration-reset-confirm = Återställ inbyggd standard

## Its orchestrator

orchestration-commander = Orkestrerare
orchestration-commander-about = Modellen som är förvald när du slår på ”Orkestrering” för en ny session
orchestration-commander-none = Inte angiven (väljs när sessionen startas)
orchestration-own-model = Standardmodell
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API-anslutning)
orchestration-api-of = API-anslutning för { $agent }

## Its roles

orchestration-roles = Modeller för varje roll
orchestration-roles-about = Rollerna för arbetet som orkestreraren delegerar. Den första kandidaten uppifrån som kan användas tar rollen. Samma på alla enheter.
orchestration-role = Roll
orchestration-role-model = Modell
orchestration-role-and-model = Roll och modell
orchestration-role-own = Egen
orchestration-role-changed = Ändrad
orchestration-role-no-model = Ingen modell kan användas just nu
orchestration-role-others = +{ $count } till
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon läser modellistan för { $agent } första gången arbete delegeras dit
orchestration-unread-short = Oklart än så länge om den kan användas
orchestration-role-reset = Återställ den här rollen
orchestration-role-delete = Radera den här rollen
orchestration-candidate-add = Lägg till en modell…
orchestration-candidate-remove = Ta bort från kandidaterna
orchestration-role-new = Lägg till en roll
orchestration-role-new-name = Rollens namn (t.ex. Översättning)
orchestration-role-new-model = Modell…
orchestration-role-new-add = Lägg till
orchestration-role-no-name = Ange ett namn på rollen.
orchestration-role-there = ”{ $name }” finns redan.
orchestration-role-pick-model = Välj en modell för rollen.
orchestration-role-too-many = Du kan ändra eller lägga till högst { $max } roller sammanlagt.

## The Effort of a role

orchestration-effort-recommended = Rekommenderad
orchestration-effort-recommended-of = Rekommenderad ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Låst
orchestration-effort-as-role = Samma som rollen
orchestration-effort-fixed-about = Körs på den här nivån oavsett vad orkestreraren bestämmer, eller på en närliggande nivå om modellen saknar den.
orchestration-effort-about = Orkestreraren bestämmer utifrån hur svårt arbetet är.
orchestration-effort-usual-about = Vanligtvis { $usual }. Orkestreraren kan ändra nivån så att den passar arbetet.
orchestration-effort-range-about = Vanligtvis { $usual }, och { $hard } för svårt arbete. Orkestreraren kan ändra nivån.

## What the models are good at

orchestration-models = Modellernas styrkor
orchestration-models-about = Orkestreraren läser det här när den väljer modell för ett arbete. Samma på alla enheter.
orchestration-models-others = Andra modeller ({ $count })
orchestration-models-none = Inget skrivet än
orchestration-tags = Styrkor (avgränsa med kommatecken)
orchestration-tags-example = t.ex. snabbhet, research
orchestration-tags-too-many = Du kan ange högst { $max } styrkor.
orchestration-tag-too-long = Varje styrka får vara högst { $max } tecken lång.
orchestration-note = Anteckningar
orchestration-note-example = t.ex. Bra på att granska Rust
orchestration-model-reset = Återställ till inbyggt
orchestration-model-clear = Rensa

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = När användningsgränsen närmar sig
orchestration-limits-about = Hur stor del av en gräns som får användas innan arbetet går över till en annan modell, så att det inte stannar av. Delegerat arbete byter modell automatiskt. För orkestreraren får du en fråga först. Samma på alla enheter.
orchestration-limits-worker = Delegerat arbete
orchestration-limits-worker-about = När så stor del har använts går arbetet automatiskt över till rollens nästa kandidat
orchestration-limits-commander-about = När så stor del har använts får du frågan i konversationen om du vill lämna över till en annan modell
orchestration-limits-default = { $share }{ "\u00A0" }% (standard)
