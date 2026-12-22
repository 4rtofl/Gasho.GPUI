# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = ilo
# The headings over the cards of the working servers and over the list of the browsers.
devices-machines = ilo pali
devices-browsers = ilo lipu
# The ＋ buttons beside those two headings, under the pointer.
devices-add-machine = o kama jo e ilo pali
devices-add-browser = o kama jo e ilo lipu
devices-shown-once-connected = mi linja tawa ilo lawa Gasho la ona li kama lon ni.
devices-no-machines = ilo pali li lon ala
devices-no-senju = Senju li lon ala

## The sentence at the top, and what it offers

devices-see-changes = o lukin e ante
devices-update-all = o sin e ale ({ $count })
# { $index }: the place among { $total } of the one updated now.
devices-updating-all = mi sin e ona… ({ $index }/{ $total })
# { $name }: the Gasho server or a working server, and { $step }: one of the steps of an update below.
devices-updating-step = { $name }: { $step }
devices-updating-to = mi sin tawa { $version }…
# { $name }: a working server's.
devices-lost-machine = mi ken ala linja tawa { $name }
# For a name that ends in a Latin letter or a digit.
devices-lost-machine-latin = mi ken ala linja tawa { $name }
devices-lost-machine-since = ona li open sin. 2 min li pini
devices-lost-hub = mi ken ala linja tawa ilo lawa Gasho
devices-lost-hub-since = ona li open sin. 2 min li pini
devices-offline = mi linja ala tawa ilo lawa Gasho
devices-offline-note = mi linja sin la mi pana e sona pi tenpo ni
devices-some-not-updated = ijo li ken ala kama sin
devices-some-not-updated-to = ijo li ken ala kama { $version }
devices-still-previous = ijo { $count } li awen lon nanpa pini
devices-not-logged-in = { $agent } la sina lon ala insa
devices-not-logged-in-note = { $machine } la sina ken ala kepeken e { $agent }
devices-db-failing = ilo lawa Gasho li ken ala sitelen lon poki sona
devices-db-failing-note = ijo kama en toki kama en lipu pali pi tenpo ni li awen ala
devices-checking = mi alasa e nanpa sin
devices-update-out = { $version } li lon
# { $names }: "Gasho server · 2 working servers", or one of the two.
devices-can-update = sina ken sin e { $names }
devices-update-by-command = { $names } la o pali e nimi lawa lon ilo ona. ni li sin e ona
devices-machine-count = ilo pali { $count }
devices-updated-to = { $version } li lon tenpo ni
devices-does-not-check = ilo lawa Gasho ni li alasa ala e nanpa sin
devices-check-failed = mi ken ala alasa e nanpa sin
devices-latest-unknown = mi sona ala e nanpa sin
devices-all-latest = ale li sin
# { $ago }: how long ago, such as 5 minutes ago.
devices-checked = mi alasa: { $ago }
# The button that checks, under the pointer.
devices-check-now = o alasa e nanpa sin lon tenpo ni

## The steps of an update

devices-step-install = mi kama jo e nanpa sin
devices-step-check = mi lukin e ni: ona li ken ala ken open
devices-step-wait = wile li awen e tenpo pana. mi awen e pini ona
devices-step-restart = mi ante, li open sin
devices-step-trial = mi lukin e nanpa sin
devices-step-unknown = mi pali
devices-hub-step-check = mi lukin e ni: ona li ken ala ken open, li ken ala ken open e poki sona
devices-hub-step-drain = mi awen e pini pi pali ale
devices-hub-step-restart = mi ante, li open sin
devices-hub-step-trial = mi lukin e nanpa sin (1 min. ona li ken ala open la nanpa pini li kama sin)
devices-trial = mi lukin e nanpa sin (ona li ken ala open la nanpa pini li kama sin)
# { $length }: devices-minutes or devices-seconds.
devices-trial-for = mi lukin e nanpa sin ({ $length }. ona li ken ala open la nanpa pini li kama sin)
devices-minutes = { $count } min
devices-seconds = { $count } s

## The cards

