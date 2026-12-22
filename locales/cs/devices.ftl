# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Zařízení
devices-machines = Pracovní servery
devices-browsers = Prohlížeče
devices-add-machine = Zaregistrovat pracovní server
devices-add-browser = Zaregistrovat prohlížeč
devices-shown-once-connected = Zobrazí se po připojení k serveru Gasho.
devices-no-machines = Zatím žádné pracovní servery
devices-no-senju = Zatím žádné Senju

## The sentence at the top, and what it offers

devices-see-changes = Zobrazit změny
devices-update-all = Aktualizovat vše ({ $count })
devices-updating-all = Aktualizuje se ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = Aktualizuje se na { $version }
devices-lost-machine = { $name } neodpovídá
devices-lost-machine-latin = { $name } neodpovídá
devices-lost-machine-since = Od restartu uplynuly více než 2 minuty
devices-lost-hub = Server Gasho neodpovídá
devices-lost-hub-since = Od restartu uplynuly více než 2 minuty
devices-offline = Chybí připojení k serveru Gasho
devices-offline-note = Aktuální stav se zobrazí po obnovení spojení
devices-some-not-updated = Něco se nepodařilo aktualizovat
devices-some-not-updated-to = Něco se nepodařilo aktualizovat na { $version }
devices-still-previous = { $count ->
    [one] { $count } zůstává na předchozí verzi
    [few] { $count } zůstávají na předchozí verzi
   *[other] { $count } zůstává na předchozí verzi
}
devices-not-logged-in = { $agent }: nepřihlášeno
devices-not-logged-in-note = Na pracovním serveru { $machine } nelze používat { $agent }
devices-db-failing = Server Gasho nemůže zapisovat do databáze
devices-db-failing-note = Události, oznámení a akce se mezitím nezaznamenávají
devices-checking = Zjišťují se nejnovější verze
devices-update-out = K dispozici je { $version }
devices-can-update = Lze aktualizovat: { $names }
devices-update-by-command = Aktualizujte příkazem přímo na daném počítači: { $names }
devices-machine-count = { $count ->
    [one] { $count } pracovní server
    [few] { $count } pracovní servery
   *[other] { $count } pracovních serverů
}
devices-updated-to = Aktualizováno na { $version }
devices-does-not-check = Tento server Gasho nezjišťuje nejnovější verze
devices-check-failed = Nejnovější verze se nepodařilo zjistit
devices-latest-unknown = Nejnovější verze zatím nejsou známé
devices-all-latest = Vše je aktuální
devices-checked = Zkontrolováno { $ago }
devices-check-now = Zkontrolovat teď

## The steps of an update

devices-step-install = Instaluje se nová verze
devices-step-check = Ověřuje se, že novou verzi lze spustit
devices-step-wait = Čeká se na odeslání promptů ve frontě
devices-step-restart = Přepíná se a restartuje
devices-step-trial = Zkouší se nová verze
devices-step-unknown = Probíhá
devices-hub-step-check = Ověřuje se, že novou verzi lze spustit a že otevře databázi
devices-hub-step-drain = Čeká se na dokončení probíhajících příkazů
devices-hub-step-restart = Přepíná se a restartuje
devices-hub-step-trial = Zkouší se nová verze (asi 1 minutu; pokud ji nelze spustit, automaticky se vrátí předchozí)
devices-trial = Zkouší se nová verze (pokud ji nelze spustit, automaticky se vrátí předchozí)
devices-trial-for = Zkouší se nová verze (asi { $length }; pokud ji nelze spustit, automaticky se vrátí předchozí)
devices-minutes = { $count ->
    [one] { $count } minutu
    [few] { $count } minuty
   *[other] { $count } minut
}
devices-seconds = { $count ->
    [one] { $count } sekundu
    [few] { $count } sekundy
   *[other] { $count } sekund
}

## The cards

devices-hub-version-unknown = gasho-hub · neznámá verze
devices-version-unknown = neznámá verze
devices-not-connected-yet = Zatím nepřipojeno
devices-this-device = Toto zařízení
devices-last-seen = Poslední připojení
devices-queued = Ve frontě

## What a card says when something is to be done about it

