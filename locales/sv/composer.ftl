# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Standard ({ $model })
composer-model-default-note = Claude Codes standardmodell (rekommenderas)
composer-model-opus-note = För komplext arbete och vardagliga uppgifter
composer-model-fable-note = För de svåraste problemen
composer-model-sonnet-note = Effektiv för enkla uppgifter
composer-model-haiku-note = Snabbast svar på korta frågor
composer-model-now = Nuvarande modell
composer-model-api-note = API-anslutningens modell (kan inte bytas)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Andra modeller
composer-switches-on-send = Byter när du skickar
composer-switches-on-send-simplify = Byter när du skickar (Förenkla svar: på)
composer-switches-on-send-to = Byter till { $names } när du skickar
composer-effort-low = Prioriterar snabbhet
composer-effort-medium = Normal
composer-effort-high = Tänker noggrant
composer-effort-xhigh = Tänker ännu noggrannare
composer-effort-max = Tänker så noggrant det går
composer-effort-and-ultracode = Effort och Ultracode
composer-tools-heading = Verktyg
composer-tools-both = Ultracode och Fast
composer-tools-simplify = Förenkla svar
composer-tools-simplify-on = Förenkla svar (på)
composer-tools-goal = Mål
composer-tools-goal-about = Gör nästa meddelande till målet

## The message box

composer-placeholder = Skriv en prompt till agenten…
composer-chat-placeholder = Skriv ett meddelande…
composer-read-only = Det går inte att skriva till den här sessionen från Gasho
composer-shell = Shell
composer-shell-tip = Text som börjar med ”!” körs direkt som ett shell-kommando, i Claude Codes shell-läge
composer-send = Skicka
composer-send-run = Kör
composer-send-schedule = Schemalägg
composer-send-stop = Stoppa (Esc)
composer-session-starting = Väntar på att sessionen ska starta…
composer-session-ended = Sessionen har avslutats

## The line under the message box

composer-hint-send = { $keys } för att skicka
composer-hint-run = { $keys } för att köra shell-kommandot
composer-hint-break = { $keys } för ny rad
composer-hint-not-started-here = Sessionen startades inte från Gasho, så du kan inte skicka till den
composer-too-long = Meddelandet är för långt. Det får innehålla högst 20{ "\u00A0" }000 tecken.
composer-waiting-to-send = { $count ->
    [one] { $count } meddelande väntar. Det skickas när arbetet är klart.
   *[other] { $count } meddelanden väntar. De skickas i tur och ordning när arbetet är klart.
}
composer-waiting-elsewhere = Du kan inte svara på det här från Gasho. Svara i terminalen eller den officiella appen.
composer-unsent = Anslutningen bröts, så det är osäkert om din senaste prompt kom fram.
composer-unsent-put-back = Lägg tillbaka i meddelandefältet
composer-unsent-put-back-of = Lägg tillbaka i meddelandefältet ({ $count } kvar)
composer-session-no-model = Det går inte att byta modell i den här sessionen.
composer-session-no-effort = Det går inte att ändra Effort i den här sessionen.
composer-session-no-ultracode = Det går inte att använda Ultracode i den här sessionen.
composer-session-no-fast = Det går inte att använda Fast i den här sessionen.
composer-model-no-model = Det går inte att byta modell med den nuvarande modellen.
composer-model-no-effort = Det går inte att ändra Effort med den nuvarande modellen.
composer-model-no-ultracode = Det går inte att använda Ultracode med den nuvarande modellen.
composer-model-no-fast = Det går inte att använda Fast med den nuvarande modellen.

## Attachments (src/attachment.rs)

composer-attach = Bifoga filer
composer-plus-tip = Bifoga filer med mera
composer-drop = Släpp för att bifoga
composer-attach-not-to-shell = Det går inte att bifoga filer till ett shell-kommando
composer-attach-shell = Det går inte att bifoga filer till ett shell-kommando.
composer-attach-shell-remove = Det går inte att bifoga filer till ett shell-kommando. Ta bort bilagorna.
composer-attach-too-many = { $count ->
    [one] Du kan bara bifoga { $count } fil
   *[other] Du kan bifoga högst { $count } filer
}
composer-attach-too-large = { $name } är större än { $size } MB
composer-attach-too-large-together = Bilagorna får vara högst { $size } MB tillsammans
composer-attach-too-large-to-send = Bilagorna får vara högst { $size } MB tillsammans.
composer-attach-unreadable = Kunde inte läsa { $name }: { $error }
composer-attach-folder = { $name } kan inte bifogas eftersom det är en mapp
composer-attach-not-a-file = { $name } kan inte bifogas eftersom det inte är en vanlig fil
composer-attach-problems = { $first } (och { $count } till)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } skickad prompt
   *[other] { $count } skickade prompter
}
composer-waiting-cancel = Avbryt
composer-waiting-sending = Skickar…
composer-waiting-until-done = Skickas när arbetet är klart
composer-waiting-until-done-turn = Skickas när arbetet är klart · blir omgång { $turn }
composer-waiting-for-step = Kommer fram efter det aktuella steget · kan inte avbrytas
composer-waiting-until-step = Kommer fram efter det aktuella steget
composer-waiting-for-answer = Kommer fram när du har svarat på begäran
composer-waiting-to-join = Läggs till i arbetet med föregående prompt

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Schemalägg ett meddelande
composer-schedule-at = { $date } kl. { $hour }:{ $minute }
composer-schedule-sending = Skickas den { $time } ({ $left })
composer-schedule-soon = alldeles strax
composer-schedule-in-minutes = om { $count } min
composer-schedule-in-hours = om { $count } tim
composer-schedule-in-hours-minutes = om { $hours } tim { $minutes } min
composer-schedule-in-days = { $count ->
    [one] om { $count } dag
   *[other] om { $count } dagar
}
composer-schedule-in-days-hours = { $days ->
    [one] om { $days } dag { $hours } tim
   *[other] om { $days } dagar { $hours } tim
}
composer-schedule-sends-note = { $sending }, även om Gasho är stängt.
composer-schedule-failed = Kunde inte skicka meddelandet den { $time }
composer-schedule-change = Ändra
composer-schedule-cancel = Avbryt
composer-schedule-dismiss = Ta bort
composer-schedule-no-files = Ett meddelande med bilagor kan inte schemaläggas. Ta bort bilagorna eller låt bli att schemalägga.
composer-schedule-no-goal = Ett mål kan inte schemaläggas. Stäng av Mål eller låt bli att schemalägga.
composer-schedule-past = Tiden för att skicka har passerat. Välj en annan tid.
composer-schedule-not-kept = Kunde inte schemalägga meddelandet.
composer-schedule-not-canceled = Kunde inte avbryta sändningen.
composer-schedule-heading = Schemalägg ett meddelande
composer-schedule-edit-heading = Ändra när meddelandet skickas
composer-schedule-time = Tid
composer-schedule-pick-later = Det går inte att välja en tid som har passerat.
composer-schedule-confirm = Bekräfta
composer-schedule-not-changed = Kunde inte ändra tiden.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Omgång { $turn } · { $heading }
composer-next-if-stopped = Om du stoppar utan att svara står din första skickade prompt på tur
composer-next-if-denied = Om du nekar står din första skickade prompt på tur