devices-hub-version-unknown = gasho-hub · mi sona ala e nanpa
# After "Connected · ".
devices-version-unknown = mi sona ala e nanpa
devices-not-connected-yet = ona li linja ala
devices-this-device = ilo ni
# When a browser was last connected, under the pointer.
devices-last-seen = linja pini
# 「すべて更新」 updates it after the one it updates now.
devices-queued = awen

## What a card says when something is to be done about it

devices-lost-machine-note = ona li open sin. 2 min li pini, taso ona li linja ala. o lukin e lipu pali pi ilo pali.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon, Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = ona li open sin. 2 min li pini, taso ona li linja ala. o lukin e lipu pali lon ilo pi ilo lawa Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub, Mac: ~/Library/Logs/gasho-hub.log
# Over the command that installs gasho-daemon.
devices-machine-install = ilo Gasho li ken ala sin e nanpa ni. o pali e nimi lawa ni lon tenpo 1. tenpo kama la ilo Gasho li ken.
devices-machine-install-to = ilo Gasho li ken ala sin e nanpa ni tawa { $version }. o pali e nimi lawa ni lon tenpo 1. tenpo kama la ilo Gasho li ken.
# Over the command that installs gasho-hub.
devices-hub-install = ilo Gasho li ken ala sin e nanpa ni. o pali e nimi lawa ni lon tenpo 1. tenpo kama la ilo Gasho li ken.
devices-cannot-update = ilo Gasho li ken ala sin e ona.
devices-update-failed = mi ken ala sin tawa { $version } ({ $ago }). ala li ante.
devices-rolled-back = { $from } li ken ala open. tan ni la { $to } li kama sin ({ $ago }).
# { $elapsed }: how long, such as 1 hr 30 min.
devices-db-failed = mi ken ala sitelen lon poki sona (hub.db) (tan { $elapsed } pini. pakala pini: { $ago }). sina ken awen lukin, li ken awen pali. taso ijo kama en toki kama en lipu pali pi tenpo ni li awen ala. ilo pi ilo lawa Gasho la o lukin e ni: ona li jo ala jo e ma, ona li ken ala ken sitelen lon hub.db.
devices-codex-old = ilo Gasho li sona e { $version }. nanpa ni li sin ala
devices-agy-missing = mi lukin ala e agy (o pana e ona tawa PATH, anu o toki e nasin ona lon GASHO_AGY_BIN)
devices-agy-needs-hub = sina sin e ilo lawa Gasho tawa { $version } la sina ken kepeken e ona

## The menu of a card

devices-menu-update = o sin tawa { $version }
devices-menu-revert = o kepeken sin e { $version }
devices-unregister = o jo ala

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = sina wile ala wile sin e ilo gasho-daemon lon “{ $name }” tawa { $version }?
devices-revert-machine-title = sina wile ala wile kepeken sin e ilo gasho-daemon { $version } lon “{ $name }”?
devices-update-hub-title = sina wile ala wile sin e ilo lawa Gasho tawa { $version }?
devices-revert-hub-title = sina wile ala wile kepeken sin e ilo lawa Gasho { $version }?
devices-update-all-title = sina wile ala wile sin e ijo { $count }?
# { $version }: the one all of them go to.
devices-update-all-title-to = sina wile ala wile sin e ijo { $count } tawa { $version }?
devices-update-run = o sin
devices-revert-run = o kepeken sin
devices-update-starting = mi open…
devices-changes-since = o lukin e ante tan { $version } lon ilo GitHub
devices-changes-tip = o lukin e ante lon ilo GitHub
# { $version } is already on the machine.
devices-machine-switches = { $version } li lon ilo. mi ante tawa ona, li open sin e ilo gasho-daemon.
devices-machine-installs = mi kama jo e { $version }, li lukin e ni: ona li ken ala ken open. ona li ken la mi ante, li open sin e ilo gasho-daemon. pakala li lon la mi ante e ala.
devices-machine-restart = tenpo pali li pini ala. ilo li open sin la (10 s) sona pi ilo pali ni li kama ala.
# { $length }: devices-minutes or devices-seconds.
devices-machine-goes-back = nanpa sin li open pona ala la (ona li pini lon insa pi { $length }) nanpa pini li kama sin.
devices-inputs-wait = wile { $count } li awen e tenpo pana. ona ale li pana la mi ante. 5 min li pini, ona li awen la mi sin ala.
# As devices-inputs-wait, of one of the working servers 「すべて更新」 updates.
devices-inputs-wait-one = wile { $count } li awen e tenpo pana. ona ale li pana la mi ante. 5 min li pini, ona li awen la mi sin ala e ilo pali ni.
devices-requests-wait = wile ken { $count } li awen e sina. ilo li open sin la ilo Gasho li ken ala pana e sona. o pana e ona lon ilo sitelen anu ilo Anthropic.
devices-hub-switches = { $version } li lon ilo. mi ante tawa ona, li open sin e ilo lawa Gasho.
devices-hub-installs = mi kama jo e { $version }, li lukin e ni: ona li ken ala ken open, li ken ala ken open e poki sona (poki sona sama). ona li ken la mi ante, li open sin e ilo lawa Gasho. pakala li lon la mi ante e ala.
devices-hub-drains = pali ale pi tenpo ni (pana tawa tenpo pali, open, ilo sin) li pini la mi open sin. tenpo ni la pali sin li ken ala kama. 2 min li pini, pali li awen la mi sin ala.
devices-hub-restart = ona li open sin la (tenpo lili) sina ken ala linja tawa Gasho. tenpo pali li awen pali lon ilo pali.
devices-hub-goes-back = nanpa sin li open pona ala la (ona li pini lon insa pi 1 min) nanpa pini li kama sin.
devices-hub-reloads = lipu open li linja sin la ona li lukin sin e lipu sin. toki sina li lon poki sitelen la ona li wile sona e ni: ona o lukin sin anu seme.
devices-update-all-note = mi sin e ona tan sewi tawa anpa. tenpo pali li pini ala. sina tawa lipu ante la mi sin ala e ante.