devices-lost-machine-note = Od restartu uplynuly více než 2 minuty a server stále neodpovídá. Podívejte se do logu pracovního serveru.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Od restartu uplynuly více než 2 minuty a server stále neodpovídá. Podívejte se do logu na počítači se serverem Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Tuto verzi nelze aktualizovat z Gasho. Aktualizujte ji jednou tímto příkazem a příště už to půjde z Gasho.
devices-machine-install-to = Tuto verzi nelze z Gasho aktualizovat na { $version }. Aktualizujte ji jednou tímto příkazem a příště už to půjde z Gasho.
devices-hub-install = Tuto verzi nelze aktualizovat z Gasho. Spusťte jednou tento příkaz a příště už to půjde z Gasho.
devices-cannot-update = Z Gasho nelze aktualizovat.
devices-update-failed = Aktualizace na { $version } se nezdařila ({ $ago }). Nic se nezměnilo.
devices-rolled-back = Verze { $from } se nespustila, takže se automaticky vrátila verze { $to } ({ $ago }).
devices-db-failed = Do databáze (hub.db) nelze zapisovat už { $elapsed } (poslední neúspěšný pokus: { $ago }). Obrazovky se dál aktualizují a fungují, ale události, oznámení a akce se mezitím nezaznamenávají. Na počítači se serverem Gasho zkontrolujte volné místo na disku a to, zda lze do hub.db zapisovat.
devices-codex-old = Starší než { $version }, verze ověřená s Gasho
devices-agy-missing = agy nelze najít (přidejte ho do PATH nebo na něj nasměrujte GASHO_AGY_BIN)
devices-agy-needs-hub = Chcete-li ho používat, aktualizujte server Gasho na verzi { $version } nebo novější

## The menu of a card

devices-menu-update = Aktualizovat na { $version }
devices-menu-revert = Vrátit na { $version }
devices-unregister = Zrušit registraci

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Aktualizovat gasho-daemon na pracovním serveru „{ $name }“ na verzi { $version }?
devices-revert-machine-title = Vrátit gasho-daemon na pracovním serveru „{ $name }“ na verzi { $version }?
devices-update-hub-title = Aktualizovat server Gasho na verzi { $version }?
devices-revert-hub-title = Vrátit server Gasho na verzi { $version }?
devices-update-all-title = { $count ->
    [one] Aktualizovat { $count } položku?
    [few] Aktualizovat { $count } položky?
   *[other] Aktualizovat { $count } položek?
}
devices-update-all-title-to = { $count ->
    [one] Aktualizovat { $count } položku na verzi { $version }?
    [few] Aktualizovat { $count } položky na verzi { $version }?
   *[other] Aktualizovat { $count } položek na verzi { $version }?
}
devices-update-run = Aktualizovat
devices-revert-run = Vrátit
devices-update-starting = Zahajuje se…
devices-changes-since = Zobrazit na GitHubu změny od verze { $version }
devices-changes-tip = Zobrazit změny na GitHubu
devices-machine-switches = Přepne na verzi { $version }, která už je nainstalovaná, a restartuje gasho-daemon.
devices-machine-installs = Nainstaluje verzi { $version }, ověří, že ji lze spustit, a pak na ni přepne a restartuje gasho-daemon. Pokud se to nepodaří, nic se nezmění.
devices-machine-restart = Relace běží dál. Během restartu (asi 10 sekund) Gasho z tohoto pracovního serveru nic nedostává.
devices-machine-goes-back = Pokud se nová verze nespustí správně (nevydrží běžet { $length }), automaticky se vrátí předchozí.
devices-inputs-wait = { $count ->
    [one] { $count } prompt čeká na odeslání. Přepnutí proběhne, až se odešle. Pokud bude čekat i po 5 minutách, aktualizace se zruší.
    [few] { $count } prompty čekají na odeslání. Přepnutí proběhne, až se odešlou. Pokud budou některé čekat i po 5 minutách, aktualizace se zruší.
   *[other] { $count } promptů čeká na odeslání. Přepnutí proběhne, až se odešlou. Pokud budou některé čekat i po 5 minutách, aktualizace se zruší.
}
devices-inputs-wait-one = { $count ->
    [one] { $count } prompt čeká na odeslání. Přepnutí proběhne, až se odešle. Pokud bude čekat i po 5 minutách, aktualizace tohoto pracovního serveru se zruší.
    [few] { $count } prompty čekají na odeslání. Přepnutí proběhne, až se odešlou. Pokud budou některé čekat i po 5 minutách, aktualizace tohoto pracovního serveru se zruší.
   *[other] { $count } promptů čeká na odeslání. Přepnutí proběhne, až se odešlou. Pokud budou některé čekat i po 5 minutách, aktualizace tohoto pracovního serveru se zruší.
}
devices-requests-wait = { $count ->
    [one] { $count } žádost o povolení čeká. Po restartu na ni z Gasho nepůjde odpovědět, proto na ni odpovězte v terminálu nebo v oficiální aplikaci.
    [few] { $count } žádosti o povolení čekají. Po restartu na ně z Gasho nepůjde odpovědět, proto na ně odpovězte v terminálu nebo v oficiální aplikaci.
   *[other] { $count } žádostí o povolení čeká. Po restartu na ně z Gasho nepůjde odpovědět, proto na ně odpovězte v terminálu nebo v oficiální aplikaci.
}
devices-hub-switches = Přepne na verzi { $version }, která už je nainstalovaná, a restartuje server Gasho.
devices-hub-installs = Nainstaluje verzi { $version }, ověří, že ji lze spustit a že otevře databázi (její kopii), a pak na ni přepne a restartuje server Gasho. Pokud se to nepodaří, nic se nezmění.
devices-hub-drains = Před restartem se čeká na dokončení probíhajících příkazů (odesílání do relace, spuštění relace, přidání pluginu apod.). Nové příkazy se mezitím nepřijímají, a pokud probíhající neskončí ani po 2 minutách, aktualizace se zruší.
devices-hub-restart = Během restartu (několik sekund) se ke Gasho nelze připojit. Relace na pracovních serverech běží dál.
devices-hub-goes-back = Pokud se nová verze nespustí správně (nevydrží běžet 1 minutu), automaticky se vrátí předchozí.
devices-hub-reloads = Otevřené stránky se po opětovném připojení znovu načtou s novými obrazovkami. Stránka s rozepsanou zprávou v poli se před načtením zeptá.
devices-update-all-note = Aktualizují se shora dolů. Relace běží dál. Pokud tuto obrazovku opustíte, zbytek se neaktualizuje.

