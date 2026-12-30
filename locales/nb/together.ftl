# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho-server
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } arbeidsserver
   *[other] { $count } arbeidsservere
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } er tilgjengelig
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Kan oppdateres: { $names }
# …or does not.
together-summary-can-close = Kan oppdateres: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] Vil du oppdatere { $count } element til { $version }?
   *[other] Vil du oppdatere { $count } elementer til { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] Vil du oppdatere { $count } element?
   *[other] Vil du oppdatere { $count } elementer?
}
together-ask-together = Alt oppdateres samtidig. Du kan ikke bruke Gasho før det er ferdig (1–2 minutter). Øktene fortsetter å kjøre.
together-ask-back = Det som ikke starter som det skal, går automatisk tilbake til den forrige versjonen.
# Only when this app is one of them.
together-ask-app-last = Til slutt åpnes denne appen på nytt. Hvis du har tekst du ikke har sendt, blir du spurt først.
# The last line of the dialog of one card's update.
together-ask-lock = Du kan ikke bruke Gasho før det er ferdig.
together-ask-senju = Vil du oppdatere gasho-senju på «{ $name }» til { $version }?
together-ask-senju-does = Installerer { $version }, bytter til den og starter gasho-senju på nytt. Hvis det ikke går, endres ingenting.
together-ask-senju-meanwhile = Under omstarten (noen sekunder) kan ikke øktene styre denne Senju-en.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } prompt venter på å bli sendt. Byttet skjer når den er sendt. Hvis den fortsatt venter etter 5 minutter, avbrytes oppdateringen av denne arbeidsserveren.
   *[other] { $count } prompter venter på å bli sendt. Byttet skjer når de er sendt. Hvis noen fortsatt venter etter 5 minutter, avbrytes oppdateringen av denne arbeidsserveren.
}
together-ask-requests = { $count ->
    [one] { $count } forespørsel om tillatelse venter. Etter omstarten kan du ikke svare på den fra Gasho, så svar på den i terminalen eller den offisielle appen.
   *[other] { $count } forespørsler om tillatelse venter. Etter omstarten kan du ikke svare på dem fra Gasho, så svar på dem i terminalen eller den offisielle appen.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Se endringene på GitHub
together-ask-run = Oppdater

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] Oppdaterer { $count } element
   *[other] Oppdaterer { $count } elementer
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Oppdaterer { $name }
# …or does not.
together-lock-title-one-close = Oppdaterer { $name }
together-lock-sub = Du kan ikke bruke Gasho før det er ferdig. Øktene fortsetter å kjøre.
together-lock-leaving = Åpner på nytt med { $version } …
together-lock-failed = Noen kunne ikke oppdateres til { $version }
together-lock-failed-sub = { $count } har fortsatt den forrige versjonen
together-lock-ready = { $version } er klar
together-lock-ready-sub = Hvis du åpner appen på nytt, mister du tekst du ikke har sendt.
together-lock-ready-sub-files = Hvis du åpner appen på nytt, mister du tekst du ikke har sendt, og filendringer du ikke har lagret.
together-lock-done = Oppdatert til { $version }
together-lock-later = Senere
together-lock-reopen = Åpne på nytt
together-lock-close = Lukk

## A line of the panel: the step one update is at

together-step-starting = Starter oppdateringen
together-step-install = Installerer den nye versjonen
together-step-check = Sjekker at den kan starte
together-step-check-hub = Sjekker at den kan starte og åpne databasen
together-step-wait = Venter på at prompter i kø skal bli sendt
together-step-drain = Venter på at pågående kommandoer skal bli ferdige
together-step-restart = Bytter og starter på nytt
together-step-restart-hub = Bytter og starter på nytt
together-step-trial = Prøver ut den nye versjonen
# A step this version of the app does not know.
together-step-other = Pågår
together-step-download = Laster ned { $version } ({ $percent }{ "\u00A0" }%)
together-step-checking = Sjekker { $version } …
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Venter på at de andre oppdateringene skal bli ferdige
together-step-ready = { $version } er klar
together-step-leaving = Åpner på nytt med { $version } …
together-step-done = Oppdatert

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Kunne ikke oppdatere til { $version } ({ $error }). Ingenting ble endret.
together-failed-plain = Kunne ikke oppdatere til { $version }. Ingenting ble endret.
together-rolled-back = { $from } startet ikke, så { $to } ble hentet tilbake automatisk.
together-timed-out = Oppdateringen til { $version } var ikke ferdig etter 10 minutter, så Gasho sluttet å vente.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Kunne ikke starte oppdateringen til { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } er tilgjengelig nå. Oppdater på nytt.
together-not-answered = Det kom ikke noe svar.
together-gone = Kunne ikke oppdatere fordi registreringen er fjernet.

## A Senju's card

# In its 「…」.
together-senju-update = Oppdater til { $version }
together-senju-cannot = Kan ikke oppdateres fra Gasho.
