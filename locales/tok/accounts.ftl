# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = nimi jan
# Under the title, on the accounts' screen.
accounts-note = ni li nimi jan pi ilo pali ale: Claude Code, Codex, Antigravity, linja API.
accounts-note-two-agents = ni li nimi jan pi ilo pali ale: Claude Code, Codex.
accounts-no-machines = ilo pali li lon ala.
accounts-awaiting-machines = mi awen e kulupu pi ilo pali…
accounts-no-agents = mi lukin ala e ilo Claude Code, li lukin ala e ilo Codex.
accounts-agents-untold = ilo gasho-daemon ni li pana ala e sona pi jan ilo.
accounts-daemon-too-old = ilo gasho-daemon ni la sina ken ala kama insa lon ni, li ken ala ante e nimi jan. o sin e ona.
# Over the command that logs in.
accounts-log-in-by-command = o pali e nimi lawa ni lon ilo pali, o kama insa.
accounts-none = nimi jan li lon ala.
# { "+" } is the button by the working server's name.
accounts-none-add = nimi jan li lon ala. o kama jo e ona kepeken ＋.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = linja API
accounts-how-claude = o kama insa lon ilo lipu, o pana e nimi len
accounts-how-codex = o pana e nimi len lon ilo lipu
accounts-how-antigravity = o kama insa lon Google, o pana e nimi len
accounts-how-api = o pana e URL e lawa sona e nimi len API

## An account

# What an account is called that has no address to call it by; it may be in a sentence.
accounts-home = nimi jan pi ilo ni
accounts-no-address = nimi jan pi sona ala
accounts-this-one = nimi jan ni
accounts-state-ready = sina ken kepeken
accounts-state-logged-out = sina lon ala insa
accounts-state-unchecked = mi ken ala lukin e ona
accounts-state-unknown = mi sona ala e ona
accounts-no-limits = ni li esun Claude.ai ala. tan ni la selo kepeken li lon ala
accounts-reading-usage = mi lukin e mute kepeken…

## The buttons of the list

accounts-add = o kama jo e nimi jan
accounts-log-in = o kama insa
accounts-log-out = o tawa selo
accounts-make-default = o kama nanpa wan

## What is asked before it is done

accounts-ask-switch = wan toki Codex { $count } li pali lon tenpo ni. sina ante la ilo Codex li open sin, wan toki ona li pini. sina wile ala wile ante?
accounts-ask-log-out = { $name } la sina wile ala wile tawa selo?
accounts-ask-log-out-default = { $name } la sina wile ala wile tawa selo? ona li nanpa wan. ona li weka la nimi jan pi ilo ni li kama nanpa wan.
# { $provider }: the kind, such as Claude Code.
accounts-ask-log-out-of = { $name } pi ilo { $provider } la sina wile ala wile tawa selo?
# Over the list of the sessions.
accounts-ask-log-out-in-use = tenpo pali ni li kepeken e { $name }. sina tawa selo la ona li ken ala awen kepeken e nimi jan ni. sina wile ala wile tawa selo?
accounts-ask-remove-api = sina wile ala wile weka e linja API “{ $name }”? nimi len li weka tan ilo ni.
# Over the list of the sessions.
accounts-ask-remove-api-in-use = tenpo pali ni li kepeken e linja API “{ $name }”. sina weka e ona la tenpo pali ni li ken ala awen kepeken e ona. sina wile ala wile weka e ona?
accounts-switch-now = o pini e pali, o ante
accounts-log-out-now = o tawa selo
accounts-remove-now = o weka

## What was done, under the accounts

accounts-logged-in = sina kama insa.
accounts-logged-out = { $name } la sina tawa selo.
accounts-removed = mi weka e { $name }.
accounts-added = mi kama jo e { $name }.
accounts-cvp-on = { $name } la CVP li kama pali. tenpo pali Opus en Sonnet en Mythos pi nimi jan ni la “CVP” li lon nimi pi lawa sona.
accounts-cvp-off = { $name } la CVP li lape.
accounts-switched = mi ante tawa { $name }. tenpo pali sin li kepeken e ona.
# { $count }: how many of Codex's turns stopped.
accounts-switched-stopped = mi ante tawa { $name }. wan toki Codex { $count } li pini.
# { $provider }: the kind it is now the default of, such as Codex.
accounts-default-set = { $name } li kama nanpa wan pi ilo { $provider }. tenpo pali sin li kepeken e ona.
accounts-default-set-stopped = { $name } li kama nanpa wan pi ilo { $provider }. wan toki Codex { $count } li pini.
accounts-failed = mi ken ala.

