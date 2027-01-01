# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho-Server
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count } Arbeitsserver
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } ist verfügbar
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Bereit zum Aktualisieren: { $names }
# …or does not.
together-summary-can-close = Bereit zum Aktualisieren: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] { $count } Update auf { $version } installieren?
   *[other] { $count } Updates auf { $version } installieren?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] { $count } Update installieren?
   *[other] { $count } Updates installieren?
}
together-ask-together = Alle werden gleichzeitig aktualisiert. Bis zum Abschluss (1–2 Minuten) kann Gasho nicht bedient werden. Sitzungen laufen weiter.
together-ask-back = Was nicht richtig startet, wird automatisch auf die vorherige Version zurückgesetzt.
# Only when this app is one of them.
together-ask-app-last = Zuletzt wird diese App neu gestartet. Bei nicht gesendeten Texten wird vorher nachgefragt.
# The last line of the dialog of one card's update.
together-ask-lock = Bis zum Abschluss kann Gasho nicht bedient werden.
together-ask-senju = gasho-senju auf „{ $name }“ auf { $version } aktualisieren?
together-ask-senju-does = Installiert { $version }, wechselt dann zu dieser Version und startet gasho-senju neu. Falls das fehlschlägt, wird nichts geändert.
together-ask-senju-meanwhile = Während des Neustarts (einige Sekunden) können Sitzungen dieses Senju nicht steuern.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } Prompt wartet auf das Senden. Der Wechsel erfolgt, nachdem er gesendet wurde. Wartet er nach 5 Minuten noch immer, wird das Update dieses Arbeitsservers abgebrochen.
   *[other] { $count } Prompts warten auf das Senden. Der Wechsel erfolgt, nachdem sie gesendet wurden. Wartet nach 5 Minuten noch immer einer, wird das Update dieses Arbeitsservers abgebrochen.
}
together-ask-requests = { $count ->
    [one] { $count } Berechtigungsanfrage ist offen. Nach dem Neustart kann sie nicht mehr in Gasho beantwortet werden. Bitte im Terminal oder in der offiziellen App antworten.
   *[other] { $count } Berechtigungsanfragen sind offen. Nach dem Neustart können sie nicht mehr in Gasho beantwortet werden. Bitte im Terminal oder in der offiziellen App antworten.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Änderungen auf GitHub ansehen
together-ask-run = Aktualisieren

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] { $count } Update wird installiert
   *[other] { $count } Updates werden installiert
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = { $name } wird aktualisiert
# …or does not.
together-lock-title-one-close = { $name } wird aktualisiert
together-lock-sub = Bis zum Abschluss kann Gasho nicht bedient werden. Sitzungen laufen weiter.
together-lock-leaving = Wird mit { $version } neu gestartet …
together-lock-failed = Einige konnten nicht auf { $version } aktualisiert werden
together-lock-failed-sub = { $count ->
    [one] { $count } hat noch die vorherige Version
   *[other] { $count } haben noch die vorherige Version
}
together-lock-ready = { $version } ist bereit
together-lock-ready-sub = Beim Neustart der App gehen nicht gesendete Texte verloren.
together-lock-ready-sub-files = Beim Neustart der App gehen nicht gesendete Texte und nicht gespeicherte Änderungen an Dateien verloren.
together-lock-done = Auf { $version } aktualisiert
together-lock-later = Später
together-lock-reopen = Neu starten
together-lock-close = Schließen

## A line of the panel: the step one update is at

together-step-starting = Update wird gestartet
together-step-install = Neue Version wird installiert
together-step-check = Startfähigkeit wird geprüft
together-step-check-hub = Start und Datenbankzugriff werden geprüft
together-step-wait = Warten, bis ausstehende Prompts gesendet sind
together-step-drain = Warten auf den Abschluss laufender Befehle
together-step-restart = Wechsel zur neuen Version und Neustart
together-step-restart-hub = Wechsel zur neuen Version und Neustart
together-step-trial = Neue Version wird erprobt
# A step this version of the app does not know.
together-step-other = In Bearbeitung
together-step-download = { $version } wird heruntergeladen ({ $percent }%)
together-step-checking = { $version } wird geprüft …
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Warten auf den Abschluss der anderen Updates
together-step-ready = { $version } ist bereit
together-step-leaving = Wird mit { $version } neu gestartet …
together-step-done = Aktualisiert

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Das Update auf { $version } ist fehlgeschlagen ({ $error }). Es wurde nichts geändert.
together-failed-plain = Das Update auf { $version } ist fehlgeschlagen. Es wurde nichts geändert.
together-rolled-back = { $from } ließ sich nicht starten, deshalb wurde automatisch { $to } wiederhergestellt.
together-timed-out = Das Update auf { $version } war nach 10 Minuten nicht fertig. Es wird nicht länger darauf gewartet.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Das Update auf { $version } konnte nicht gestartet werden. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } ist jetzt verfügbar. Bitte erneut aktualisieren.
together-not-answered = Es kam keine Antwort.
together-gone = Die Registrierung wurde aufgehoben, deshalb war das Update nicht möglich.

## A Senju's card

# In its 「…」.
together-senju-update = Auf { $version } aktualisieren
together-senju-cannot = Kann nicht in Gasho aktualisiert werden.
