# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho-server
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } werkserver
   *[other] { $count } werkservers
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } is beschikbaar
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Bij te werken: { $names }
# …or does not.
together-summary-can-close = Bij te werken: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] { $count } onderdeel bijwerken naar { $version }?
   *[other] { $count } onderdelen bijwerken naar { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] { $count } onderdeel bijwerken?
   *[other] { $count } onderdelen bijwerken?
}
together-ask-together = Alles wordt tegelijk bijgewerkt. Tot het klaar is (1–2 minuten), kun je Gasho niet gebruiken. Sessies blijven draaien.
together-ask-back = Wat niet goed start, wordt automatisch teruggezet naar de vorige versie.
# Only when this app is one of them.
together-ask-app-last = Als laatste wordt deze app opnieuw gestart. Als je niet-verstuurde tekst hebt, krijg je eerst een vraag.
# The last line of the dialog of one card's update.
together-ask-lock = Tot het klaar is, kun je Gasho niet gebruiken.
together-ask-senju = gasho-senju op “{ $name }” bijwerken naar { $version }?
together-ask-senju-does = Installeert { $version }, schakelt dan over en start gasho-senju opnieuw. Als dat niet lukt, verandert er niets.
together-ask-senju-meanwhile = Tijdens het herstarten (een paar seconden) kunnen sessies deze Senju niet bedienen.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] Er wacht { $count } prompt om verstuurd te worden. Pas daarna wordt overgeschakeld. Als de prompt na 5 minuten nog steeds wacht, wordt de update van deze werkserver geannuleerd.
   *[other] Er wachten { $count } prompts om verstuurd te worden. Pas daarna wordt overgeschakeld. Als er na 5 minuten nog steeds prompts wachten, wordt de update van deze werkserver geannuleerd.
}
together-ask-requests = { $count ->
    [one] Er wacht { $count } toestemmingsverzoek. Na het herstarten kun je het niet meer vanuit Gasho beantwoorden, dus doe dat in de terminal of de officiële app.
   *[other] Er wachten { $count } toestemmingsverzoeken. Na het herstarten kun je ze niet meer vanuit Gasho beantwoorden, dus doe dat in de terminal of de officiële app.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Wijzigingen bekijken op GitHub
together-ask-run = Bijwerken

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] { $count } onderdeel wordt bijgewerkt
   *[other] { $count } onderdelen worden bijgewerkt
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = { $name } bijwerken…
# …or does not.
together-lock-title-one-close = { $name } bijwerken…
together-lock-sub = Tot het klaar is, kun je Gasho niet gebruiken. Sessies blijven draaien.
together-lock-leaving = Opnieuw starten met { $version }…
together-lock-failed = Niet alles kon worden bijgewerkt naar { $version }
together-lock-failed-sub = { $count ->
    [one] { $count } staat nog op de vorige versie
   *[other] { $count } staan nog op de vorige versie
}
together-lock-ready = { $version } staat klaar
together-lock-ready-sub = Als je de app opnieuw start, gaat niet-verstuurde tekst verloren.
together-lock-ready-sub-files = Als je de app opnieuw start, gaan niet-verstuurde tekst en niet-opgeslagen wijzigingen in bestanden verloren.
together-lock-done = Bijgewerkt naar { $version }
together-lock-later = Later
together-lock-reopen = Opnieuw starten
together-lock-close = Sluiten

## A line of the panel: the step one update is at

together-step-starting = De update wordt gestart
together-step-install = De nieuwe versie wordt geïnstalleerd
together-step-check = Controleren of de nieuwe versie kan starten
together-step-check-hub = Controleren of de nieuwe versie kan starten en de database kan openen
together-step-wait = Wachten tot de prompts in de wachtrij zijn verstuurd
together-step-drain = Wachten tot lopende opdrachten klaar zijn
together-step-restart = Overschakelen en opnieuw starten
together-step-restart-hub = Overschakelen en opnieuw starten
together-step-trial = De nieuwe versie wordt getest
# A step this version of the app does not know.
together-step-other = Bezig
together-step-download = { $version } downloaden ({ $percent }%)
together-step-checking = { $version } controleren…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Wachten tot de andere updates klaar zijn
together-step-ready = { $version } staat klaar
together-step-leaving = Opnieuw starten met { $version }…
together-step-done = Bijgewerkt

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Bijwerken naar { $version } is niet gelukt ({ $error }). Er is niets gewijzigd.
together-failed-plain = Bijwerken naar { $version } is niet gelukt. Er is niets gewijzigd.
together-rolled-back = { $from } startte niet, dus { $to } is automatisch teruggezet.
together-timed-out = De update naar { $version } was na 10 minuten nog niet klaar, dus er wordt niet langer op gewacht.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Kon de update naar { $version } niet starten. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } is nu beschikbaar. Werk opnieuw bij.
together-not-answered = Er kwam geen antwoord.
together-gone = Bijwerken is niet gelukt, omdat de registratie is ingetrokken.

## A Senju's card

# In its 「…」.
together-senju-update = Bijwerken naar { $version }
together-senju-cannot = Bijwerken vanuit Gasho is niet mogelijk.
