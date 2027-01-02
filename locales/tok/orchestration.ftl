# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = lawa kulupu

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = tenpo pali ni li kama jan ilo lawa: ona li pana e pali tawa jan ilo ante tawa lawa sona ante, li wan e pini ona.
orchestration-commander-model = lawa sona pi jan ilo lawa
# In the menu of a 「＋」, beside the item that starts a session.
orchestration-launch = o open kepeken lawa kulupu…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

# { $limit }: usage-week-limit and the others like it, or orchestration-limit-of-model.
orchestration-limit = { $limit } pi ilo { $agent }
orchestration-limit-of-account = { $limit } pi ilo { $agent } ({ $account })
# Of one model, or a group of them, alone.
orchestration-limit-of-model = selo { $model }
# { $limit }: one of the two above. What happened, first in the card.
orchestration-reached = { $limit } li kama.
orchestration-used = { $limit } la mute kepeken li { $percent }%.
orchestration-near = { $limit } li lon poka.
# The same, as why the work went to another model.
orchestration-as-reached = tan ni: { $limit } li kama
orchestration-as-used = tan ni: { $limit } la mute kepeken li { $percent }%
orchestration-as-near = tan ni: { $limit } li lon poka
# Right after what happened. { $reset }: usage-reset-at or usage-reset-on.
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }open sin li pini.
# What comes of the session that is not handed over: alone, or in orchestration-not-switched.
orchestration-stays-once-usable = ona li ken pali sin la sina ken awen toki lon ni
orchestration-stays-after-reset = open sin li pini la sina ken awen toki lon ni
orchestration-stays = sina ken awen toki lon ni
# 「切り替えない」 is the button beside it, orchestration-handoff-keep.
orchestration-not-switched = “o ante ala”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = jan ilo lawa sin
# 「引き継いで続行」 is its button, orchestration-handoff-go.
orchestration-handoff-about = sina luka e “o ante, o awen pali” la lawa sona pi wile sina li kama jan ilo lawa sin. ona li kama jo e wan pali e pali open, li awen pali. toki ni li awen lon.
orchestration-handoff-none = tenpo ni la lawa sona ala li ken kama jan ilo lawa sin. ona ale li ken ala pali, anu selo ona li lon poka. toki ni li awen lon.
# Beside the first of the models.
orchestration-handoff-best = pona
orchestration-handoff-keep = o ante ala
orchestration-handoff-go = o ante, o awen pali
orchestration-handoff-going = mi ante…
orchestration-handoff-failed = pakala li lon. o luka sin.
# At the top of the screen, once the session was left. { $says }: what the Gasho server or gasho-daemon says.
orchestration-handoff-notice = jan ilo lawa sin lon “{ $session }”: { $says }
# Under the header of a session whose work went on with another model.
orchestration-rerouted = mi ante tan { $from } tawa { $to }
orchestration-trust = pilin pona tawa poki
orchestration-trust-asks = sina wile pilin pona tawa poki ni, li wile open e “{ $name }” anu seme?
orchestration-trust-about = sina pilin pona tawa poki la ilo Claude Code li ken lukin li ken sitelen lon lipu ona, li ken pali e nimi lawa. nasin en hooks lon poki li ken pali, li wile sona ala e wile sina. ilo Claude Code li awen e pilin ni, li wile sona ala lon tenpo kama.
orchestration-trust-changed = toki tan ilo Claude Code li ante la ona li pilin pona ala tawa poki. o lukin e toki sin, o pana sin e sona.
orchestration-trust-refusing = “o pilin pona ala”: pali ni li open ala, jan ilo lawa li kama sona e ni
orchestration-trust-refuse = o pilin pona ala
orchestration-trust-go = o pilin pona, o open
orchestration-trust-going = mi open…
orchestration-trust-notice = pilin pona tawa poki lon “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = ilo pali li jo ala e { $agent }
orchestration-logged-out = { $agent } la sina lon ala insa
orchestration-untold = mi ken ala lukin e ni: { $agent } li pali ala pali
orchestration-no-account = linja API ni li lon ala

## 設定 (src/ui/settings/orchestration.rs)

# Under 「オーケストレーション」 in the list of the settings. { $changed }: one of the two after it.
orchestration-value = nimi pali { $count } · { $changed }
orchestration-value-built-in = tan ilo Gasho
orchestration-value-changed = ante
orchestration-needs-update = wile e nanpa sin
orchestration-old-hub = ilo lawa Gasho (gasho-hub) li sin ala. tan ni la ona li ken ala awen e nasin ni. sina sin e ilo gasho-hub la sina ken ante lon ni.
orchestration-old-daemon = ilo gasho-daemon li sin ala lon ilo pali ale. tan ni la ona li ken ala kepeken e nasin ni. sina sin e ilo gasho-daemon la sina ken ante lon ni.
orchestration-not-saved-yet = nasin lon ni li awen ala. ilo ante en ilo gasho-daemon li awen kepeken e nasin pini.
orchestration-not-kept = mi ken ala awen e ona: { $why }
orchestration-discard = o weka e ante sina
orchestration-save-again = o awen sin
orchestration-reset = o tawa nasin open
orchestration-reset-ask = sina wile ala wile weka e nasin ale pi lawa kulupu, li tawa nasin open tan ilo Gasho? nimi pali sin sina en pali pona pi ante sina li weka.
orchestration-reset-confirm = o weka, o tawa nasin open

