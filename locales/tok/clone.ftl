# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = o open e tenpo pali sin
clone-launch-note = tenpo pali li open lon ilo pali. sina ken sitelen tan ilo Gasho.
# { $command }: claude --remote-control, in the font of code.
clone-launch-note-claude = { $command } li open lon ilo pali. sina ken sitelen tan ilo Gasho, li ken lawa tan ilo Anthropic.
clone-launch-no-server = ilo pali ala li ken open. ilo pali o linja, o ken pali e ilo sitelen pi tenpo pali (o lukin e ilo sitelen lon doctor pi ilo gasho-daemon).
# Over the field that picks one.
clone-launch-server = ilo pali
clone-launch-name = nimi (ken)
clone-launch-name-claude = nimi (ken. ona li lon ilo Anthropic)
# In the empty field of the name, as the two after it.
clone-launch-name-by-codex = ala la ilo Codex li pana e ona
clone-launch-name-by-message = ala la mi pana e ona tan toki nanpa 1
clone-launch-name-example = sama ni: alasa Bobert
clone-launch-agent = jan ilo
# { $name }: an account.
clone-launch-account-default = { $name } (nanpa wan)
# The last of the folders to pick from.
clone-launch-other-folder = o pana e poki ante…
clone-launch-folder-example = /home/rg/repos/… (nasin ale)
clone-launch-folders-note = ilo Claude Code li pilin pona tawa poki la ona en poki mama ona li lon kulupu. ilo Claude Code li pilin ala tawa poki la mi wile sona e ni: ona li pona ala pona.
clone-launch-folders-note-old = ilo Claude Code li pilin pona tawa poki la ona li lon kulupu. poki ante la o open e claude lon ilo sitelen, o pilin pona tawa ona.
clone-launch-start = o open
clone-launch-starting = mi open… (ken la 30 s)
# With a warning under it, and the next as its button.
clone-launch-started = ona li open.
clone-launch-open = o open e tenpo pali

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = sina wile pali e poki, wile clone la o sin e ilo gasho-daemon lon { $server } tawa 0.10.0 anu sin.
clone-launch-new-folder = poki sin
clone-launch-from-github = o clone tan ilo GitHub
clone-launch-new-folder-name = nimi pi poki sin lon poki ni
clone-launch-make = o pali
clone-launch-making = mi pali e ona…
clone-launch-made = mi pali e poki, li kepeken e ona
clone-launch-not-made = mi ken ala pali e poki.
clone-launch-repo = poki pali (owner/name anu URL lon ilo GitHub)
clone-launch-repo-example = sama ni: owner/repo
clone-launch-clone-name = nimi poki (ken. ala la nimi pi poki pali)
clone-launch-clone-name-empty = o pana e nimi pi poki clone.
# { $command }: gh repo clone, in the font of code.
clone-launch-clone-note = GitHub CLI lon { $server } li pali e { $command }. o kama insa kepeken gh. poki pali li suli la ona li wile e tenpo.
clone-launch-clone = o clone
clone-launch-cloning = mi clone…
clone-launch-cloned = mi clone e { $repo }
clone-launch-pick-made = o kepeken e poki ni

## Claude Code's question whether to trust the folder