## A login under way

accounts-open-login-page = o open e lipu pi kama insa
accounts-copy-url = o pali sama e URL
accounts-login-page = 1. o open e lipu pi kama insa, o kama insa.
accounts-login-enter-code = 2. o pana e nimi len ni lon lipu.
accounts-login-paste-code = 2. sina kama insa la nimi len li lon lipu. o pana e ona lon ni.
# In the empty field.
accounts-code = nimi len
accounts-send-code = o pana
accounts-login-waiting = mi awen e kama insa sina…
accounts-cancel-login = o pini e kama insa

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

# { $provider }: Claude Code, Codex or Antigravity.
accounts-add-title = o kama jo e nimi jan { $provider }
accounts-add-api-title = o kama jo e linja API
# { $machine }: the working server's name.
accounts-add-saved-on = ona li awen lon { $machine }
# { $detail }: the kind and the plan or the model, such as Claude Code · Max.
accounts-add-done = mi kama jo e { $detail }
accounts-step-page = o open e lipu pi kama insa, o kama insa
accounts-step-google = o kama insa kepeken nimi jan Google
accounts-step-enter-code = o pana e nimi len ni lon lipu
accounts-step-paste-code = sina kama insa la nimi len li lon lipu. o pana e ona lon ni
accounts-step-paste-code-google = o pana e nimi len pi lipu ona lon ni
accounts-step-wait = o awen e pini pi kama insa
accounts-login-starting = mi open e kama insa…
accounts-login-again = o open sin
accounts-login-not-started = mi ken ala open e kama insa.
accounts-code-refused = nimi len li pona ala.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL API sama Anthropic
accounts-api-model = nimi pi lawa sona
accounts-api-context = poki toki (ken)
accounts-api-key = nimi len API
accounts-api-key-note = ona li awen lon ilo pali ni taso. ilo lawa Gasho li jo ala e ona
accounts-api-key-show = o lukin e nimi len
accounts-api-key-hide = o len e nimi len
accounts-api-name-wrong = nimi o jo e sitelen 1 – { $max }, o jo ala e sitelen len.
accounts-api-model-wrong = nimi pi lawa sona o jo e sitelen 1 – { $max }, o jo ala e sitelen len.
accounts-api-context-wrong = nimi lili pi poki toki o 1 – { $max }.
accounts-api-key-wrong = nimi len API o linja 1, o jo e sitelen 1 – { $max }, o jo ala e ala e sitelen len.
accounts-api-url-wrong = URL li pona ala.
accounts-api-url-scheme = URL o open kepeken https:// anu http://.
accounts-api-url-login = URL li ken ala jo e nimi jan e nimi len.
accounts-api-url-far = URL http li ken tawa ilo ni, tawa ilo poka, tawa Tailscale taso. ante la o kepeken e https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = o ante e nimi jan
accounts-switch-about = tenpo pali ni li lape, li kama pali lon toki sama kepeken nimi jan ante. poki awen li weka. tan ni la toki kama li wile e tenpo mute, li kepeken mute.
accounts-switch-about-paused = tenpo pali li lape la ona li kama pali kepeken nimi jan ante.
accounts-switch-current = nimi jan pi tenpo ni: { $name }
accounts-switch-run = o ante
accounts-switch-running = mi ante…
accounts-switch-failed = mi ken ala ante e nimi jan.
# Why the session cannot be switched, in the words gasho-daemon refuses with.
accounts-switch-not-claude = tenpo pali Claude Code taso li ken ante e nimi jan.
accounts-switch-api-stays = toki li pali kepeken linja API la ona li ken ala ante e nimi jan (toki sina li ken ala tawa ma ante).
accounts-switch-in-turn = jan ilo li pali la nimi jan li ken ala ante. ona li awen la o ante.
accounts-switch-input-waits = wile sina li awen e tenpo pana. ona ale li pana, jan ilo li awen la o ante.
accounts-switch-background = pali li lon monsi. ona li pini la o ante. sina ken pini e ona.
accounts-switch-no-target = nimi jan ante li lon ala. o kama insa lon lipu pi nimi jan.
