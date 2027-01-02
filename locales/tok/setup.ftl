# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = o open
setup-method = nasin open
setup-method-note = tenpo ale la sina ken open e ilo pali.
setup-quick = open lili
setup-quick-note-mac = mi pana e ilo Gasho lon ilo Mac ni.
setup-quick-note-pc = mi pana e ilo Gasho lon ilo PC ni.
setup-servers = open pi ilo pali
setup-servers-note = mi linja tawa ilo pali sina kepeken SSH, li pana e ilo Gasho lon ona.
setup-have-server = sina jo ala jo e ilo lawa Gasho?
setup-daemon-stopped = ilo Daemon li pali ala
setup-daemon-not-ready = mi ken ala open e ilo Daemon.
setup-back = o tawa monsi tawa open

## The machines

setup-step-machines = ilo pali
setup-step-software = ilo poka
setup-machines-title = ilo pali pi jan ilo
setup-machines-note = o kama jo e ilo pali kepeken SSH. jan ilo li pali lon ona.
setup-machines-none = mi lukin ala e ilo pali pi linja pini.
setup-machine-add = o kama jo e ilo pali
setup-os-unknown = mi sona ala e OS
setup-connecting = mi linja…
setup-ssh-unreachable = mi ken ala linja tawa { $host }. o lukin e nimi ma ona. ilo SSH ona li pali ala pali?
setup-next = o tawa sinpin

## Adding a machine

setup-add-title = o kama jo e ilo pali
setup-add-name = nimi lukin
setup-add-host = nimi ma
setup-add-more = nasin ante
setup-add-port = lupa (ken)
setup-add = o kama jo
setup-add-required = o pana e nimi lukin e nimi ma.
setup-port-invalid = o pana e nanpa lupa. ona li ken 1 – 65535.
setup-add-already = sina jo e { $host }.

## Editing how a machine is connected to

setup-edit = o ante e linja
setup-edit-user = nimi jan
setup-edit-address = nimi ma pi ilo pali
setup-edit-port = lupa
setup-edit-rejoins = sina awen e ante la mi linja sin kepeken ona.
setup-edit-required = o pana e nimi jan e nimi ma pi ilo pali.
setup-edit-listed = { $host } li lon kulupu.

## Connecting to a machine

setup-connect-title = o linja tawa ilo pali
setup-ssh-going = mi linja kepeken SSH…
setup-trust = tenpo pini la sina linja ala tawa ilo pali ni. o lukin e sitelen luka ona. sina wile ala wile awen linja?
setup-trust-yes = o linja
setup-trust-no = ala
setup-checking = mi lukin…
setup-print-write = o pana e sitelen luka
setup-print-label = sitelen luka tan ilo pali
setup-print-match = o lukin, o linja
setup-print-required = o pana e sitelen luka.
setup-print-differs = sitelen luka li sama ala.
setup-password = nimi len
setup-connect = o linja
setup-password-required = o pana e nimi len.
setup-password-wrong = nimi len li pona ala. o pana sin e ona.
setup-refused = mi ken ala linja kepeken nimi SSH. ilo pali li ken ala e nimi len.
setup-refused-mac = ilo Mac ni li jo e nimi pi len ala. o pana e ona tawa ilo pali, o linja sin.
setup-refused-pc = ilo PC ni li jo e nimi pi len ala. o pana e ona tawa ilo pali, o linja sin.

## What is to be installed, before it is

setup-confirm-title = o lukin e ilo kama
setup-confirm-daemon = ilo pali tawa ilo Daemon
setup-confirm-daemon-note = ilo Daemon li awen pali. tan ona la ilo Gasho li ken lawa e jan ilo.
setup-confirm-windows = ilo Daemon li ken ala lon ilo Windows kepeken SSH.
setup-relay = ilo lawa
setup-relay-note = ilo Gasho li wile e ilo lawa. ilo pali ale li linja tawa ona.
setup-relay-windows = ilo Windows la sina o pana e ilo lawa kepeken luka sina. o open e lipu ni lon ilo ni. ilo ante li wile linja tawa ona la o ken e lupa TCP 7742 lon ilo awen Windows pi ilo ni.
setup-relay-windows-off = ilo lawa li pali ala lon { $machine }. o open e lipu kama lon ilo ni. ni la o alasa sin.
setup-relay-best = pona
setup-relay-find = o alasa e ilo pali
setup-relay-none = mi lukin ala e ilo pali.
setup-install = o kama jo
setup-terminal-run = { $machine } la o pali e nimi lawa ni lon ilo sitelen.

