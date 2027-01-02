# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orchestrace

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Tato relace se stane orchestrátorem: bude zadávat práci relacím jiných agentů a modelů a skládat jejich výsledky dohromady.
orchestration-commander-model = Model orchestrátora
orchestration-launch = Spustit s orchestrací…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } ({ $agent })
orchestration-limit-of-account = { $limit } ({ $agent }, { $account })
orchestration-limit-of-model = Limit modelu { $model }
orchestration-reached = { $limit } je vyčerpaný.
orchestration-used = { $limit } je využitý z { $percent } %.
orchestration-near = { $limit } je téměř vyčerpaný.
orchestration-as-reached = { $limit } byl vyčerpaný
orchestration-as-used = { $limit } byl využitý z { $percent } %
orchestration-as-near = { $limit } byl téměř vyčerpaný
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Už se obnovil.
orchestration-stays-once-usable = V této konverzaci můžete pokračovat, až bude model zase k dispozici
orchestration-stays-after-reset = V této konverzaci můžete pokračovat po obnovení limitu
orchestration-stays = V této konverzaci můžete dál pokračovat
orchestration-not-switched = „Nepřepínat“: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Předání orchestrace
orchestration-handoff-about = Tlačítko „Předat“ udělá z vybraného modelu nového orchestrátora. Ten převezme postup kroků i rozdělanou práci a pokračuje v ní. Tato konverzace zůstane.
orchestration-handoff-none = Teď není komu orchestraci předat: každý model je buď nedostupný, nebo má téměř vyčerpaný limit. Tato konverzace zůstane.
orchestration-handoff-best = Doporučený
orchestration-handoff-keep = Nepřepínat
orchestration-handoff-go = Předat
orchestration-handoff-going = Předává se…
orchestration-handoff-failed = Nepovedlo se to. Zkuste to znovu.
orchestration-handoff-notice = Předání z relace „{ $session }“: { $says }
orchestration-rerouted = Přepnuto z modelu { $from } na { $to }
orchestration-trust = Důvěra ke složce
orchestration-trust-asks = Důvěřovat této složce a spustit „{ $name }“?
orchestration-trust-about = Pokud jí budete důvěřovat, Claude Code bude moct číst a zapisovat soubory v této složce a spouštět příkazy. Nastavení a hooks ze složky se mohou spouštět bez dotazu. Claude Code si vaši volbu zapamatuje a příště se už nezeptá.
orchestration-trust-changed = Upozornění od Claude Code se změnila, takže složka zatím není důvěryhodná. Projděte si nová upozornění a odpovězte znovu.
orchestration-trust-refusing = „Nedůvěřovat“: úkol se nespustí a orchestrátor se to dozví
orchestration-trust-refuse = Nedůvěřovat
orchestration-trust-go = Důvěřovat a spustit
orchestration-trust-going = Spouští se…
orchestration-trust-notice = Důvěra ke složce úkolu „{ $name }“: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = Agent { $agent } není nainstalovaný
orchestration-logged-out = U agenta { $agent } chybí přihlášení
orchestration-untold = Stav agenta { $agent } se nepodařilo zjistit
orchestration-no-account = Toto připojení k API neexistuje

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } role · { $changed }
    [few] { $count } role · { $changed }
   *[other] { $count } rolí · { $changed }
}
orchestration-value-built-in = vestavěné nastavení
orchestration-value-changed = změněno
orchestration-needs-update = Vyžaduje aktualizaci
orchestration-old-hub = Je potřeba server Gasho (gasho-hub), který umí tato nastavení uchovat. Aktualizujte gasho-hub a budete je tu moct měnit.
orchestration-old-daemon = Na žádném pracovním serveru není gasho-daemon, který tato nastavení podporuje. Aktualizujte gasho-daemon a budete je tu moct měnit.
orchestration-not-saved-yet = To, co tu vidíte, ještě není uložené. Vaše ostatní zařízení a gasho-daemon dál používají předchozí nastavení.
orchestration-not-kept = Uložení se nezdařilo: { $why }
orchestration-discard = Zahodit změny
orchestration-save-again = Uložit znovu
orchestration-reset = Obnovit výchozí
orchestration-reset-ask = Smazat všechna nastavení orchestrace a vrátit vestavěné nastavení? Smažou se i přidané role a upravené popisy silných stránek modelů.
orchestration-reset-confirm = Vrátit vestavěné nastavení

