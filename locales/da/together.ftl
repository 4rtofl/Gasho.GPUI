# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho-server
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } arbejdsserver
   *[other] { $count } arbejdsservere
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } er tilgængelig
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Klar til opdatering: { $names }
# …or does not.
together-summary-can-close = Klar til opdatering: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] Vil du opdatere { $count } element til { $version }?
   *[other] Vil du opdatere { $count } elementer til { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] Vil du opdatere { $count } element?
   *[other] Vil du opdatere { $count } elementer?
}
together-ask-together = De opdateres samtidig. Du kan ikke bruge Gasho, før det er færdigt (1–2 minutter). Sessionerne kører videre.
together-ask-back = Det, der ikke starter korrekt, rulles automatisk tilbage til den forrige version.
# Only when this app is one of them.
together-ask-app-last = Til sidst genstartes denne app. Hvis du har tekst, du ikke har sendt, bliver du spurgt først.
# The last line of the dialog of one card's update.
together-ask-lock = Du kan ikke bruge Gasho, før det er færdigt.
together-ask-senju = Vil du opdatere gasho-senju på “{ $name }” til { $version }?
together-ask-senju-does = Installerer { $version }, skifter til den og genstarter gasho-senju. Hvis det ikke lykkes, bliver intet ændret.
together-ask-senju-meanwhile = Under genstarten (nogle få sekunder) kan sessionerne ikke styre denne Senju.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } prompt venter på at blive sendt. Skiftet sker, når den er sendt. Hvis den stadig venter efter 5 minutter, annulleres opdateringen af denne arbejdsserver.
   *[other] { $count } prompts venter på at blive sendt. Skiftet sker, når de er sendt. Hvis nogen stadig venter efter 5 minutter, annulleres opdateringen af denne arbejdsserver.
}
together-ask-requests = { $count ->
    [one] { $count } anmodning om tilladelse venter. Efter genstarten kan du ikke besvare den fra Gasho, så besvar den i terminalen eller den officielle app.
   *[other] { $count } anmodninger om tilladelse venter. Efter genstarten kan du ikke besvare dem fra Gasho, så besvar dem i terminalen eller den officielle app.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Se ændringerne på GitHub
together-ask-run = Opdater

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] Opdaterer { $count } element
   *[other] Opdaterer { $count } elementer
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Opdaterer { $name }
# …or does not.
together-lock-title-one-close = Opdaterer { $name }
together-lock-sub = Du kan ikke bruge Gasho, før det er færdigt. Sessionerne kører videre.
together-lock-leaving = Genstarter med { $version }…
together-lock-failed = Nogle kunne ikke opdateres til { $version }
together-lock-failed-sub = { $count } er stadig på den forrige version
together-lock-ready = { $version } er klar
together-lock-ready-sub = Når du genstarter appen, mister du tekst, du ikke har sendt.
together-lock-ready-sub-files = Når du genstarter appen, mister du tekst, du ikke har sendt, og filændringer, du ikke har gemt.
together-lock-done = Opdateret til { $version }
together-lock-later = Senere
together-lock-reopen = Genstart
together-lock-close = Luk

## A line of the panel: the step one update is at

together-step-starting = Starter opdateringen
together-step-install = Installerer den nye version
together-step-check = Tjekker, at den kan starte
together-step-check-hub = Tjekker, at den kan starte og åbne databasen
together-step-wait = Venter på, at prompts i kø bliver sendt
together-step-drain = Venter på, at igangværende kommandoer bliver færdige
together-step-restart = Skifter version og genstarter
together-step-restart-hub = Skifter version og genstarter
together-step-trial = Afprøver den nye version
# A step this version of the app does not know.
together-step-other = I gang
together-step-download = Henter { $version } ({ $percent }%)
together-step-checking = Tjekker { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Venter på, at de andre opdateringer bliver færdige
together-step-ready = { $version } er klar
together-step-leaving = Genstarter med { $version }…
together-step-done = Opdateret

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Kunne ikke opdatere til { $version } ({ $error }). Intet blev ændret.
together-failed-plain = Kunne ikke opdatere til { $version }. Intet blev ændret.
together-rolled-back = { $from } startede ikke, så der blev automatisk rullet tilbage til { $to }.
together-timed-out = Opdateringen til { $version } var ikke færdig efter 10 minutter, så Gasho holdt op med at vente.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Kunne ikke starte opdateringen til { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } er nu tilgængelig. Opdater igen.
together-not-answered = Der kom intet svar.
together-gone = Kunne ikke opdatere, fordi den er blevet afregistreret.

## A Senju's card

# In its 「…」.
together-senju-update = Opdater til { $version }
together-senju-cannot = Kan ikke opdateres fra Gasho.
