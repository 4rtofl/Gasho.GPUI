# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = ilo sin
plugins-search = o alasa kepeken nimi, kepeken pali
plugins-tab-installed = jo mi
plugins-tab-find = o alasa
plugins-tab-updates = sin
plugins-none-match = ilo sin ala li sama.
plugins-none-to-update = ilo sin ale li sin.
plugins-none-installed = sina jo ala e ilo sin.
# GashoPlugins is the repository whose plugins the catalog lists.
plugins-no-catalog = kulupu GashoPlugins li lon ala.
plugins-catalog-loading = mi lukin e kulupu…
plugins-catalog-empty = GashoPlugins li jo ala e ilo sin.
plugins-catalog-not-loaded = mi lukin ala e kulupu.
# Under the title, with no catalog.
plugins-on-server = ni li ilo sin pi ilo lawa Gasho.
# { $why }: what the Gasho server says.
plugins-catalog-failed = mi ken ala lukin e kulupu: { $why }

## Updating them all

plugins-update-all = o sin e ale ({ $count })
# { $name }: the plugin being updated, the { $index }th of { $total }.
plugins-updating-all = mi sin e ona… ({ $index }/{ $total }): { $name }
plugins-update-all-ask = sina wile ala wile sin e ilo sin { $count }?
plugins-update-all-how = mi kama jo e nanpa sin tan GashoPlugins, li ante e ilo sin 1 lon tenpo 1. ante li pini la nanpa sin li pali lon ilo Gasho open, lon ilo gasho-daemon.
plugins-update-all-failed-one = ilo sin li pakala la mi ante ala e ona, li awen sin e ante.
plugins-update-all-leaving = sina tawa lipu ante la ilo sin pi tenpo ni li kama sin, taso mi sin ala e ante.
plugins-confirm-update = o sin

## A card and its button

# { $count }: how many kinds of things it asks Gasho to do, beside a lock.
plugins-actions = pali { $count }
plugins-asks = pali pi ilo sin ni lon ilo Gasho
plugins-install = o kama jo
plugins-installing = mi kama jo e ona…
# Said for 2 seconds once it is done, as plugins-updated is.
plugins-installed = mi kama jo e ona
# It is installed: the button opens its detail.
plugins-is-installed = mi jo
plugins-update = o sin
plugins-updating = mi sin e ona…
plugins-updated = ona li sin

## What a plugin may do, one to a line

plugins-may-input = pana e toki tawa tenpo pali
plugins-may-launch = open e tenpo pali
plugins-may-remove-session = weka e tenpo pali
plugins-may-remove-worktree = weka e worktree
plugins-may-notification = kute e toki kama pi tenpo pali
plugins-may-terminal = open e ilo sitelen
# { $permissions }: the texts above, with common-comma between them.
plugins-permissions = ken: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = ona li ken ala pali lon ilo pali.
plugins-old-daemon = ilo gasho-daemon lon ilo pali li sin ala.
plugins-not-in-catalog = ona li lon ala kulupu GashoPlugins.
plugins-absorbed = ona li kama wan pi ilo Gasho. o weka e ona.
plugins-two-themes = kule ilo 2 anu mute li pali. { $theme } li lon tenpo ni. o lape e kule ilo ante.
# { $version }: the newer version. { $api }: the plugin API it is written for, such as 1.31.
plugins-version-needs-api = { $version } li wile e API { $api }.
plugins-needs-api = ilo Gasho ni li ken ala kepeken e ona (ona li wile e API { $api } pi ilo sin).
plugins-disabled = ona li lape.
plugins-in-development = pali li pini ala (ona li kama tan linja)
plugins-web-part = wan ona pi sitelen ilo li pali ala lon ilo Gasho ni (ona li pali lon ilo lipu).

## Its detail

plugins-asks-nothing = ona li ante ala e tenpo pali, li ante ala e worktree
plugins-where = ma pali
plugins-where-everywhere = ilo Gasho en ilo pali ale
plugins-where-app = ilo Gasho taso
plugins-open-settings = o open e nasin pi ilo sin ni
plugins-enabled-at-once = sina kama jo e ona la ona li pali.
plugins-detail-installing = mi kama jo e ona…
plugins-detail-updating = mi sin e ona…
plugins-detail-changing = mi ante e ona…
plugins-update-to = o sin tawa v{ $version }
plugins-enable = o kama pali
plugins-disable = o lape
plugins-remove = o weka
# Of one linked from a folder being developed: the folder stays.
plugins-remove-link = o weka (linja li weka)
plugins-disabled-everywhere = ona li lape. tan ni la ona li pali ala lon ilo pali ale.
plugins-no-working-servers = ilo pali li lon ala.

## How its part on a working server stands

plugins-state-running = pali
plugins-state-stopped = kama open
plugins-state-off = lape
plugins-state-old = ilo gasho-daemon li sin ala
plugins-state-failed = pakala

## Before it is installed

plugins-install-ask = sina wile ala wile kama jo e { $name }?
# { $version }: such as v1.2.0.
plugins-version-description = { $version } · { $description }
plugins-install-note = sina kama jo e ona la ona li pali. ken pi ilo sin li sama ken pi ilo Gasho.
plugins-install-servers = wan ona pi ilo pali li pali lon ilo pali ale (ilo pali kama la ni li sama).

## Removing it, with 元に戻す

plugins-removed = mi weka e { $name }
# 元に戻す was pressed: it was kept.
plugins-restored = { $name } li kama sin

## Its settings

plugins-setting-shared = nasin ni li sama lon ilo ale
plugins-not-a-number = o pana e nanpa.

## Errors

plugins-not-installed-now = mi ken ala kama jo e ona.
plugins-not-updated = mi ken ala sin e ona.
plugins-not-updated-to = mi ken ala sin tawa { $version }.
plugins-not-removed = mi ken ala weka e ona.
# { $failed }: one of the texts above, or common-not-changed. { $why }: why, as a sentence.
plugins-failed-why = { $failed } { $why }
plugins-waiting = ijo ante li ante lon tenpo ni. mi awen e pini ona.
# Why a screen that needs a plugin, such as Just Chat or the terminal, cannot be used.
plugins-is-missing = sina jo ala e ilo sin ni.
plugins-is-disabled = ilo sin ni li lape.
plugins-api-unsupported = ilo ni li ken ala kepeken e API pi ilo sin ni.
# What was asked of a plugin may have been done or not.
plugins-result-unknown = linja tawa ilo lawa Gasho li pakala. tan ni la mi sona ala e pini.