## Its orchestrator

orchestration-commander = Orchestrátor
orchestration-commander-about = Model, který je na začátku vybraný, když na obrazovce spuštění zapnete volbu „Orchestrace“
orchestration-commander-none = Nenastaveno (vybrat na obrazovce spuštění)
orchestration-own-model = Výchozí model
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (připojení k API)
orchestration-api-of = Připojení agenta { $agent } k API

## Its roles

orchestration-roles = Modely pro role
orchestration-roles-about = Role jsou druhy práce, kterou orchestrátor zadává. Roli převezme první dostupný kandidát v seznamu odshora. Na všech zařízeních stejné.
orchestration-role = Role
orchestration-role-model = Model
orchestration-role-and-model = Role a model
orchestration-role-own = Vlastní
orchestration-role-changed = Změněno
orchestration-role-no-model = Teď není k dispozici žádný model
orchestration-role-others = a další ({ $count })
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon načte seznam modelů agenta { $agent }, až mu poprvé zadá práci
orchestration-unread-short = Zatím není známo, zda je dostupný
orchestration-role-reset = Vrátit roli na vestavěnou
orchestration-role-delete = Smazat tuto roli
orchestration-candidate-add = Přidat model…
orchestration-candidate-remove = Odebrat z kandidátů
orchestration-role-new = Přidat roli
orchestration-role-new-name = Název role (např. Překlad)
orchestration-role-new-model = Model…
orchestration-role-new-add = Přidat
orchestration-role-no-name = Zadejte název role.
orchestration-role-there = Role „{ $name }“ už existuje.
orchestration-role-pick-model = Vyberte model pro roli.
orchestration-role-too-many = Změněných a přidaných rolí může být dohromady nejvýše { $max }.

## The Effort of a role

orchestration-effort-recommended = Doporučený
orchestration-effort-recommended-of = Doporučený ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Pevný
orchestration-effort-as-role = Stejný jako u role
orchestration-effort-fixed-about = Vždy se použije tato úroveň bez ohledu na rozhodnutí orchestrátora, nebo nejbližší, pokud ji model nemá.
orchestration-effort-about = Orchestrátor volí úroveň podle náročnosti práce.
orchestration-effort-usual-about = Obvykle { $usual }. Orchestrátor může úroveň přizpůsobit práci.
orchestration-effort-range-about = Obvykle { $usual }, u náročné práce { $hard }. Orchestrátor může úroveň změnit.

## What the models are good at

orchestration-models = Silné stránky modelů
orchestration-models-about = Orchestrátor to čte, když vybírá model pro práci. Na všech zařízeních stejné.
orchestration-models-others = Další modely ({ $count })
orchestration-models-none = Zatím nic není vyplněné
orchestration-tags = Silné stránky (oddělené čárkami)
orchestration-tags-example = Příklad: rychlost, průzkum
orchestration-tags-too-many = Silných stránek může být nejvýše { $max }.
orchestration-tag-too-long = Každá silná stránka může mít nejvýše { $max } znaků.
orchestration-note = Poznámky
orchestration-note-example = Příklad: dobře dělá review kódu v Rustu
orchestration-model-reset = Vrátit vestavěné
orchestration-model-clear = Vymazat

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Když je limit téměř vyčerpaný
orchestration-limits-about = Jakou část limitu lze využít, než práci převezme jiný model, aby se nezastavila. Zadaná práce se přepne automaticky, u orchestrátora se nejdřív zobrazí dotaz. Na všech zařízeních stejné.
orchestration-limits-worker = Zadaná práce
orchestration-limits-worker-about = Po využití tohoto podílu přejde práce automaticky na dalšího kandidáta na tuto roli
orchestration-limits-commander-about = Po využití tohoto podílu se v konverzaci objeví otázka, zda předat orchestraci jinému modelu
orchestration-limits-default = { $share } % (výchozí)