## Its orchestrator

orchestration-commander = jan ilo lawa
orchestration-commander-about = lipu open la sina open e “lawa kulupu” la lawa sona ni li nanpa wan
orchestration-commander-none = ala (sina wile e ona lon lipu open)
orchestration-own-model = lawa sona nanpa wan
# A model with its agent, as a list of those of every agent has it.
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (linja API)
# Whose model it is, beside its name.
orchestration-api-of = linja API pi ilo { $agent }

## Its roles

orchestration-roles = lawa sona pi nimi pali
orchestration-roles-about = jan ilo lawa li pana e pali tawa nimi pali ni. kulupu ona la lawa sona nanpa 1 pi ken pali li kama jo e pali. nasin ni li sama lon ilo ale.
orchestration-role = nimi pali
orchestration-role-model = lawa sona
# Over the roles where the two are in one column.
orchestration-role-and-model = nimi pali en lawa sona
# Beside a role: one that is the person's own, or one built in that was changed.
orchestration-role-own = tan sina
orchestration-role-changed = ante
orchestration-role-no-model = tenpo ni la lawa sona ala li ken pali
# Beside the model that takes a role: how many more candidates it has.
orchestration-role-others = ante { $count }
# Why a model was passed over. { $why }: one of the texts of 「Why a model cannot be used」.
orchestration-passed = { $model }: { $why }
orchestration-unread = ilo gasho-daemon li pana e pali nanpa 1 tawa ilo { $agent } la ona li lukin e kulupu pi lawa sona ona
orchestration-unread-short = mi sona ala e ken ona
orchestration-role-reset = o tawa nimi pali tan ilo Gasho
orchestration-role-delete = o weka e nimi pali ni
orchestration-candidate-add = o kama jo e lawa sona…
orchestration-candidate-remove = o weka tan kulupu
orchestration-role-new = o kama jo e nimi pali
orchestration-role-new-name = nimi pali (sama ni: ante toki)
orchestration-role-new-model = lawa sona…
orchestration-role-new-add = o kama jo
orchestration-role-no-name = o pana e nimi pali.
orchestration-role-there = “{ $name }” li lon.
orchestration-role-pick-model = o wile e lawa sona.
orchestration-role-too-many = nimi pali ante en nimi pali sin li ken { $max } taso.

## The Effort of a role

orchestration-effort-recommended = pona
# { $levels }: an Effort level, or orchestration-effort-range.
orchestration-effort-recommended-of = pona ({ $levels })
# { $usual }, { $hard }: the levels for usual work and for hard work.
orchestration-effort-range = { $usual } – { $hard }
# Beside an Effort level that was set.
orchestration-effort-fixed = ante ala
orchestration-effort-as-role = sama nimi pali
orchestration-effort-fixed-about = jan ilo lawa li wile e ante la Effort ni li awen. lawa sona li jo ala e ona la mi kepeken e Effort poka.
orchestration-effort-about = jan ilo lawa li lukin e wawa pali, li wile e Effort.
orchestration-effort-usual-about = tenpo mute la { $usual }. jan ilo lawa li ken ante e ona tawa pali.
orchestration-effort-range-about = tenpo mute la { $usual }. pali pi wawa mute la { $hard }. jan ilo lawa li ken ante e ona.

## What the models are good at

orchestration-models = pona pi lawa sona
orchestration-models-about = jan ilo lawa li wile e lawa sona tawa pali la ona li lukin e ni. nasin ni li sama lon ilo ale.
orchestration-models-others = lawa sona ante ({ $count })
orchestration-models-none = sitelen li lon ala
orchestration-tags = pali pona (o tu kepeken “,”)
orchestration-tags-example = sama ni: tenpo lili, alasa sona
orchestration-tags-too-many = pali pona li ken { $max } taso.
orchestration-tag-too-long = pali pona 1 li ken jo e sitelen { $max } taso.
orchestration-note = sitelen awen
orchestration-note-example = sama ni: ona li pona tawa lukin Rust
orchestration-model-reset = o tawa sitelen tan ilo Gasho
orchestration-model-clear = o weka e sitelen

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = poka selo kepeken
orchestration-limits-about = mute kepeken li kama nanpa ni la mi ante tawa lawa sona ante. tan ni la selo li pini ala e pali. pali pana la mi ante taso. jan ilo lawa la mi toki seme tawa sina, sina ken la mi ante. nasin ni li sama lon ilo ale.
orchestration-limits-worker = pali pana
orchestration-limits-worker-about = mute kepeken li kama nanpa ni la mi pana e pali tawa lawa sona ante pi nimi pali sama
orchestration-limits-commander-about = mute kepeken li kama nanpa ni la mi toki seme lon lipu pi tenpo pali: sina wile ala wile e lawa sona ante
orchestration-limits-default = { $share }% (nanpa wan)
