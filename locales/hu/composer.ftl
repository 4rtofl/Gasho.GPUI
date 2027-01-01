# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Alap ({ $model })
composer-model-default-note = A Claude Code alapértelmezett (ajánlott) modellje
composer-model-opus-note = Összetett munkához és mindennapi feladatokhoz
composer-model-fable-note = A legnehezebb problémákhoz
composer-model-sonnet-note = Hatékony az egyszerű feladatokhoz
composer-model-haiku-note = A leggyorsabb válaszok rövid kérdésekre
composer-model-now = Jelenlegi modell
composer-model-api-note = Az API-kapcsolat modellje (nem váltható)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = További modellek
composer-switches-on-send = Küldéskor vált
composer-switches-on-send-simplify = Küldéskor vált (Válaszok egyszerűsítése: be)
composer-switches-on-send-to = Küldéskor erre vált: { $names }
composer-effort-low = A sebességet helyezi előtérbe
composer-effort-medium = Normál
composer-effort-high = Alaposan gondolkodik
composer-effort-xhigh = Még alaposabban gondolkodik
composer-effort-max = A lehető legalaposabban gondolkodik
composer-effort-and-ultracode = Effort és Ultracode
composer-tools-heading = Funkciók
composer-tools-both = Ultracode és Fast
composer-tools-simplify = Válaszok egyszerűsítése
composer-tools-simplify-on = Válaszok egyszerűsítése (be)
composer-tools-goal = Cél
composer-tools-goal-about = A következő üzenet lesz a cél

## The message box

composer-placeholder = Írjon utasítást az ügynöknek…
composer-chat-placeholder = Írjon üzenetet…
composer-read-only = Ennek a munkamenetnek nem lehet a Gashóból írni
composer-shell = Shell
composer-shell-tip = A „!” jellel kezdődő szöveg közvetlenül shellparancsként fut le, a Claude Code shellmódjában
composer-send = Küldés
composer-send-run = Futtatás
composer-send-schedule = Ütemezés
composer-send-stop = Leállítás (Esc)
composer-session-starting = Várakozás a munkamenet indulására…
composer-session-ended = Ez a munkamenet véget ért

## The line under the message box

composer-hint-send = { $keys }: küldés
composer-hint-run = { $keys }: a shellparancs futtatása
composer-hint-break = { $keys }: új sor
composer-hint-not-started-here = Ez a munkamenet nem a Gashóból indult, ezért nem küldhet neki üzenetet
composer-too-long = Túl hosszú az üzenet. Legfeljebb 20{ "\u00A0" }000 karakter lehet.
composer-waiting-to-send = { $count ->
    [one] { $count } üzenet várakozik. A munka végeztével megy el.
   *[other] { $count } üzenet várakozik. A munka végeztével sorban mennek el.
}
composer-waiting-elsewhere = Erre nem lehet a Gashóból válaszolni. Válaszoljon a terminálban vagy a hivatalos alkalmazásban.
composer-unsent = Megszakadt a kapcsolat, ezért lehet, hogy az utolsó utasítás nem érkezett meg.
composer-unsent-put-back = Vissza az üzenetmezőbe
composer-unsent-put-back-of = Vissza az üzenetmezőbe (még { $count })
composer-session-no-model = Ebben a munkamenetben nem lehet modellt váltani.
composer-session-no-effort = Ebben a munkamenetben nem módosítható az Effort-szint.
composer-session-no-ultracode = Ebben a munkamenetben nem használható az Ultracode.
composer-session-no-fast = Ebben a munkamenetben nem használható a Fast.
composer-model-no-model = A jelenlegi modellnél nem lehet modellt váltani.
composer-model-no-effort = A jelenlegi modellnél nem módosítható az Effort-szint.
composer-model-no-ultracode = A jelenlegi modellnél nem használható az Ultracode.
composer-model-no-fast = A jelenlegi modellnél nem használható a Fast.

## Attachments (src/attachment.rs)

