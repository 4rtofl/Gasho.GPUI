# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orchestrare

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Această sesiune devine orchestratorul: încredințează sarcini unor sesiuni cu alți agenți și alte modele, apoi le reunește rezultatele.
orchestration-commander-model = Modelul orchestratorului
orchestration-launch = Pornește cu orchestrare…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } pentru { $agent }
orchestration-limit-of-account = { $limit } pentru { $agent } ({ $account })
orchestration-limit-of-model = Limită { $model }
orchestration-reached = { $limit } atinsă.
orchestration-used = { $limit } folosită în proporție de { $percent }%.
orchestration-near = { $limit } aproape atinsă.
orchestration-as-reached = { $limit } atinsă
orchestration-as-used = { $limit } folosită în proporție de { $percent }%
orchestration-as-near = { $limit } aproape atinsă
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }S-a resetat deja.
orchestration-stays-once-usable = Veți putea continua în această conversație imediat ce limita o va permite din nou
orchestration-stays-after-reset = Veți putea continua în această conversație după resetare
orchestration-stays = Puteți continua în această conversație așa cum este
orchestration-not-switched = „Nu schimba”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Predarea ștafetei de către orchestrator
orchestration-handoff-about = „Predă ștafeta” face din modelul ales noul orchestrator. Acesta preia progresul pașilor și sarcinile în curs, apoi continuă. Această conversație se păstrează.
orchestration-handoff-none = Niciun model nu poate prelua ștafeta acum: toate sunt indisponibile sau aproape de limita de utilizare. Această conversație se păstrează.
orchestration-handoff-best = Recomandat
orchestration-handoff-keep = Nu schimba
orchestration-handoff-go = Predă ștafeta
orchestration-handoff-going = Se predă ștafeta…
orchestration-handoff-failed = Nu a reușit. Încercați din nou.
orchestration-handoff-notice = Predarea ștafetei pentru „{ $session }”: { $says }
orchestration-rerouted = S-a trecut de la { $from } la { $to }
orchestration-trust = Încrederea în folder
orchestration-trust-asks = Acordați încredere acestui folder și porniți „{ $name }”?
orchestration-trust-about = Dacă îi acordați încredere, Claude Code poate citi și scrie fișierele din acest folder și poate rula comenzi. Setările și hookurile din folder pot rula fără să vă întrebe. Claude Code reține alegerea și nu vă mai întreabă.
orchestration-trust-changed = Avertismentele de la Claude Code s-au schimbat, așa că folderul nu este încă de încredere. Verificați noile avertismente și răspundeți din nou.
orchestration-trust-refusing = „Nu acorda încredere”: sarcina nu pornește, iar orchestratorul este anunțat
orchestration-trust-refuse = Nu acorda încredere
orchestration-trust-go = Acordă încredere și pornește
orchestration-trust-going = Se pornește…
orchestration-trust-notice = Încrederea în folderul pentru „{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } nu este instalat
orchestration-logged-out = Neautentificat în { $agent }
orchestration-untold = Nu s-a putut verifica { $agent }
orchestration-no-account = Această conexiune API nu există

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } rol · { $changed }
    [few] { $count } roluri · { $changed }
   *[other] { $count } de roluri · { $changed }
}
orchestration-value-built-in = fără modificări
orchestration-value-changed = cu modificări
orchestration-needs-update = Necesită actualizare
orchestration-old-hub = Este nevoie de o versiune a serverului Gasho (gasho-hub) care să poată salva aceste setări. Actualizați gasho-hub pentru a le modifica aici.
orchestration-old-daemon = Niciun server de lucru nu are un gasho-daemon compatibil cu aceste setări. Actualizați gasho-daemon pentru a le modifica aici.
orchestration-not-saved-yet = Ce apare aici nu este salvat încă. Celelalte dispozitive și gasho-daemon folosesc în continuare setările anterioare.
orchestration-not-kept = Nu s-a putut salva: { $why }
orchestration-discard = Renunță la modificări
orchestration-save-again = Salvează din nou
orchestration-reset = Revino la setările implicite
orchestration-reset-ask = Ștergeți toate setările de orchestrare și reveniți la valorile implicite încorporate? Se șterg și rolurile adăugate, și punctele forte modificate.
orchestration-reset-confirm = Revino la valorile implicite încorporate

