# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = lipu
files-new = lipu sin
files-new-tip = o pali e lipu sin lon poki ni
files-edit = o ante
files-edit-tip = o ante e lipu ni
files-edit-read-only = sina ken ala sitelen lon lipu ni (lukin taso)
# Discards the unsaved edits, once asked.
files-stop-editing = o ante ala
files-save-tip = o awen (Ctrl+S · ⌘S)

## A new file

files-new-name = nimi pi lipu sin (ona li kama lon poki ni)
files-create = o pali
files-creating = mi pali e ona…
files-not-created = mi ken ala pali e ona.
# Under the name, while it cannot be a file’s.
files-name-missing = o pana e nimi lipu.
files-name-spaces = ala li ken ala lon open nimi, li ken ala lon pini nimi.
files-name-not-allowed = nimi ni li ken ala.
files-name-slash = nimi li ken ala jo e /. sina wile pali lon poki ante la o open e poki ona, o pali lon ona.
files-name-control = nimi lipu li ken ala jo e linja sin e sitelen len.
files-name-long = nimi lipu li suli ike.

## The files of a folder

files-empty-folder = poki ni li jo e ala.
files-truncated = mi lukin e lipu { $count } kepeken nasin nimi.
# { $time }: a time of day.
files-read-at = mi lukin lon { $time }
# At the right of a file’s name, why it cannot be opened.
files-outside = lon poki ante
files-outside-tip = linja li tawa poki ante la mi ken ala open e ona.
files-broken-link = linja li pakala
files-cannot-open = mi ken ala open
# At the right of a file’s name: it is being edited.
files-unsaved = awen ala

## A file

# { $time }: how long ago, such as 5 minutes ago.
files-changed = ante { $time }
files-lines = linja { $count }
files-crlf = lipu ni la pini linja li CRLF. mi awen e lipu la ona li awen CRLF.
files-read-only = lukin taso
files-unsaved-changes = ante li awen ala
# { $time }: a time of day.
files-saved = mi awen e ona ({ $time })
# Two buttons side by side: the file as it is to look, and as it is written.
files-view = lukin
files-source = sitelen
files-wrap = o tu e linja
files-wrap-tip = linja li suli la o tu e ona
files-too-large = lipu li suli ike. tan ni la mi lukin ala e ona ({ $size }). lipu sitelen li ken 1MB, sitelen li ken 5MB.
files-not-text = ni li lipu sitelen ala (anu nasin sitelen ona li UTF-8 ala). tan ni la mi lukin ala e ona.
files-empty-file = lipu ni li jo e ala.
files-encoding-auto = ilo li sona
files-view-only = lukin taso
files-view-only-tip = lipu li pona lon nasin UTF-8 la sina ken ante e ona, li ken awen e ona
files-crlf-view-only = pini linja pi lipu ni li CRLF.
files-loading = mi lukin…
files-line-too-long = linja wan li suli mute. tan ni la mi pana ala e ona. nasin sitelen li ike la o ante e ona lon poki sewi.
files-not-text-in-encoding = mi ken ala lukin e lipu ni kepeken nasin sitelen. tan ni la mi pana ala e ona. o ante e nasin sitelen lon poki sewi. ken la ona li pona.

## Saving a file

files-not-saved = mi ken ala awen e ona.
# The connection was lost while a file was being created or saved.
files-conflict = sina open ante la ijo ante li ante e lipu ni (ken la ilo Claude). sina awen e lipu sina la ante ona li weka.
# The same, as it is said after it was not saved for that.
files-conflict-refused = mi awen ala e lipu. sina open ante la ijo ante li ante e lipu ni (ken la ilo Claude). sina awen e lipu sina la ante ona li weka.
files-overwrite = o awen, o weka e ante ona
files-discard-and-reload = o weka e ante sina, o lukin sin
# Questions, which OK and Cancel answer.
files-discard-and-reload-question = sina wile ala wile weka e ante sina, li lukin sin e lipu?
files-discard-question = ante sina li awen ala. sina wile ala wile weka e ona, li pini e ni?
# What Chromium asks before a page with something unsaved is left.
files-leave-title = sina wile ala wile tawa lipu ante?
files-leave-detail = ken la ante sina li awen ala.
files-leave = o tawa
# Whether it is shown as text, and whether its lines wrap.
files-view-not-kept = mi ken ala awen e nasin lukin lipu. { $error }

## A picture

files-image-loading = mi lukin e sitelen…
# { $type }: such as image/heic.
files-image-format = mi ken ala lukin e nasin sitelen ni ({ $type }).
files-image-unreadable = mi ken ala lukin e sona sitelen.
files-image-not-decoded = mi ken ala open e sitelen. { $error }
files-image-not-read = ni li sitelen ala. tan ni la mi lukin ala e ona.
files-image-too-large = sitelen li suli ike. tan ni la mi lukin ala e ona ({ $size }). sitelen li ken 5MB taso.
files-image-previous = sitelen pini (←)
files-image-next = sitelen kama (→)
# On a percentage, such as 50%.
files-image-scale = suli
files-image-fit = o lukin e ale
files-image-fit-tip = o ante e suli: sitelen ale li ken lon insa

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = o tawa tenpo pali
files-panel-width-not-kept = mi ken ala awen e suli pi supa ni. { $error }
# { $name }: a working server.
files-session-not-found = tenpo pali ni li lon ala. ken la ona li pini. ken la ilo gasho-daemon lon { $name } li linja ala.
files-session-not-found-unnamed = tenpo pali ni li lon ala. ken la ona li pini. ken la ilo gasho-daemon lon ilo pali ni li linja ala.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = ilo sitelen
files-terminal-end = o pini e ilo sitelen
files-terminal-opening = mi open…
files-terminal-reopen = o open sin
files-terminal-reconnecting = mi linja sin tawa ilo lawa Gasho…
files-terminal-exited = ilo sitelen li pini.
# { $code }: a number, such as 130.
files-terminal-exited-code = ilo sitelen li pini (nanpa pini: { $code }).
files-terminal-exited-error = ilo sitelen li pini: { $error }
files-terminal-not-opened = mi ken ala open e ilo sitelen.
# Why it cannot be opened. { $plugin }: the name of a plugin.
files-terminal-hub-old = ilo gasho-hub ni li ken ala open e ilo sitelen. o sin e ilo gasho-hub.
files-terminal-not-permitted = { $plugin } li ken ala open e ilo sitelen (permissions lon gasho-plugin.json).
files-terminal-server-unknown = mi sona ala e ilo pali ni.
files-terminal-daemon-old = ilo gasho-daemon lon ilo pali ni li sin ala. tan ni la mi ken ala open e ilo sitelen. o sin e ilo gasho-daemon.
files-terminal-no-session = ilo pali li jo ala e tenpo pali ni.