composer-attach = Fájlok csatolása
composer-plus-tip = Fájlok csatolása és egyebek
composer-drop = Csatoláshoz engedje el itt
composer-attach-not-to-shell = Shellparancshoz nem lehet fájlt csatolni
composer-attach-shell = Shellparancshoz nem lehet fájlt csatolni.
composer-attach-shell-remove = Shellparancshoz nem lehet fájlt csatolni. Távolítsa el a mellékleteket.
composer-attach-too-many = Legfeljebb { $count } fájl csatolható
composer-attach-too-large = { $name } nagyobb, mint { $size } MB
composer-attach-too-large-together = A mellékletek együtt legfeljebb { $size } MB méretűek lehetnek
composer-attach-too-large-to-send = A mellékletek együtt legfeljebb { $size } MB méretűek lehetnek.
composer-attach-unreadable = Nem sikerült beolvasni ({ $name }): { $error }
composer-attach-folder = { $name } nem csatolható, mert mappa
composer-attach-not-a-file = { $name } nem csatolható, mert nem normál fájl
composer-attach-problems = { $first } (és még { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count } elküldött utasítás
composer-waiting-cancel = Visszavonás
composer-waiting-sending = Küldés…
composer-waiting-until-done = A munka végeztével megy el
composer-waiting-until-done-turn = A munka végeztével megy el · { $turn }. forduló lesz
composer-waiting-for-step = A jelenlegi lépés után érkezik meg · nem vonható vissza
composer-waiting-until-step = A jelenlegi lépés után érkezik meg
composer-waiting-for-answer = Akkor érkezik meg, ha válaszol a kérésre
composer-waiting-to-join = Az előző utasítás munkájához csatlakozik

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Üzenet ütemezése
composer-schedule-at = { $date } { $hour }:{ $minute }
composer-schedule-sending = Küldés: { $time } ({ $left })
composer-schedule-soon = hamarosan
composer-schedule-in-minutes = { $count } perc múlva
composer-schedule-in-hours = { $count } óra múlva
composer-schedule-in-hours-minutes = { $hours } óra { $minutes } perc múlva
composer-schedule-in-days = { $count } nap múlva
composer-schedule-in-days-hours = { $days } nap { $hours } óra múlva
composer-schedule-sends-note = { $sending }, akkor is, ha a Gasho be van zárva.
composer-schedule-failed = Nem sikerült az ütemezett küldés: { $time }
composer-schedule-change = Módosítás
composer-schedule-cancel = Visszavonás
composer-schedule-dismiss = Elvetés
composer-schedule-no-files = Mellékletet tartalmazó üzenet nem ütemezhető. Távolítsa el a mellékleteket, vagy ne ütemezze.
composer-schedule-no-goal = Cél nem ütemezhető. Kapcsolja ki a Cél funkciót, vagy ne ütemezze az üzenetet.
composer-schedule-past = A küldés időpontja már elmúlt. Válasszon másikat.
composer-schedule-not-kept = Nem sikerült ütemezni.
composer-schedule-not-canceled = Nem sikerült visszavonni.
composer-schedule-heading = Üzenet ütemezése
composer-schedule-edit-heading = A küldés időpontjának módosítása
composer-schedule-time = Időpont
composer-schedule-pick-later = Múltbeli időpont nem választható.
composer-schedule-confirm = Megerősítés
composer-schedule-not-changed = Nem sikerült módosítani az időpontot.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = { $turn }. forduló · { $heading }
composer-next-if-stopped = Ha válasz nélkül leállítja, az elsőként elküldött utasítás következik
composer-next-if-denied = Ha elutasítja, az elsőként elküldött utasítás következik

## A permission request

composer-permission-heading = Engedélykérés
composer-permission-input = Bemenet
composer-permission-allow = Engedélyezés
composer-permission-always = Engedélyezés mindig ({ $what })
composer-permission-always-tip = Mostantól kérdés nélkül engedélyezi: { $what }
composer-permission-deny = Elutasítás
composer-permission-deny-claude = Claude abbahagyja a munkát, és a következő utasításra vár
composer-permission-deny-agent = { $agent } értesül az elutasításról, és annak megfelelően válaszol
composer-permission-old-daemon = A Gashóból nem lehet válaszolni, mert ennek a munkaszervernek a gasho-daemonja túl régi. Válaszoljon a terminálban vagy a hivatalos alkalmazásban.

## A question

composer-question-from = { $agent } kérdése
composer-question-many = Többet is választhat
composer-question-as-message = Erre a kérdésre nem lehet közvetlenül a Gashóból válaszolni. Ha válaszol, a terminálban lévő kérdés bezárul, és Claude a következő üzenetként kapja meg a választ.
composer-question-answered = { $answered } / { $total } megválaszolva
composer-question-sent = Elküldve
composer-question-answer = Válasz küldése
composer-question-answer-all = Válaszoljon az összes kérdésre
composer-question-stop = Leállítás válasz nélkül
composer-question-stop-claude = Válasz nélkül leállítja Claude munkáját. Claude a következő utasításra vár.
composer-question-stop-agent = { $agent } válasz nélkül kapja vissza a kérdést
composer-question-bubble = ✋ Kérdés

## A question to answer in the terminal

composer-terminal-badge = Válasz a terminálban
composer-terminal-expired = A kérdés időkorlátja lejárt, ezért a Gashóból már nem lehet rá válaszolni. Válaszoljon a terminálban.
composer-terminal-undelivered = Ez a kérdés nem jutott el a Gashóhoz, ezért innen nem lehet rá válaszolni. Válaszoljon a terminálban.
composer-terminal-unanswerable = Erre a kérdésre már nem lehet a Gashóból válaszolni. Válaszoljon a terminálban.
composer-terminal-attach = A munkamenet termináljának megnyitásához futtassa ezt a parancsot a munkaszerveren (kilépés: Ctrl+]).
composer-terminal-list = A munkamenetek termináljainak listázásához futtassa ezt a parancsot a munkaszerveren.
composer-terminal-pick = Keresse meg a listán a munkamenet mappájához ({ $folder }) tartozó nevet, és nyissa meg ezzel: { $command } (kilépés: Ctrl+]).
composer-terminal-pick-command = gasho-daemon attach <név>
composer-open-official-app = Megnyitás a hivatalos alkalmazásban

## A plan to approve

composer-plan-heading = Terv jóváhagyása
composer-plan-question = { $agent } elkészített egy tervet. Mehet tovább ezzel?
composer-plan-auto = Igen, auto módban
composer-plan-edits = Igen, a szerkesztések egyenkénti jóváhagyásával
composer-plan-edits-tip = Minden fájlszerkesztéshez engedélyt kér
composer-plan-revise = Módosítás kérése
composer-plan-send = Küldés
composer-plan-stop = Leállítás
composer-plan-stop-tip = A terv jóváhagyása nélkül leállítja Claude munkáját. Claude a következő utasításra vár.

## The work running in the background

composer-background-heading = Fut a háttérben
composer-background-show = A háttérben futó feladatok megjelenítése
composer-background-hide = A háttérben futó feladatok elrejtése
composer-background-stop = Leállítás
composer-background-stop-tip = A Claude Code feladatlistájában állítja le. Claude értesül a leállításról.
composer-background-stop-all = Összes leállítása
composer-background-stop-all-tip = Mindent leállít, ami a háttérben fut
composer-background-stopping = Leállítás…

## A paused session coming back

composer-resuming = { $agent } folytatódik.
composer-not-resumed = Nem sikerült folytatni: { $error }
composer-resume-again = Újra