## Its orchestrator

orchestration-commander = Orchestrator
orchestration-commander-about = Modelul selectat inițial când activați „Orchestrare” pe ecranul de pornire a sesiunii
orchestration-commander-none = Nesetat (se alege pe ecranul de pornire a sesiunii)
orchestration-own-model = Modelul implicit
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (conexiune API)
orchestration-api-of = Conexiune API pentru { $agent }

## Its roles

orchestration-roles = Modele pentru fiecare rol
orchestration-roles-about = Rolurile sunt tipurile de sarcini pe care le încredințează orchestratorul. Fiecare rol îi revine primului candidat care poate fi folosit, de sus în jos. La fel pe toate dispozitivele.
orchestration-role = Rol
orchestration-role-model = Model
orchestration-role-and-model = Rol și model
orchestration-role-own = Personalizat
orchestration-role-changed = Modificat
orchestration-role-no-model = Niciun model disponibil acum
orchestration-role-others = și încă { $count }
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon citește lista de modele { $agent } când îi încredințează prima sarcină
orchestration-unread-short = Încă nu se știe dacă poate fi folosit
orchestration-role-reset = Resetează acest rol
orchestration-role-delete = Șterge acest rol
orchestration-candidate-add = Adaugă un model…
orchestration-candidate-remove = Elimină dintre candidați
orchestration-role-new = Adaugă un rol
orchestration-role-new-name = Numele rolului (exemplu: Traducere)
orchestration-role-new-model = Model…
orchestration-role-new-add = Adaugă
orchestration-role-no-name = Introduceți un nume pentru rol.
orchestration-role-there = „{ $name }” există deja.
orchestration-role-pick-model = Alegeți un model pentru rol.
orchestration-role-too-many = Rolurile modificate și cele adăugate pot fi, în total, cel mult { $max }.

## The Effort of a role

orchestration-effort-recommended = Recomandat
orchestration-effort-recommended-of = Recomandat ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Fix
orchestration-effort-as-role = La fel ca rolul
orchestration-effort-fixed-about = Rulează la acest nivel, orice ar decide orchestratorul, sau la unul apropiat, dacă modelul nu îl are.
orchestration-effort-about = Orchestratorul decide în funcție de dificultatea sarcinii.
orchestration-effort-usual-about = De obicei { $usual }. Orchestratorul îl poate schimba în funcție de sarcină.
orchestration-effort-range-about = De obicei { $usual }, iar pentru sarcinile dificile { $hard }. Orchestratorul îl poate schimba.

## What the models are good at

orchestration-models = Punctele forte ale modelelor
orchestration-models-about = Orchestratorul le citește când alege modelul pentru o sarcină. La fel pe toate dispozitivele.
orchestration-models-others = Alte modele ({ $count })
orchestration-models-none = Niciun punct forte notat deocamdată
orchestration-tags = Puncte forte (separate prin virgulă)
orchestration-tags-example = Exemplu: viteză, cercetare
orchestration-tags-too-many = Numărul maxim de puncte forte este { $max }.
orchestration-tag-too-long = Fiecare punct forte poate avea cel mult { $max } de caractere.
orchestration-note = Note
orchestration-note-example = Exemplu: bun la recenzii de cod Rust
orchestration-model-reset = Revino la valorile încorporate
orchestration-model-clear = Golește

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Când se apropie o limită
orchestration-limits-about = Cât dintr-o limită se poate folosi înainte de a trece la alt model, pentru ca lucrul să nu se oprească. Sarcinile încredințate trec automat la alt model; pentru orchestrator, vi se cere mai întâi confirmarea. La fel pe toate dispozitivele.
orchestration-limits-worker = Sarcini încredințate
orchestration-limits-worker-about = Peste acest procent, sarcina trece automat la următorul candidat al rolului
orchestration-limits-commander-about = Peste acest procent, apare în conversație întrebarea dacă să se predea ștafeta altui model
orchestration-limits-default = { $share }% (implicit)