clone-trust-title = ilo Claude Code li pilin pona ala tawa poki ni
clone-trust-note = sina pilin pona tawa poki la ilo Claude Code li ken lukin li ken sitelen lon lipu ona, li ken pali e nimi lawa. nasin lon poki li kama pali (ken en hooks lon .claude/settings.json). sina pali e poki anu sona pona e ona la o pilin pona. ilo Claude Code li awen e pilin ni, li wile sona ala lon tenpo kama.
clone-trust-warnings = toki tan ilo Claude Code
clone-trust-mcp = ilo MCP li lon .mcp.json pi poki ni la ilo Gasho li open ala e ona (nasin li lape, tenpo pali li open).
clone-trust-start = o pilin pona, o open

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = o pana e nimi poki.
clone-folder-name-spaces = ala li ken ala lon open nimi, li ken ala lon pini nimi.
clone-folder-name-reserved = nimi ni li ken ala.
clone-folder-name-slash = nimi poki li ken ala jo e /.
clone-folder-name-control = nimi poki li ken ala jo e linja sin e sitelen len.
clone-folder-name-dash = nimi li ken ala open kepeken “-”.
clone-folder-name-long = nimi poki li suli ike.
clone-repo-empty = o pana e poki pali.
clone-repo-long = nimi pi poki pali li suli ike.
clone-repo-form = poki pali o “owner/name” anu URL lon ilo GitHub.
clone-parent-empty = o pana e poki mama.
clone-parent-not-absolute = o pana e nasin ale pi poki mama.

## The clone dialog: its box, and the steps under its list

clone-search-repo = poki pali (owner/name anu URL)
clone-search-place = o alasa e poki, anu o pana e nasin kepeken /
clone-search-name = nimi poki
clone-step-repo = poki pali
clone-step-place = ma
clone-step-name = nimi
clone-step-clone = clone
# In place of the box once the clone has started, as the three after it and clone-failed.
clone-status-cloning = mi clone…
clone-status-registering = mi kama jo e ona…
clone-status-done = ale li pini
clone-status-not-registered = mi ken ala kama jo e ona

## Its list where no working server can clone

clone-no-server = ilo pali ala li ken clone
clone-no-server-note = ilo pali o linja, ilo gasho-daemon ona o 0.10.0 anu sin.
# The heading over the working servers.
clone-servers = ilo pali
clone-server-old = ilo gasho-daemon li 0.10.0 ala, li sin ala

## Its list of the repositories

clone-repos-mine = poki pali sina lon ilo GitHub
clone-repos-loading = mi lukin
clone-repos-matching = poki pali sama
clone-repos-no-match = poki pali ala li sama. sina pana e owner/name anu URL la mi ken clone e ona.
clone-repos-failed = mi ken ala kama jo e kulupu
clone-repos-failed-hint = sina pana e owner/name anu URL la mi ken clone e ona.
# Under the repository typed.
clone-repo-typed = mi clone e ni sama sitelen sina

## Its list of the folders to clone into

clone-place-typed = poki tan sitelen sina
# Under a folder: why it is offered.
clone-place-repos = poki ni li jo e poki pali { $count }
clone-place-holder = poki ni li jo e poki pi pilin pona { $count }
clone-place-trusted = ilo Claude Code li pilin pona tawa poki ni
clone-place-no-match = poki ala li sama. sina pana e nasin kepeken / la mi ken clone tawa ona.
# At the right of a working server's name.
clone-place-server-offline = linja ala. tan ni la mi ken ala clone lon tenpo ni
clone-place-server-old = ilo gasho-daemon li 0.10.0 ala, li sin ala. tan ni la mi ken ala clone lon tenpo ni

## Its folder's name

clone-name-at = ma clone
clone-name-does = mi clone e { $repo } tawa { $server }
clone-name-taken = poki ni li lon. o pana e nimi ante.
clone-name-server-offline = { $server } la mi ken ala clone lon tenpo ni (linja ala). o wile e ma ante.
clone-name-server-old = { $server } la mi ken ala clone lon tenpo ni (ilo gasho-daemon li 0.10.0 ala, li sin ala). o wile e ma ante.

## The clone as it goes, and how it ended

# The stage after gh repo clone.
clone-stage-register = o kama jo, o lon poka
clone-stage-wait = poki pali li suli la ken la ona li wile e 10 min. ona li pini ala la sina ken ala len e lipu ni.
clone-done-start = o open e tenpo pali lon ni
# Also before a colon and why.
clone-failed = mi ken ala clone
# In place of why, as clone-not-registered-unknown.
clone-failed-unknown = mi ken ala clone.
clone-failed-again = o wile e poki pali ante
clone-not-registered = mi clone, taso mi ken ala kama jo e ona
clone-not-registered-unknown = mi sona ala e tan.
clone-not-registered-again = o kama jo sin