## The agents, Git and the GitHub CLI

setup-software-title = o kama jo e ilo poka
setup-software-none = sina wile jo e ilo Claude Code anu ilo Codex anu ilo Antigravity anu ilo Qwen Code.
setup-install-all = o kama jo lon ale
setup-login = o kama insa
setup-git-set = o pana e nimi
setup-choose-machine = o wile e ilo pali tawa { $product }
setup-do-install = o kama jo lon { $machine }
setup-do-login = o kama insa lon { $machine }
setup-do-git = o pana e nimi lon { $machine }
setup-waiting = awen
setup-installing = mi kama jo…
setup-failed = pakala
setup-logged-in = lon insa
setup-git-done = nimi li lon
setup-optional = ken
setup-left = ilo pali { $count } li awen
setup-installing-on = mi kama jo lon { $machines }…
setup-core-installing = mi kama jo e ilo lawa e ilo Daemon…
setup-not-installed = mi ken ala kama jo e { $product } lon { $machine }.
setup-relay-unreachable = mi ken ala linja tawa { $host }. o lukin e nimi ma ona. ilo lawa li pali ala pali?
setup-relay-shut-out = ilo lawa lon { $host } li ken ala e linja tan ilo Tailscale. o pana e GASHO_ALLOW_NETS=lan,tailscale lon lipu ~/.config/gasho/hub.env pi ilo ni. o open sin e ilo gasho-hub.
setup-relay-another = { $server } li ilo lawa ante. sina wile ala e ona. o lukin e nimi ma ona.
setup-daemon-left = mi ken ala weka e nimi pi ilo Daemon lon { $machine }. o pini e pali pi ilo Daemon lon ilo sitelen ona.
setup-open = o open e ilo Gasho
setup-quick-title-mac = ilo Gasho lon ilo Mac ni
setup-quick-title-pc = ilo Gasho lon ilo PC ni
setup-quick-installing-mac = mi kama jo lon ilo Mac ni…
setup-quick-installing-pc = mi kama jo lon ilo PC ni…
setup-quick-agent = o kama jo e jan ilo
setup-quick-failed = mi ken ala kama jo e ijo { $count }

## The terms agreed to before a product is installed

setup-terms-title = o kama jo e { $product }
setup-terms-note = lipu lawa ni li pona tawa sina la o kama jo.
setup-terms-on = ilo pali: { $machines }
setup-terms-use = lipu lawa kepeken
setup-terms-commercial = lipu lawa esun
setup-terms-consumer = lipu lawa jan
setup-terms-open = o open e { $terms } ({ $maker })
setup-agree = lipu li pona, o kama jo

## Logging in, and Git

setup-login-title = { $machine } la o kama insa lon { $product }
setup-quick-login = o kama insa lon { $product }
setup-login-next = tenpo kama la o kama insa lon { $machines }.
setup-git-title = o pana e nimi tawa ilo Git
setup-git-note = nimi ni en nimi pi lipu toki ni li lon ante awen sina.
setup-git-on = ilo pali: { $machines }
setup-git-name = nimi sina
setup-git-email = nimi pi lipu toki
setup-git-required = o pana e nimi sina e nimi pi lipu toki.
setup-git-email-invalid = nimi pi lipu toki li pona ala. o lukin sin e ona.

## The server the person has already

setup-hub-title = o linja tawa ilo lawa
setup-hub-address = nimi ma pi ilo lawa
setup-hub-required = o pana e nimi ma pi ilo lawa.
setup-hub-invalid = nimi ma li pona ala. o lukin sin e ona.
