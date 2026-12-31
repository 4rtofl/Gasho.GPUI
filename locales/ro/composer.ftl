# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Implicit ({ $model })
composer-model-default-note = Modelul implicit (recomandat) al Claude Code
composer-model-opus-note = Pentru lucrări complexe și sarcini de zi cu zi
composer-model-fable-note = Pentru cele mai dificile probleme
composer-model-sonnet-note = Eficient pentru sarcini simple
composer-model-haiku-note = Cele mai rapide răspunsuri la întrebări scurte
composer-model-now = Modelul curent
composer-model-api-note = Modelul conexiunii API (nu poate fi schimbat)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Alte modele
composer-switches-on-send = Se schimbă la trimitere
composer-switches-on-send-simplify = Se schimbă la trimitere (Simplifică răspunsurile: da)
composer-switches-on-send-to = Se trece la { $names } la trimitere
composer-effort-low = Pune viteza pe primul loc
composer-effort-medium = Standard
composer-effort-high = Gândește atent
composer-effort-xhigh = Gândește și mai atent
composer-effort-max = Gândește cât se poate de atent
composer-effort-and-ultracode = Effort și Ultracode
composer-tools-heading = Instrumente
composer-tools-both = Ultracode și Fast
composer-tools-simplify = Simplifică răspunsurile
composer-tools-simplify-on = Simplifică răspunsurile (da)
composer-tools-goal = Obiectiv
composer-tools-goal-about = Următorul mesaj devine obiectivul

## The message box

composer-placeholder = Scrieți un prompt pentru agent…
composer-chat-placeholder = Scrieți un mesaj…
composer-read-only = Nu se poate scrie în această sesiune din Gasho
composer-shell = Shell
composer-shell-tip = Textul care începe cu „!” se execută ca atare, drept comandă shell, în modul shell din Claude Code
composer-send = Trimite
composer-send-run = Execută
composer-send-schedule = Programează
composer-send-stop = Oprește (Esc)
composer-session-starting = Se așteaptă pornirea sesiunii…
composer-session-ended = Această sesiune s-a încheiat

## The line under the message box

composer-hint-send = { $keys } pentru a trimite
composer-hint-run = { $keys } pentru a executa comanda shell
composer-hint-break = { $keys } pentru linie nouă
composer-hint-not-started-here = Sesiunea nu a fost pornită din Gasho, deci nu puteți trimite nimic în ea
composer-too-long = Mesajul este prea lung. Poate avea cel mult 20.000 de caractere.
composer-waiting-to-send = { $count ->
    [one] { $count } mesaj în așteptare. Se trimite când se termină lucrul.
    [few] { $count } mesaje în așteptare. Se trimit pe rând când se termină lucrul.
   *[other] { $count } de mesaje în așteptare. Se trimit pe rând când se termină lucrul.
}
composer-waiting-elsewhere = La această cerere nu se poate răspunde din Gasho. Răspundeți în terminal sau în aplicația oficială.
composer-unsent = Conexiunea s-a pierdut, așa că este posibil ca ultimul prompt să nu fi ajuns.
composer-unsent-put-back = Pune înapoi în caseta de mesaj
composer-unsent-put-back-of = Pune înapoi în caseta de mesaj (rămase: { $count })
composer-session-no-model = Modelul nu poate fi schimbat în această sesiune.
composer-session-no-effort = Nivelul Effort nu poate fi schimbat în această sesiune.
composer-session-no-ultracode = Ultracode nu poate fi folosit în această sesiune.
composer-session-no-fast = Fast nu poate fi folosit în această sesiune.
composer-model-no-model = Modelul curent nu permite trecerea la alt model.
composer-model-no-effort = Modelul curent nu permite schimbarea nivelului Effort.
composer-model-no-ultracode = Ultracode nu poate fi folosit cu modelul curent.
composer-model-no-fast = Fast nu poate fi folosit cu modelul curent.

