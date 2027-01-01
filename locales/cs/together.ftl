# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Server Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } pracovní server
    [few] { $count } pracovní servery
   *[other] { $count } pracovních serverů
}
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = K dispozici je { $version }
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Lze aktualizovat: { $names }
# …or does not.
together-summary-can-close = Lze aktualizovat: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] Aktualizovat { $count } položku na verzi { $version }?
    [few] Aktualizovat { $count } položky na verzi { $version }?
   *[other] Aktualizovat { $count } položek na verzi { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] Aktualizovat { $count } položku?
    [few] Aktualizovat { $count } položky?
   *[other] Aktualizovat { $count } položek?
}
together-ask-together = Aktualizují se současně. Dokud aktualizace neskončí (1–2 minuty), nelze Gasho používat. Relace běží dál.
together-ask-back = Co se nespustí správně, automaticky se vrátí na předchozí verzi.
# Only when this app is one of them.
together-ask-app-last = Nakonec se znovu otevře tato aplikace. Pokud máte neodeslaný text, aplikace se předtím zeptá.
# The last line of the dialog of one card's update.
together-ask-lock = Dokud aktualizace neskončí, nelze Gasho používat.
together-ask-senju = Aktualizovat gasho-senju na zařízení „{ $name }“ na verzi { $version }?
together-ask-senju-does = Nainstaluje verzi { $version }, přepne na ni a restartuje gasho-senju. Pokud se to nepodaří, nic se nezmění.
together-ask-senju-meanwhile = Během restartu (několik sekund) nemohou relace toto Senju ovládat.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } prompt čeká na odeslání. Přepnutí proběhne, až se odešle. Pokud bude čekat i po 5 minutách, aktualizace tohoto pracovního serveru se zruší.
    [few] { $count } prompty čekají na odeslání. Přepnutí proběhne, až se odešlou. Pokud budou některé čekat i po 5 minutách, aktualizace tohoto pracovního serveru se zruší.
   *[other] { $count } promptů čeká na odeslání. Přepnutí proběhne, až se odešlou. Pokud budou některé čekat i po 5 minutách, aktualizace tohoto pracovního serveru se zruší.
}
together-ask-requests = { $count ->
    [one] { $count } žádost o povolení čeká. Po restartu na ni z Gasho nepůjde odpovědět, proto na ni odpovězte v terminálu nebo v oficiální aplikaci.
    [few] { $count } žádosti o povolení čekají. Po restartu na ně z Gasho nepůjde odpovědět, proto na ně odpovězte v terminálu nebo v oficiální aplikaci.
   *[other] { $count } žádostí o povolení čeká. Po restartu na ně z Gasho nepůjde odpovědět, proto na ně odpovězte v terminálu nebo v oficiální aplikaci.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Zobrazit změny na GitHubu
together-ask-run = Aktualizovat

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] Aktualizuje se { $count } položka
    [few] Aktualizují se { $count } položky
   *[other] Aktualizuje se { $count } položek
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Aktualizuje se: { $name }
# …or does not.
together-lock-title-one-close = Aktualizuje se: { $name }
together-lock-sub = Dokud aktualizace neskončí, nelze Gasho používat. Relace běží dál.
together-lock-leaving = Aplikace se znovu otevírá ve verzi { $version }…
together-lock-failed = Něco se nepodařilo aktualizovat na { $version }
together-lock-failed-sub = { $count ->
    [one] { $count } zůstává na předchozí verzi
    [few] { $count } zůstávají na předchozí verzi
   *[other] { $count } zůstává na předchozí verzi
}
together-lock-ready = Verze { $version } je připravená
together-lock-ready-sub = Když aplikaci znovu otevřete, neodeslaný text se ztratí.
together-lock-ready-sub-files = Když aplikaci znovu otevřete, neodeslaný text a neuložené změny v souborech se ztratí.
together-lock-done = Aktualizováno na { $version }
together-lock-later = Později
together-lock-reopen = Znovu otevřít
together-lock-close = Zavřít

## A line of the panel: the step one update is at

together-step-starting = Zahajuje se aktualizace
together-step-install = Instaluje se nová verze
together-step-check = Ověřuje se, že novou verzi lze spustit
together-step-check-hub = Ověřuje se, že novou verzi lze spustit a že otevře databázi
together-step-wait = Čeká se na odeslání promptů ve frontě
together-step-drain = Čeká se na dokončení probíhajících příkazů
together-step-restart = Přepíná se a restartuje
together-step-restart-hub = Přepíná se a restartuje
together-step-trial = Zkouší se nová verze
# A step this version of the app does not know.
together-step-other = Probíhá
together-step-download = Stahuje se verze { $version } ({ $percent } %)
together-step-checking = Ověřuje se verze { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Čeká se na dokončení ostatních aktualizací
together-step-ready = Verze { $version } je připravená
together-step-leaving = Aplikace se znovu otevírá ve verzi { $version }…
together-step-done = Aktualizováno

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Aktualizace na { $version } se nezdařila ({ $error }). Nic se nezměnilo.
together-failed-plain = Aktualizace na { $version } se nezdařila. Nic se nezměnilo.
together-rolled-back = Verze { $from } se nespustila, takže se automaticky vrátila verze { $to }.
together-timed-out = Aktualizace na { $version } neskončila ani po 10 minutách, takže se na ni přestalo čekat.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Aktualizaci na { $version } se nepodařilo zahájit. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Nyní je k dispozici { $version }. Aktualizujte znovu.
together-not-answered = Nepřišla žádná odezva.
together-gone = Aktualizace se nezdařila, protože registrace byla zrušena.

## A Senju's card

# In its 「…」.
together-senju-update = Aktualizovat na { $version }
together-senju-cannot = Z Gasho nelze aktualizovat.
