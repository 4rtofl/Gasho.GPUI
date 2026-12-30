# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 h
usage-week = Woche
usage-model-week = Woche ({ $model })
usage-limit = Limit
usage-span-minutes = { $count } min
usage-span-hours = { $count } h
usage-span-days = { $count ->
    [one] { $count } Tag
   *[other] { $count } Tage
}

## The limits' names where there is room

usage-five-hour-limit = 5-Stunden-Limit
usage-week-limit = Wochenlimit
usage-week-limit-all = Wochenlimit (alle Modelle)
usage-week-limit-of = Wochenlimit ({ $name })
usage-five-hour-limit-of = 5-Stunden-Limit ({ $name })
usage-plan-limit = Nutzungslimit
usage-span-limit = Limit ({ $span })
usage-span-limit-of = Limit ({ $span }, { $name })

## When a limit starts again

usage-reset-done = Zurückgesetzt
usage-reset-at = Wird um { $time } zurückgesetzt
usage-reset-on = Wird am { $weekday }, { $date } um { $time } zurückgesetzt
usage-reset-in = in { $time }
usage-reset-until = bis { $time }
usage-week-day = Jetzt: Tag { $day } von 7

## The footer

usage-reconnecting = Verbindet neu …
usage-connected-tip = Mit dem Gasho-Server verbunden
usage-reconnecting-tip = Verbindung zum Gasho-Server wird wiederhergestellt
usage-context = Kontext
usage-machine-memory = RAM { $machine }
usage-memory-unsupported = Nicht unterstützt

## The details the footer opens on

usage-memory-of = Arbeitsspeicher von { $machine }
usage-context-tokens = { $used } / { $size } Tokens
usage-from-reply = Stand der letzten Antwort ({ $when })
usage-from-claude = Von Claude.ai gelesen ({ $when })
usage-from-agy = Aus agy usage gelesen ({ $when })
usage-from-codex = Von Codex erhalten ({ $when })
usage-from-codex-plan = Von Codex erhalten, { $plan }-Abo ({ $when })
usage-offline = Der Arbeitsserver ist offline. Angezeigt werden die zuletzt erhaltenen Werte.
usage-reading = Nutzungslimits werden gelesen …
usage-reading-models = Wochenlimits der einzelnen Modelle werden gelesen …
usage-none-yet = Mit einem Claude.ai-Abo erscheinen die Nutzungslimits nach der ersten Antwort.
usage-no-plan = Claude Code auf diesem Arbeitsserver nutzt kein Claude.ai-Abo, daher gibt es keine Nutzungslimits.
usage-models-by-login = Mit der Anmeldung von Claude Code auf diesem Arbeitsserver können die Wochenlimits der einzelnen Modelle nicht gelesen werden.
usage-models-outdated = gasho-daemon auf diesem Arbeitsserver ist zu alt, um die Wochenlimits der einzelnen Modelle zu lesen.
usage-models-not-shown = { $problem } Die Wochenlimits der einzelnen Modelle können nicht angezeigt werden.
usage-read-again = Neu laden

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = In die Datenbank (hub.db) kann schon { $since } lang nicht geschrieben werden (letzter Fehler: { $last }). Die Seiten werden weiter aktualisiert und bleiben bedienbar, aber Ereignisse, Benachrichtigungen und Aktionen werden währenddessen nicht aufgezeichnet. Bitte auf dem Rechner des Gasho-Servers prüfen, ob genug Speicherplatz frei ist und hub.db beschreibbar ist. { $error }