## Attachments (src/attachment.rs)

composer-attach = Atașează fișiere
composer-plus-tip = Atașează fișiere și altele
composer-drop = Plasați aici pentru a atașa
composer-attach-not-to-shell = Nu se pot atașa fișiere la o comandă shell
composer-attach-shell = Nu se pot atașa fișiere la o comandă shell.
composer-attach-shell-remove = Nu se pot atașa fișiere la o comandă shell. Eliminați atașamentele.
composer-attach-too-many = { $count ->
    [one] Puteți atașa cel mult { $count } fișier
    [few] Puteți atașa cel mult { $count } fișiere
   *[other] Puteți atașa cel mult { $count } de fișiere
}
composer-attach-too-large = { $name } depășește { $size } MB
composer-attach-too-large-together = Atașamentele pot avea cel mult { $size } MB în total
composer-attach-too-large-to-send = Atașamentele pot avea cel mult { $size } MB în total.
composer-attach-unreadable = Nu s-a putut citi { $name }: { $error }
composer-attach-folder = { $name } nu poate fi atașat, pentru că este un folder
composer-attach-not-a-file = { $name } nu poate fi atașat, pentru că nu este un fișier obișnuit
composer-attach-problems = { $first } (și încă { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } prompt trimis
    [few] { $count } prompturi trimise
   *[other] { $count } de prompturi trimise
}
composer-waiting-cancel = Anulează
composer-waiting-sending = Se trimite…
composer-waiting-until-done = Se trimite când se termină lucrul
composer-waiting-until-done-turn = Se trimite când se termină lucrul · devine runda { $turn }
composer-waiting-for-step = Ajunge după pasul curent · nu se poate anula
composer-waiting-until-step = Ajunge după pasul curent
composer-waiting-for-answer = Ajunge după ce răspundeți la cerere
composer-waiting-to-join = Se alătură lucrului la promptul anterior

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Programează un mesaj
composer-schedule-at = { $date } la { $hour }:{ $minute }
composer-schedule-sending = Se trimite pe { $time } ({ $left })
composer-schedule-soon = din clipă în clipă
composer-schedule-in-minutes = peste { $count } min
composer-schedule-in-hours = peste { $count } h
composer-schedule-in-hours-minutes = peste { $hours } h { $minutes } min
composer-schedule-in-days = { $count ->
    [one] peste { $count } zi
    [few] peste { $count } zile
   *[other] peste { $count } de zile
}
composer-schedule-in-days-hours = { $days ->
    [one] peste { $days } zi și { $hours } h
    [few] peste { $days } zile și { $hours } h
   *[other] peste { $days } de zile și { $hours } h
}
composer-schedule-sends-note = { $sending }, chiar dacă acest ecran este închis.
composer-schedule-failed = Mesajul programat pentru { $time } nu a putut fi trimis
composer-schedule-change = Modifică
composer-schedule-cancel = Anulează
composer-schedule-dismiss = Închide
composer-schedule-no-files = Un mesaj cu atașamente nu poate fi programat. Eliminați-le sau renunțați la programare.
composer-schedule-no-goal = Un obiectiv nu poate fi programat. Dezactivați Obiectiv sau renunțați la programare.
composer-schedule-past = Ora trimiterii a trecut. Alegeți alta.
composer-schedule-not-kept = Nu s-a putut programa.
composer-schedule-not-canceled = Nu s-a putut anula.
composer-schedule-heading = Programează un mesaj
composer-schedule-edit-heading = Modifică ora trimiterii
composer-schedule-time = Ora
composer-schedule-pick-later = Nu se poate alege o oră din trecut.
composer-schedule-confirm = Confirmă
composer-schedule-not-changed = Nu s-a putut modifica ora.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Runda { $turn } · { $heading }
composer-next-if-stopped = Dacă opriți fără să răspundeți, urmează primul prompt trimis
composer-next-if-denied = Dacă refuzați, urmează primul prompt trimis

