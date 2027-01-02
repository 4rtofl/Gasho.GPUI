# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orchestration

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = This session becomes the orchestrator: it gives work to sessions of other agents and models, and puts their results together.
orchestration-commander-model = Orchestrator’s model
# In the menu of a 「＋」, beside the item that starts a session.
orchestration-launch = Start with orchestration…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

# { $limit }: usage-week-limit and the others like it, or orchestration-limit-of-model.
orchestration-limit = { $limit } of { $agent }
orchestration-limit-of-account = { $limit } of { $agent } ({ $account })
# Of one model, or a group of them, alone.
orchestration-limit-of-model = { $model } limit
# { $limit }: one of the two above. What happened, first in the card.
orchestration-reached = { $limit } reached.
orchestration-used = { $limit } { $percent }% used.
orchestration-near = { $limit } almost reached.
# The same, as why the work went to another model.
orchestration-as-reached = { $limit } was reached
orchestration-as-used = { $limit } was { $percent }% used
orchestration-as-near = { $limit } was almost reached
# Right after what happened. { $reset }: usage-reset-at or usage-reset-on.
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }It has already reset.
# What comes of the session that is not handed over: alone, or in orchestration-not-switched.
orchestration-stays-once-usable = You can continue in this conversation once it’s available again
orchestration-stays-after-reset = You can continue in this conversation after the reset
orchestration-stays = You can continue in this conversation as it is
# 「切り替えない」 is the button beside it, orchestration-handoff-keep.
orchestration-not-switched = “Don’t switch”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Orchestrator handoff
# 「引き継いで続行」 is its button, orchestration-handoff-go.
orchestration-handoff-about = “Hand over” makes the model you choose the new orchestrator. It takes over the progress of the steps and the work under way, and continues. This conversation stays.
orchestration-handoff-none = No model can take over right now: each is unavailable or has little usage left. This conversation stays.
# Beside the first of the models.
orchestration-handoff-best = Recommended
orchestration-handoff-keep = Don’t switch
orchestration-handoff-go = Hand over
orchestration-handoff-going = Handing over…
orchestration-handoff-failed = That didn’t work. Try again.
# At the top of the screen, once the session was left. { $says }: what the Gasho server or gasho-daemon says.
orchestration-handoff-notice = Handing over “{ $session }”: { $says }
# Under the header of a session whose work went on with another model.
orchestration-rerouted = Switched from { $from } to { $to }

## The card that asks whether to trust the folder of a subtask (src/ui/composer/trust.rs)

orchestration-trust = Folder trust
# { $name }: the subtask's. Its folder and clone-trust-warnings, with what Claude Code points out of it, are under this.
orchestration-trust-asks = Trust this folder and start “{ $name }”?
orchestration-trust-about = If you trust it, Claude Code can read and write the files in this folder and run commands. The settings and hooks in the folder may run without asking you. Claude Code remembers your choice, and you won’t be asked again.
# After 「信頼して始める」, asked again.
orchestration-trust-changed = The warnings from Claude Code changed, so the folder isn’t trusted yet. Check the new warnings and answer again.
# Beside its buttons, orchestration-trust-refuse and orchestration-trust-go.
orchestration-trust-refusing = “Don’t trust”: the task doesn’t start, and the orchestrator is told
orchestration-trust-refuse = Don’t trust
orchestration-trust-go = Trust and start
orchestration-trust-going = Starting…
# At the top of the screen, once the card is gone. { $says }: what the Gasho server or gasho-daemon says.
orchestration-trust-notice = Trusting the folder of “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } isn’t installed
orchestration-logged-out = Not logged in to { $agent }
orchestration-untold = Couldn’t check { $agent }
orchestration-no-account = This API connection doesn’t exist

## 設定 (src/ui/settings/orchestration.rs)