## Why an update did not go

devices-already-starting = mi open e pali sin
devices-start-unconfirmed = mi sona ala e ni: ona li open ala open.
devices-start-failed = mi ken ala open e pali sin.
# Before ": " and the reason.
devices-start-failed-why = mi ken ala open e pali sin
# { $why }: a sentence, such as common-result-lost.
devices-not-started = mi ken ala open e pali sin tawa { $version }. { $why }
devices-gave-up = mi sin tawa { $version }. 10 min li pini, taso ona li pini ala. mi awen ala, li tawa ijo kama.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = ni li ante e nimi lon lipu ilo, lon poka. nimi li sama lon ilo ale.
devices-rename-note = ni li ante e nimi lon lipu ilo. nimi li sama lon ilo ale.
devices-unregistering = mi jo ala e ona…
devices-unregister-this-title = sina wile ala wile e ni: ilo Gasho li jo ala e ilo ni?
devices-unregister-this-note = sina kepeken e ilo ni (“{ $name }”) lon tenpo ni. ilo Gasho li jo ala e ona la lipu pi kama jo li kama. sina ken kepeken sin e ona lon pini pi kama jo sin.
# { $device }: devices-named.
devices-unregister-title = sina wile ala wile e ni: ilo Gasho li jo ala e { $device }?
devices-unregister-note = ilo Gasho li jo ala e ona la sina ken kepeken sin e ona lon pini pi kama jo sin.
# In a sentence. { $kind }: devices-kind-machine, devices-kind-browser or Senju.
devices-named = { $kind } “{ $name }”
devices-kind-machine = ilo pali
devices-kind-browser = ilo lipu

## Registering a device (src/ui/devices/register.rs)

devices-register-title = o kama jo e ilo
devices-tab-browser = ilo lipu
devices-tab-machine = ilo pali
devices-code-new = o pali e nimi len
devices-code-issuing = mi pali e nimi len…
devices-code-failed = mi ken ala pali e nimi len.
# { $time }: such as 9:05.
devices-code-left = tenpo awen: { $time }
devices-code-expired = tenpo li pini
devices-code-again = o pali e nimi len sin
devices-register-browser = o open e ilo Gasho lon ilo ante, o pana e nimi len ni.
devices-register-machine = o pali e nimi lawa ni lon ilo ona.
# The button beside the code, under the pointer.
devices-register-copy = o pali sama e nimi len

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = mi pini e ilo Claude Code pi toki { $count }. toki pini lon poka pi lipu lili li ken open sin e ona lon ilo Gasho.