## A permission request

composer-permission-heading = Cerere de permisiune
composer-permission-input = Intrare
composer-permission-allow = Permite
composer-permission-always = Permite întotdeauna ({ $what })
composer-permission-always-tip = De acum înainte permite fără să mai întrebe: { $what }
composer-permission-deny = Refuză
composer-permission-deny-claude = Claude se oprește din lucru și așteaptă următorul prompt
composer-permission-deny-agent = Refuzul îi este comunicat agentului { $agent }, iar { $agent } răspunde în funcție de el
composer-permission-old-daemon = Nu se poate răspunde din Gasho, pentru că gasho-daemon de pe acest server de lucru este prea vechi. Răspundeți în terminal sau în aplicația oficială.

## A question

composer-question-from = Întrebare de la { $agent }
composer-question-many = Puteți alege oricâte variante
composer-question-as-message = La această întrebare nu se poate răspunde direct din Gasho. Când răspundeți, întrebarea din terminal se închide, iar răspunsul îi este trimis lui Claude ca următorul mesaj.
composer-question-answered = Răspunsuri: { $answered } din { $total }
composer-question-sent = Trimis
composer-question-answer = Răspunde
composer-question-answer-all = Răspundeți la toate întrebările
composer-question-stop = Oprește fără răspuns
composer-question-stop-claude = Îl oprește pe Claude fără a răspunde. Claude așteaptă următorul prompt.
composer-question-stop-agent = Trimite întrebarea înapoi la { $agent }, fără răspuns
composer-question-bubble = ✋ Întrebare

## A question to answer in the terminal

composer-terminal-badge = Răspundeți în terminal
composer-terminal-expired = Întrebarea a expirat, așa că nu se mai poate răspunde din Gasho. Răspundeți în terminal.
composer-terminal-undelivered = Această întrebare nu a ajuns la Gasho, așa că nu se poate răspunde de aici. Răspundeți în terminal.
composer-terminal-unanswerable = La această întrebare nu se mai poate răspunde din Gasho. Răspundeți în terminal.
composer-terminal-attach = Rulați această comandă pe serverul de lucru pentru a deschide terminalul acestei sesiuni (Ctrl+] pentru a ieși).
composer-terminal-list = Rulați această comandă pe serverul de lucru pentru a vedea lista terminalelor sesiunilor.
composer-terminal-pick = Găsiți în listă numele pentru folderul acestei sesiuni ({ $folder }) și deschideți-l cu { $command } (Ctrl+] pentru a ieși).
composer-terminal-pick-command = gasho-daemon attach <nume>
composer-open-official-app = Deschide în aplicația oficială

## A plan to approve

composer-plan-heading = Aprobarea planului
composer-plan-question = { $agent } a făcut un plan. Continuați cu el?
composer-plan-auto = Da, în modul auto
composer-plan-edits = Da, cu aprobarea fiecărei modificări
composer-plan-edits-tip = Cere permisiunea la fiecare modificare a unui fișier
composer-plan-revise = Spune ce trebuie schimbat
composer-plan-send = Trimite
composer-plan-stop = Oprește
composer-plan-stop-tip = Îl oprește pe Claude fără a aproba planul. Claude așteaptă următorul prompt.

## The work running in the background

composer-background-heading = Rulează în fundal
composer-background-show = Afișează ce rulează în fundal
composer-background-hide = Ascunde ce rulează în fundal
composer-background-stop = Oprește
composer-background-stop-tip = Oprește activitatea din lista de sarcini Claude Code. Claude află că a fost oprită.
composer-background-stop-all = Oprește tot
composer-background-stop-all-tip = Oprește tot ce rulează în fundal
composer-background-stopping = Se oprește…

## A paused session coming back

composer-resuming = Se reia { $agent }.
composer-not-resumed = Nu s-a putut relua: { $error }
composer-resume-again = Încearcă din nou