# Under 「オーケストレーション」 in the list of the settings. { $changed }: one of the two after it.
orchestration-value = { $count ->
    [one] { $count } role · { $changed }
   *[other] { $count } roles · { $changed }
}
orchestration-value-built-in = built-in
orchestration-value-changed = changed
orchestration-needs-update = Needs an update
orchestration-old-hub = This needs a Gasho server (gasho-hub) that can keep these settings. Update gasho-hub to change them here.
orchestration-old-daemon = No working server has a gasho-daemon that supports these settings. Update gasho-daemon to change them here.
orchestration-not-saved-yet = What’s shown here isn’t saved yet. Your other devices and gasho-daemon still use the previous settings.
orchestration-not-kept = Couldn’t save: { $why }
orchestration-discard = Discard changes
orchestration-save-again = Save again
orchestration-reset = Reset to defaults
orchestration-reset-ask = Clear all orchestration settings and go back to the built-in defaults? The roles you added and the strengths you edited are cleared too.
orchestration-reset-confirm = Go back to the built-in defaults

## Its orchestrator

orchestration-commander = Orchestrator
orchestration-commander-about = The model chosen first when you turn on “Orchestration” in the start form
orchestration-commander-none = Not set (choose in the start form)
orchestration-own-model = Default model
# A model with its agent, as a list of those of every agent has it.
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API connection)
# Whose model it is, beside its name.
orchestration-api-of = API connection for { $agent }

## Its roles

orchestration-roles = Models for each role
orchestration-roles-about = The roles of the work the orchestrator gives out. The first candidate that can be used, from the top, takes the role. The same on all your devices.
orchestration-role = Role
orchestration-role-model = Model
# Over the roles where the two are in one column.
orchestration-role-and-model = Role and model
# Beside a role: one that is the person's own, or one built in that was changed.
orchestration-role-own = Custom
orchestration-role-changed = Changed
orchestration-role-no-model = No model is available right now
# Beside the model that takes a role: how many more candidates it has.
orchestration-role-others = +{ $count } more
# Why a model was passed over. { $why }: one of the texts of 「Why a model cannot be used」.
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon reads { $agent }’s list of models when it first gives work to it
orchestration-unread-short = Not known yet if it can be used
orchestration-role-reset = Reset this role
orchestration-role-delete = Delete this role
orchestration-candidate-add = Add a model…
orchestration-candidate-remove = Remove from the candidates
orchestration-role-new = Add a role
orchestration-role-new-name = Role name (e.g. Translation)
orchestration-role-new-model = Model…
orchestration-role-new-add = Add
orchestration-role-no-name = Enter a name for the role.
orchestration-role-there = “{ $name }” already exists.
orchestration-role-pick-model = Choose a model for the role.
orchestration-role-too-many = You can change or add up to { $max } roles in all.

## The Effort of a role

orchestration-effort-recommended = Recommended
# { $levels }: an Effort level, or orchestration-effort-range.
orchestration-effort-recommended-of = Recommended ({ $levels })
# { $usual }, { $hard }: the levels for usual work and for hard work.
orchestration-effort-range = { $usual }–{ $hard }
# Beside an Effort level that was set.
orchestration-effort-fixed = Fixed
orchestration-effort-as-role = Same as the role
orchestration-effort-fixed-about = Runs at this level whatever the orchestrator decides, or at a near one if the model doesn’t have it.
orchestration-effort-about = The orchestrator decides by how hard the work is.
orchestration-effort-usual-about = Usually { $usual }. The orchestrator may change it to suit the work.
orchestration-effort-range-about = Usually { $usual }, and { $hard } for hard work. The orchestrator may change it.

## What the models are good at

orchestration-models = What the models are good at
orchestration-models-about = The orchestrator reads this when it chooses a model for the work. The same on all your devices.
orchestration-models-others = Other models ({ $count })
orchestration-models-none = Nothing written yet
orchestration-tags = Good at (separate with commas)
orchestration-tags-example = e.g. fast, research
orchestration-tags-too-many = You can enter up to { $max } things it’s good at.
orchestration-tag-too-long = Each thing it’s good at can be up to { $max } characters.
orchestration-note = Notes
orchestration-note-example = e.g. Good at reviewing Rust
orchestration-model-reset = Go back to built-in
orchestration-model-clear = Clear

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = When little usage is left
orchestration-limits-about = How much of a limit may be used before work goes to another model, so that it doesn’t stop. Work given out is switched automatically; the orchestrator asks you first. The same on all your devices.
orchestration-limits-worker = Work given out
orchestration-limits-worker-about = Past this share, the work goes to the role’s next candidate automatically
orchestration-limits-commander-about = Past this share, you’re asked in the conversation whether to hand over to another model
orchestration-limits-default = { $share }% (default)
