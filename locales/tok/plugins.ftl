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
# { $name }: plugins-may-process. { $commands }: the commands it may run, with common-dot between them.
plugins-may-process-only = { $name } ({ $commands })
# { $permissions }: the texts above, with common-comma between them.
plugins-permissions = ken: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = ona li ken ala pali lon ilo pali.
plugins-old-daemon = ilo gasho-daemon lon ilo pali li sin ala.
# Before one, or all of them, are updated. { $servers }: working servers. { $plugins }: the plugins’ names.
plugins-old-daemons = { $servers } la ilo gasho-daemon li sin ala. tan ni la nanpa ni li ken ala pali lon ona. nanpa 1 la o sin e ilo gasho-daemon.
plugins-old-daemons-of-all = { $servers } la ilo gasho-daemon li sin ala. tan ni la nanpa sin pi ilo sin ni li ken ala pali lon ona: { $plugins }. nanpa 1 la o sin e ilo gasho-daemon.
plugins-not-in-catalog = ona li lon ala kulupu GashoPlugins.
plugins-absorbed = ona li kama wan pi ilo Gasho. o weka e ona.
plugins-two-themes = kule ilo 2 anu mute li pali. { $theme } li lon tenpo ni. o lape e kule ilo ante.
# { $version }: the newer version. { $api }: the plugin API it is written for, such as 1.31.
plugins-version-needs-api = { $version } li wile e API { $api }.
plugins-needs-api = ilo Gasho ni li ken ala kepeken e ona (ona li wile e API { $api } pi ilo sin).
plugins-disabled = ona li lape.
plugins-in-development = pali li pini ala (ona li kama tan linja)
plugins-web-part = wan ona pi sitelen ilo li pali ala lon ilo Gasho ni (ona li pali lon ilo lipu).
plugins-component-views = wan ona pi sitelen ilo li pali ala lon ilo Gasho ni (ona li pali lon ilo Gasho Canary).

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
plugins-view-starting = mi open…
plugins-view-old-daemon = ilo gasho-daemon lon ilo pali ni li sin ala. tan ni la ona li ken ala open e ilo sin ni. o sin e ilo gasho-daemon.
plugins-view-part-failed = mi ken ala open e ilo sin.
plugins-view-server-missing = ilo pali pi lipu ni li lon ala.
plugins-view-server-offline = { $server } li linja ala. tan ni la mi ken ala pana e lipu ni.
# { $why }: one of the two after it, plugins-state-off and the others like it, or what failed.
plugins-view-unusable = mi ken ala kepeken e { $plugin } lon { $server }. tan ni la mi ken ala pana e lipu ni ({ $why }).
plugins-view-why-old = nanpa ona li ken ala pana e lipu ni
plugins-view-why-not-there = ona li lon ala
plugins-view-too-many = lipu open pi ilo sin li mute ike. o len e lipu ante.
plugins-view-timed-out = ona li wile e tenpo mute ike. tan ni la mi pini e pali ona.
# What was done in a view, and is not told to its part. { $why }: one of the texts here, as a sentence.
plugins-view-offline = ilo pali li linja ala. ona li linja la sina ken awen pali.
plugins-view-still-loading = mi lukin e lipu ni. o awen lon tenpo lili, o luka sin.
plugins-view-not-sent-why = mi ken ala pana. { $why }
plugins-view-hub-lost-unsent = linja tawa ilo lawa Gasho li pakala. tan ni la mi ken ala pana.
plugins-view-server-lost = linja tawa ilo pali li pakala. tan ni la mi sona ala e pini.
plugins-view-server-lost-unsent = linja tawa ilo pali li pakala. tan ni la mi ken ala pana.
plugins-view-part-lost = ilo sin li pini e pali. tan ni la mi sona ala e pini.
plugins-view-part-lost-unsent = ilo sin li pini e pali. tan ni la mi ken ala pana.
plugins-view-no-terminal = ilo sitelen pi tenpo pali ni li open ala.
# Under a field of numbers.
plugins-number-between = o pana e nanpa { $min } – { $max }.
plugins-number-at-least = o pana e nanpa { $min } anu suli.
plugins-number-at-most = o pana e nanpa { $max } anu lili.
# The parts of a view.
plugins-view-board-keys = o tawa e ona kepeken nena palisa, o pana kepeken Enter. Esc la ona li tawa ma open.
plugins-view-menu = pali ken
plugins-view-details = sona mute
plugins-view-pick = o wile
plugins-view-choose = o wile e ijo
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = o weka e { $name }
plugins-view-lines-before = o lukin e linja sewi { $count }
plugins-view-lines-after = o lukin e linja anpa { $count }
plugins-view-bad-image = mi ken ala lukin e nasin ona
# The list to pick from, under a button of a view.
plugins-view-filter = o alasa
plugins-view-create = o pali e “{ $name }”
plugins-view-picker-loading = mi lukin…
plugins-view-picker-none = ijo ala li lon.
plugins-view-picker-more = ijo ante li lon. o awen sitelen e nimi.
plugins-view-picker-apply = o kepeken
# The sessions, worktrees and conversations in a view.
plugins-view-unknown-server = mi sona ala e ilo pali { $server }.
plugins-view-no-session = tenpo pali ni ({ $id }) li lon ala. ken la ona li pini. ken la ilo gasho-daemon lon ilo pali li linja ala.
plugins-view-no-worktree = poki worktree ni ({ $path }) li lon ala.
plugins-view-one-talk = lipu 1 li ken jo e toki 1 taso.
plugins-view-not-managed = ilo Gasho li open ala e tenpo pali ni. tan ni la mi pana ala e ona.
plugins-view-may-not-send = { $plugin } li ken ala pana e toki tawa tenpo pali (permissions lon gasho-plugin.json).
plugins-view-talk-unread = mi ken ala lukin e toki: { $why }
plugins-view-talk-waits = ona li wile e sina. o pana e sona lon lipu pi tenpo pali.
plugins-view-talk-works = pali…
# In place of what was to be opened: the plugin has none such.
plugins-no-page = lipu ni li lon ala.
plugins-no-panel = supa ni li lon ala.
plugins-no-settings = lipu pi nasin ilo li lon ala.
plugins-no-tile = supa tomo ni li lon ala.
plugins-no-view = lipu ni li lon ala.
plugins-not-on-server = ilo lawa Gasho li jo ala e ilo sin ni.
# At the top or the bottom of the screen. { $why }: what the plugin or the Gasho server says.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = mi ken ala tawa e “{ $session }” ({ $why }).
