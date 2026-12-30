# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho-server
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } arbetsserver
   *[other] { $count } arbetsservrar
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } finns tillgänglig
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Kan uppdateras: { $names }
# …or does not.
together-summary-can-close = Kan uppdateras: { $names }

## The dialog that asks before the updates start

together-ask-all-to = Vill du uppdatera { $count } objekt till { $version }?
# Where they do not all go to one version.
together-ask-all = Vill du uppdatera { $count } objekt?
together-ask-together = De uppdateras samtidigt. Du kan inte använda Gasho förrän det är klart (1–2 minuter). Sessionerna fortsätter att köras.
together-ask-back = Det som inte startar som det ska återgår automatiskt till den tidigare versionen.
# Only when this app is one of them.
together-ask-app-last = Sist öppnas den här appen igen. Om du har text som du inte har skickat får du en fråga först.
# The last line of the dialog of one card's update.
together-ask-lock = Du kan inte använda Gasho förrän det är klart.
together-ask-senju = Vill du uppdatera gasho-senju på ”{ $name }” till { $version }?
together-ask-senju-does = Installerar { $version }, byter till den och startar om gasho-senju. Om det inte fungerar ändras inget.
together-ask-senju-meanwhile = Under omstarten (några sekunder) kan sessionerna inte styra den här Senju-enheten.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } prompt väntar på att skickas. Bytet sker när den har skickats. Om den fortfarande väntar efter 5 minuter avbryts uppdateringen av den här arbetsservern.
   *[other] { $count } prompter väntar på att skickas. Bytet sker när de har skickats. Om någon fortfarande väntar efter 5 minuter avbryts uppdateringen av den här arbetsservern.
}
together-ask-requests = { $count ->
    [one] { $count } behörighetsbegäran väntar. Efter omstarten kan du inte svara på den från Gasho, så svara i terminalen eller den officiella appen.
   *[other] { $count } behörighetsbegäranden väntar. Efter omstarten kan du inte svara på dem från Gasho, så svara i terminalen eller den officiella appen.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Visa ändringarna på GitHub
together-ask-run = Uppdatera

## The panel over the whole window while the updates run

together-lock-title = Uppdaterar { $count } objekt
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Uppdaterar { $name }
# …or does not.
together-lock-title-one-close = Uppdaterar { $name }
together-lock-sub = Du kan inte använda Gasho förrän det är klart. Sessionerna fortsätter att köras.
together-lock-leaving = Öppnar igen med { $version }…
together-lock-failed = Allt kunde inte uppdateras till { $version }
together-lock-failed-sub = { $count } har kvar den tidigare versionen
together-lock-ready = { $version } är redo
together-lock-ready-sub = Om du öppnar appen igen försvinner text som du inte har skickat.
together-lock-ready-sub-files = Om du öppnar appen igen försvinner text som du inte har skickat och filändringar som du inte har sparat.
together-lock-done = Uppdaterat till { $version }
together-lock-later = Senare
together-lock-reopen = Öppna igen
together-lock-close = Stäng

## A line of the panel: the step one update is at

together-step-starting = Startar uppdateringen
together-step-install = Installerar den nya versionen
together-step-check = Kontrollerar att den kan starta
together-step-check-hub = Kontrollerar att den kan starta och öppna databasen
together-step-wait = Väntar på att köade prompter ska skickas
together-step-drain = Väntar på att pågående kommandon ska bli klara
together-step-restart = Byter version och startar om
together-step-restart-hub = Byter version och startar om
together-step-trial = Provar den nya versionen
# A step this version of the app does not know.
together-step-other = Pågår
together-step-download = Laddar ned { $version } ({ $percent }{ "\u00A0" }%)
together-step-checking = Kontrollerar { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Väntar på att de andra uppdateringarna ska bli klara
together-step-ready = { $version } är redo
together-step-leaving = Öppnar igen med { $version }…
together-step-done = Uppdaterat

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Kunde inte uppdatera till { $version } ({ $error }). Inget har ändrats.
together-failed-plain = Kunde inte uppdatera till { $version }. Inget har ändrats.
together-rolled-back = { $from } startade inte, så { $to } återställdes automatiskt.
together-timed-out = Uppdateringen till { $version } var inte klar efter 10 minuter, så Gasho slutade vänta.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Kunde inte starta uppdateringen till { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } finns tillgänglig nu. Uppdatera igen.
together-not-answered = Inget svar kom.
together-gone = Kunde inte uppdatera eftersom registreringen har tagits bort.

## A Senju's card

# In its 「…」.
together-senju-update = Uppdatera till { $version }
together-senju-cannot = Kan inte uppdateras från Gasho.