## A permission request

composer-permission-heading = Behörighetsbegäran
composer-permission-input = Indata
composer-permission-allow = Tillåt
composer-permission-always = Tillåt alltid ({ $what })
composer-permission-always-tip = Tillåter detta i fortsättningen utan att fråga: { $what }
composer-permission-deny = Neka
composer-permission-deny-claude = Claude slutar arbeta och väntar på din nästa prompt
composer-permission-deny-agent = Meddelar { $agent } att du nekade, och { $agent } svarar på det
composer-permission-old-daemon = Det går inte att svara från Gasho eftersom gasho-daemon på den här arbetsservern är för gammal. Svara i terminalen eller den officiella appen.

## A question

composer-question-from = Fråga från { $agent }
composer-question-many = Välj så många du vill
composer-question-as-message = Den här frågan kan inte besvaras direkt från Gasho. När du svarar stängs frågan i terminalen, och ditt svar skickas till Claude som nästa meddelande.
composer-question-answered = { $answered } av { $total } besvarade
composer-question-sent = Skickat
composer-question-answer = Svara
composer-question-answer-all = Svara på alla frågor
composer-question-stop = Stoppa utan att svara
composer-question-stop-claude = Stoppar Claude utan att svara. Claude väntar på din nästa prompt.
composer-question-stop-agent = Går tillbaka till { $agent } utan svar
composer-question-bubble = ✋ Fråga

## A question to answer in the terminal

composer-terminal-badge = Svara i terminalen
composer-terminal-expired = Frågans tidsgräns har gått ut, så den kan inte längre besvaras från Gasho. Svara på den i terminalen.
composer-terminal-undelivered = Frågan nådde inte Gasho, så den kan inte besvaras härifrån. Svara på den i terminalen.
composer-terminal-unanswerable = Frågan kan inte längre besvaras från Gasho. Svara på den i terminalen.
composer-terminal-attach = Kör det här kommandot på arbetsservern för att öppna sessionens terminal (Ctrl+] för att lämna).
composer-terminal-list = Kör det här kommandot på arbetsservern för att lista sessionernas terminaler.
composer-terminal-pick = Leta upp namnet för sessionens mapp ({ $folder }) i listan och öppna det med { $command } (Ctrl+] för att lämna).
composer-terminal-pick-command = gasho-daemon attach <namn>
composer-open-official-app = Öppna i den officiella appen

## A plan to approve

composer-plan-heading = Plan att godkänna
composer-plan-question = { $agent } har gjort en plan. Vill du gå vidare med den?
composer-plan-auto = Ja, i auto-läge
composer-plan-edits = Ja, och godkänn varje redigering
composer-plan-edits-tip = Ber om behörighet varje gång en fil ska redigeras
composer-plan-revise = Säg vad som ska ändras
composer-plan-send = Skicka
composer-plan-stop = Stoppa
composer-plan-stop-tip = Stoppar Claude utan att godkänna planen. Claude väntar på din nästa prompt.

## The work running in the background

composer-background-heading = Körs i bakgrunden
composer-background-show = Visa det som körs i bakgrunden
composer-background-hide = Dölj det som körs i bakgrunden
composer-background-stop = Stoppa
composer-background-stop-tip = Stoppar uppgiften i Claude Codes uppgiftslista. Claude får veta att den stoppades.
composer-background-stop-all = Stoppa alla
composer-background-stop-all-tip = Stoppar allt som körs i bakgrunden
composer-background-stopping = Stoppar…

## A paused session coming back

composer-resuming = Återupptar { $agent }.
composer-not-resumed = Kunde inte återuppta: { $error }
composer-resume-again = Försök igen
