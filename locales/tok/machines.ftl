# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = sina ken sin e ilo Gasho App
machines-can-update-both = sina ken sin e ilo Gasho App e ilo pali { $count }
machines-can-update = sina ken sin e ilo pali { $count }
machines-update-all = o sin e ale
machines-checking = mi alasa e nanpa sin
machines-all-latest = ale li sin
machines-updating = mi sin…
machines-restarting = mi open sin…
machines-coming = mi kama jo e ilo Daemon…

## The page of a machine

machines-not-reached = wawa en linja li pona la o open sin e ilo Daemon.
machines-restart = o open sin e ilo Daemon
machines-software = ilo insa
machines-screen = lawa pi sitelen ilo
machines-connection = linja en nanpa ilo
machines-edit = o ante
machines-unregister-title = sina wile ala wile e ni: ilo Gasho li jo ala e “{ $name }”?

## The devices that are no machine

machines-devices = ilo ante
machines-device-add = o kama jo e ilo
machines-devices-none = sina jo ala e ilo ante.
machines-device-add-title = o kama jo e ilo
machines-device-add-note = o open e ilo Gasho lon ilo ante, o pana e nimi ma pi ilo lawa e nimi len ni.
machines-device-address = nimi ma
machines-device-code = nimi len

## Updating (src/ui/trial/update_together.rs)

machines-update-to = sina wile ala wile sin tawa { $version }?
machines-update-one = sina wile ala wile sin e { $name } tawa { $version }?
machines-update-one-close = sina wile ala wile sin e { $name } tawa { $version }?
machines-update-lock = ona li pini ala la (1–2 min) sina ken ala kepeken e ilo Gasho.
machines-update-goes-on = tenpo pali li awen pali.
machines-update-app-last = pini la ilo Gasho App li open sin.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = ilo pali o sin Gasho App Daemon Senju jan ilo open nimi len
machines-shown-once-connected = mi linja tawa ilo lawa la ona li kama lon ni.
machines-none = ilo pali li lon ala
machines-count = ilo pali { $count }
machines-lost-relay = mi ken ala linja tawa ilo lawa
machines-offline = mi linja ala tawa ilo lawa
machines-db-failing = ilo lawa li ken ala sitelen lon poki sona
machines-does-not-check = ilo lawa ni li alasa ala e nanpa sin
machines-lost-note = ona li open sin. 2 min li pini, taso ona li linja ala. o lukin e lipu pali pi ilo pali.
machines-lost-relay-note = ona li open sin. 2 min li pini, taso ona li linja ala. o lukin e lipu pali lon ilo pi ilo lawa.
machines-db-failed = mi ken ala sitelen lon poki sona (hub.db) (tan { $elapsed } pini. pakala pini: { $ago }). sina ken awen lukin, li ken awen pali. taso ijo kama en toki kama en lipu pali pi tenpo ni li awen ala. ilo pi ilo lawa la o lukin e ni: ona li jo ala jo e ma, ona li ken ala ken sitelen lon hub.db.
machines-agy-needs-relay = sina sin e ilo lawa tawa { $version } la sina ken kepeken e ona
machines-update-relay-title = sina wile ala wile sin e ilo lawa tawa { $version }?
machines-revert-relay-title = sina wile ala wile kepeken sin e ilo lawa { $version }?
machines-restart-note = tenpo pali li pini ala. ilo li open sin la (10 s) sona pi ilo pali ni li kama ala.

machines-gassho-on = nasin luka li open
machines-gassho-turn-off = o lape
machines-gassho-switched-on = nasin luka li open. sitelen pilin 🙏 taso li lon toki pi jan ilo.
machines-gassho-switched-off = nasin luka li lape.
machines-gassho-not-saved = mi ken ala awen e nasin luka. { $error }