## Why an update did not go

devices-already-starting = Aktualizace se už zahajuje
devices-start-unconfirmed = Nepodařilo se ověřit, že aktualizace začala.
devices-start-failed = Aktualizaci se nepodařilo zahájit.
devices-start-failed-why = Aktualizaci se nepodařilo zahájit
devices-not-started = Aktualizaci na { $version } se nepodařilo zahájit. { $why }
devices-gave-up = Aktualizace na { $version } neskončila ani po 10 minutách, takže se pokračovalo bez čekání na ni.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Změní název zobrazený v seznamu zařízení a v bočním panelu. Na všech zařízeních je název stejný.
devices-rename-note = Změní název zobrazený v seznamu zařízení. Na všech zařízeních je název stejný.
devices-unregistering = Ruší se registrace…
devices-unregister-this-title = Zrušit registraci tohoto zařízení?
devices-unregister-this-note = Toto je zařízení, které právě používáte („{ $name }“). Po zrušení se vrátíte na obrazovku registrace a Gasho tu nepůjde používat, dokud zařízení znovu nezaregistrujete.
devices-unregister-title = Zrušit registraci { $device }?
devices-unregister-note = Znovu ho půjde používat až po nové registraci.
devices-named = { $kind } „{ $name }“
devices-kind-machine = pracovního serveru
devices-kind-browser = prohlížeče

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Zaregistrovat zařízení
devices-tab-browser = Prohlížeč
devices-tab-machine = Pracovní server
devices-code-new = Získat kód
devices-code-issuing = Získává se kód…
devices-code-failed = Kód se nepodařilo získat.
devices-code-left = Zbývá { $time }
devices-code-expired = Platnost vypršela
devices-code-again = Získat nový kód
devices-register-browser = Na novém zařízení otevřete Gasho a zadejte tento kód.
devices-register-machine = Spusťte tento příkaz na počítači, který chcete zaregistrovat.
devices-register-copy = Kopírovat registrační kód

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Claude Code byl ukončen v { $count } konverzaci. V Gasho ji znovu otevřete z minulých konverzací vlevo od karet.
    [few] Claude Code byl ukončen ve { $count } konverzacích. V Gasho je znovu otevřete z minulých konverzací vlevo od karet.
   *[other] Claude Code byl ukončen v { $count } konverzacích. V Gasho je znovu otevřete z minulých konverzací vlevo od karet.
}
