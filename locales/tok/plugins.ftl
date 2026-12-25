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
plugins-runs = ona li pali e nimi lawa ni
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
plugins-may-process = pali e nimi lawa
plugins-may-github-read = lukin lon ilo GitHub
plugins-may-github-write = sitelen lon ilo GitHub
plugins-may-files-read = lukin e lipu pi poki pali
plugins-may-session-read = lukin e toki pi tenpo pali
plugins-may-session-ask = pana e toki seme tawa sama pi tenpo pali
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
plugins-where-hub = ilo Gasho en ilo lawa Gasho
plugins-where-hub-and-everywhere = ilo Gasho en ilo lawa Gasho en ilo pali ale
plugins-where-unknown = ona li pali lon ilo Gasho, li ken pali lon ilo ante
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
# Why a screen that needs a plugin, such as Just Chat or the terminal, cannot be used.
plugins-is-missing = sina jo ala e ilo sin ni.
plugins-is-disabled = ilo sin ni li lape.
plugins-api-unsupported = ilo ni li ken ala kepeken e API pi ilo sin ni.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

# app: what the plugin's manifest calls that part.
plugins-part-none = ilo sin ni li jo ala e component tawa ilo Gasho (app).
# { $api }, { $wanted }: such as 2.1.
plugins-part-newer-api = ilo Gasho ni li ken kepeken e wan app pi API { $api } anu pini (ilo sin ni: { $wanted }).
plugins-part-disabled = { $name } li lape.
plugins-part-unavailable = ilo ni li ken ala kepeken e wan app.
plugins-part-not-here = lipu ni la wan app pi ilo sin li ken ala pali.
plugins-part-no-wasmtime = mi ken ala open e wasmtime: { $error }
plugins-part-no-thread = mi ken ala pali e linja pali pi ilo sin: { $error }
plugins-part-no-runtime = mi ken ala pali e ma pali pi ilo sin: { $error }
plugins-part-stopped = ilo sin li pini e pali.
# The app itself failed at running it.
plugins-part-panicked = mi kepeken e ilo sin la mi pakala. tan ni la mi pini e pali ona.
plugins-part-failed = pakala li lon. o lukin e lipu pali pi ilo Gasho.
plugins-component-not-started = mi ken ala open e component: { $error }
plugins-component-wrong-shape = nasin component li pakala: { $error }
plugins-component-too-large = component li suli ike ({ $size } B).
plugins-component-unread = mi ken ala lukin e component: { $error }
# What the part asked the Gasho server.
plugins-call-no-answer = ilo lawa Gasho li pana ala e toki.
plugins-call-not-sent = mi ken ala pana e ona tawa ilo lawa Gasho.
plugins-call-bad-json = ijo ni li JSON ala.
# In the operations log. { $name }: the plugin. { $method }: what its part called, by its name in the code.
plugins-log-call = { $name }: { $method }
# The view is not one the part has open.
plugins-view-missing = view ni li lon ala. o open sin e ona.
# In place of the part of a view that a newer Gasho draws, such as a button.
plugins-view-unknown-part = nanpa Gasho ni li ken ala sitelen e wan ni
plugins-view-bad-tree = nasin pi wan lipu li pakala.
plugins-view-no-part = wan pi ilo sin li pana e lipu ni. ona li pali ala lon tenpo ni.
plugins-view-server-missing = ilo pali pi lipu ni li lon ala.
plugins-view-server-offline = { $server } li linja ala. tan ni la mi ken ala pana e lipu ni.
# { $why }: one of the two after it, plugins-state-off and the others like it, or what failed.
plugins-view-unusable = mi ken ala kepeken e { $plugin } lon { $server }. tan ni la mi ken ala pana e lipu ni ({ $why }).
plugins-view-why-old = nanpa ona li ken ala pana e lipu ni
plugins-view-why-not-there = ona li lon ala
plugins-view-too-many = lipu open pi ilo sin li mute ike. o len e lipu ante.
plugins-view-timed-out = ona li wile e tenpo mute ike. tan ni la mi pini e pali ona.
# In a view, where a session's terminal, its conversation or its row is to be. { $id }: the session's.
plugins-view-session = tenpo pali { $id }