## The clone whose end is not known: the connection was lost

clone-lost-cloning = mi sona ala e ni: clone li pini ala pini
clone-lost-cloning-hub = mi clone la linja tawa ilo lawa Gasho li pakala. ken la clone li awen pali lon ilo pali.
clone-lost-cloning-server = mi clone la linja pi ilo pali en ilo lawa Gasho li pakala. ken la clone li awen pali lon ilo pali.
# { $register } here and below is app-register-folder-in-panel or app-register-folder-in-menu, a sentence.
clone-lost-cloning-hint = clone li pini la poki ni li lon. { $register }
clone-lost-cloning-server-hint = clone li pini la poki ni li lon. ilo pali li linja la { $register }
clone-lost-registering = mi clone, taso mi sona ala e ni: mi kama jo ala kama jo e ona
clone-lost-registering-hub = mi kama jo la linja tawa ilo lawa Gasho li pakala.
clone-lost-registering-server = mi kama jo la linja pi ilo pali en ilo lawa Gasho li pakala.
clone-lost-registering-hint = ona li lon ala poka la { $register }
clone-lost-registering-server-hint = ona li lon ala poka la ilo pali o linja. ni li pini la { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = mi pali e poki: { $path }
clone-left-folder-not-made = mi ken ala pali e poki: { $why }
clone-left-cloned = mi clone: { $path }
clone-left-not-cloned = mi ken ala clone: { $why }
clone-left-needs-trust = ilo Claude Code li wile sona e ni: sina pilin pona ala pilin pona tawa poki. o open sin, o pana e sona.

## The panel that adds a repository, beside the worktrees' title

clone-add = o kama jo e poki pali
clone-add-search = o alasa e poki pali, anu o pana e nasin kepeken /
clone-add-from-github = o clone tan ilo GitHub…
clone-add-offered = poki pali ken
clone-add-typed = poki tan sitelen sina
# Over the repositories added that cannot be read, each with why and the next as its button.
clone-add-unreadable = mi ken ala lukin e poki pali ni
clone-add-unregister = o jo ala
# Beside a repository added just now, with the next as its button.
clone-add-done = mi kama jo e ona
clone-add-start = o open e tenpo pali
# Beside a repository added before.
clone-add-registered = mi jo e ona
# In place of why.
clone-add-failed = mi ken ala kama jo e ona.
# At the top of the window: the repository { $name } was not added, for { $why }, a sentence.
clone-add-refused = kama jo { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = ilo pali li lon ala.
clone-add-none-connected = ilo pali ala li linja.
clone-add-server-offline = { $server } li linja ala. ona li linja la sina ken kama jo e poki pali.
clone-add-server-old = ilo gasho-daemon lon { $server } li sin ala. tan ni la mi ken ala kama jo e poki pali. o sin e ilo gasho-daemon.
clone-add-offers-old = ilo gasho-daemon lon { $server } li sin ala. tan ni la mi ken ala pana e poki pali ken. o sin e ilo gasho-daemon.
clone-add-no-match =
    poki pali ala li sama.
    sina pana e nasin kepeken / la mi ken kama jo e poki ante.
clone-add-none-trusted =
    ilo Claude Code li pilin pona tawa poki, taso poki pali git li lon ala ona.
    sina pana e nasin kepeken / la mi ken kama jo e poki ante.
clone-add-all-registered =
    mi jo e poki pali ale.
    sina pana e nasin kepeken / la mi ken kama jo e poki ante.

## The sidebar's list while it is empty

clone-add-none-yet = poki pali li lon ala.
clone-add-none-shown = poki pali ala li ken lukin.
