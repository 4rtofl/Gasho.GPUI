# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Serverul Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } server de lucru
    [few] { $count } servere de lucru
   *[other] { $count } de servere de lucru
}
together-names-senju = { $count ->
    [one] { $count } Senju
    [few] { $count } Senju
   *[other] { $count } de Senju
}
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } este disponibilă
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Se pot actualiza: { $names }
# …or does not.
together-summary-can-close = Se pot actualiza: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] Actualizați { $count } element la { $version }?
    [few] Actualizați { $count } elemente la { $version }?
   *[other] Actualizați { $count } de elemente la { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] Actualizați { $count } element?
    [few] Actualizați { $count } elemente?
   *[other] Actualizați { $count } de elemente?
}
together-ask-together = Toate se actualizează în același timp. Până la final (1–2 minute), Gasho nu poate fi folosit. Sesiunile rulează în continuare.
together-ask-back = Ce nu pornește corect revine automat la versiunea anterioară.
# Only when this app is one of them.
together-ask-app-last = La final, această aplicație se redeschide. Dacă aveți text netrimis, aplicația întreabă mai întâi.
# The last line of the dialog of one card's update.
together-ask-lock = Până la final, Gasho nu poate fi folosit.
together-ask-senju = Actualizați gasho-senju de pe „{ $name }” la { $version }?
together-ask-senju-does = Instalează { $version }, trece la ea și repornește gasho-senju. Dacă nu reușește, nu se modifică nimic.
together-ask-senju-meanwhile = În timpul repornirii (câteva secunde), sesiunile nu pot controla acest Senju.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } prompt așteaptă să fie trimis. Trecerea are loc după trimitere. Dacă tot așteaptă după 5 minute, actualizarea acestui server de lucru se anulează.
    [few] { $count } prompturi așteaptă să fie trimise. Trecerea are loc după trimitere. Dacă mai rămâne vreunul după 5 minute, actualizarea acestui server de lucru se anulează.
   *[other] { $count } de prompturi așteaptă să fie trimise. Trecerea are loc după trimitere. Dacă mai rămâne vreunul după 5 minute, actualizarea acestui server de lucru se anulează.
}
together-ask-requests = { $count ->
    [one] { $count } cerere de permisiune așteaptă răspuns. După repornire nu mai puteți răspunde din Gasho, așa că răspundeți în terminal sau în aplicația oficială.
    [few] { $count } cereri de permisiune așteaptă răspuns. După repornire nu mai puteți răspunde din Gasho, așa că răspundeți în terminal sau în aplicația oficială.
   *[other] { $count } de cereri de permisiune așteaptă răspuns. După repornire nu mai puteți răspunde din Gasho, așa că răspundeți în terminal sau în aplicația oficială.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Vezi modificările pe GitHub
together-ask-run = Actualizează

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] Se actualizează { $count } element
    [few] Se actualizează { $count } elemente
   *[other] Se actualizează { $count } de elemente
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Se actualizează: { $name }
# …or does not.
together-lock-title-one-close = Se actualizează: { $name }
together-lock-sub = Până la final, Gasho nu poate fi folosit. Sesiunile rulează în continuare.
together-lock-leaving = Se redeschide cu { $version }…
together-lock-failed = Unele nu au putut fi actualizate la { $version }
together-lock-failed-sub = { $count ->
    [one] { $count } are încă versiunea anterioară
    [few] { $count } au încă versiunea anterioară
   *[other] { $count } au încă versiunea anterioară
}
together-lock-ready = { $version } este pregătită
together-lock-ready-sub = Dacă redeschideți aplicația, textul netrimis se pierde.
together-lock-ready-sub-files = Dacă redeschideți aplicația, se pierd textul netrimis și modificările nesalvate din fișiere.
together-lock-done = Actualizat la { $version }
together-lock-later = Mai târziu
together-lock-reopen = Redeschide
together-lock-close = Închide

## A line of the panel: the step one update is at

together-step-starting = Se pornește actualizarea
together-step-install = Se instalează versiunea nouă
together-step-check = Se verifică dacă poate porni
together-step-check-hub = Se verifică dacă poate porni și deschide baza de date
together-step-wait = Se așteaptă trimiterea prompturilor din coadă
together-step-drain = Se așteaptă terminarea comenzilor în curs
together-step-restart = Se comută și se repornește
together-step-restart-hub = Se comută și se repornește
together-step-trial = Se testează versiunea nouă
# A step this version of the app does not know.
together-step-other = În curs
together-step-download = Se descarcă { $version } ({ $percent }%)
together-step-checking = Se verifică { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Se așteaptă terminarea celorlalte actualizări
together-step-ready = { $version } este pregătită
together-step-leaving = Se redeschide cu { $version }…
together-step-done = Actualizat

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Nu s-a putut actualiza la { $version } ({ $error }). Nu s-a modificat nimic.
together-failed-plain = Nu s-a putut actualiza la { $version }. Nu s-a modificat nimic.
together-rolled-back = { $from } nu a pornit, așa că s-a revenit automat la { $to }.
together-timed-out = Actualizarea la { $version } nu s-a terminat după 10 minute, așa că nu s-a mai așteptat.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Nu s-a putut începe actualizarea la { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } este disponibilă acum. Actualizați din nou.
together-not-answered = Nu s-a primit niciun răspuns.
together-gone = Nu s-a putut actualiza, deoarece înregistrarea a fost anulată.

## A Senju's card

# In its 「…」.
together-senju-update = Actualizează la { $version }
together-senju-cannot = Nu poate fi actualizat din Gasho.
