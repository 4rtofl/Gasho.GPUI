# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Pluginy
plugins-search = Hledat podle názvu nebo funkce
plugins-tab-installed = Nainstalované
plugins-tab-find = Procházet
plugins-tab-updates = Aktualizace
plugins-none-match = Neodpovídá žádný plugin.
plugins-none-to-update = Nejsou žádné pluginy k aktualizaci.
plugins-none-installed = Zatím nejsou nainstalované žádné pluginy.
plugins-no-catalog = Katalog GashoPlugins není k dispozici.
plugins-catalog-loading = Načítá se katalog…
plugins-catalog-empty = V GashoPlugins nejsou žádné pluginy.
plugins-catalog-not-loaded = Katalog se zatím nenačetl.
plugins-on-server = Pluginy nainstalované na serveru Gasho.
plugins-catalog-failed = Katalog se nepodařilo načíst: { $why }

## Updating them all

plugins-update-all = Aktualizovat vše ({ $count })
plugins-updating-all = Aktualizuje se ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Aktualizovat { $count } plugin?
    [few] Aktualizovat { $count } pluginy?
   *[other] Aktualizovat { $count } pluginů?
}
plugins-update-all-how = Nové verze se jedna po druhé stáhnou z GashoPlugins a nahradí ty stávající. Každá začne hned fungovat na otevřených obrazovkách i v gasho-daemon.
plugins-update-all-failed-one = Plugin, který se nepodaří aktualizovat, zůstane beze změny a pokračuje se dalšími.
plugins-update-all-leaving = Pokud tuto obrazovku opustíte, aktualizace právě zpracovávaného pluginu se dokončí, ale další pluginy se už neaktualizují.
plugins-confirm-update = Aktualizovat

## A card and its button

plugins-actions = { $count ->
    [one] { $count } akce
    [few] { $count } akce
   *[other] { $count } akcí
}
plugins-asks = Co po Gasho požaduje
plugins-runs = Příkazy, které spouští
plugins-install = Nainstalovat
plugins-installing = Instaluje se…
plugins-installed = Nainstalováno
plugins-is-installed = Nainstalováno
plugins-update = Aktualizovat
plugins-updating = Aktualizuje se…
plugins-updated = Aktualizováno

## What a plugin may do, one to a line

plugins-may-input = Odesílat zprávy do relací
plugins-may-launch = Spouštět relace
plugins-may-remove-session = Mazat relace
plugins-may-remove-worktree = Mazat worktree
plugins-may-notification = Dostávat oznámení o relacích
plugins-may-terminal = Otevírat terminály
plugins-may-process = Spouštět příkazy
plugins-may-github-read = Číst data z GitHubu
plugins-may-github-write = Zapisovat na GitHub
plugins-may-files-read = Číst soubory v repozitářích
plugins-may-session-read = Číst konverzace v relacích
plugins-may-session-ask = Klást otázky v kopii relace
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Oprávnění: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Na pracovním serveru neběží.
plugins-old-daemon = Některý pracovní server má starý gasho-daemon.
plugins-old-daemons = gasho-daemon je příliš starý ({ $servers }), takže tam tato verze nepoběží. Nejdřív aktualizujte gasho-daemon.
plugins-old-daemons-of-all = gasho-daemon je příliš starý ({ $servers }), takže tam nepoběží nové verze těchto pluginů: { $plugins }. Nejdřív aktualizujte gasho-daemon.
plugins-not-in-catalog = Není v katalogu GashoPlugins.
plugins-absorbed = Teď je součástí Gasho. Plugin odeberte.
plugins-two-themes = Jsou zapnuté dva nebo více motivů a používá se { $theme }. Ty, které nepoužíváte, vypněte.
plugins-version-needs-api = Verze { $version } vyžaduje API { $api }.
plugins-needs-api = V tomto Gasho nefunguje (vyžaduje API pluginů { $api }).
plugins-disabled = Je vypnutý.
plugins-in-development = Ve vývoji (propojený ze složky)
plugins-web-part = To, co přidává na obrazovky, v desktopové aplikaci neběží (použijte Gasho v prohlížeči).
plugins-component-views = To, co přidává na obrazovky, v tomto Gasho neběží (funguje v Gasho Canary).

## Its detail

plugins-asks-nothing = Nepracuje s relacemi ani s worktree
plugins-where = Kde běží
plugins-where-everywhere = V aplikaci a na všech pracovních serverech
plugins-where-app = Jen v aplikaci
plugins-where-hub = V aplikaci a na serveru Gasho
plugins-where-hub-and-everywhere = V aplikaci, na serveru Gasho a na všech pracovních serverech
plugins-where-unknown = Může běžet i mimo aplikaci
plugins-open-settings = Otevřít nastavení tohoto pluginu
plugins-enabled-at-once = Po instalaci se hned zapne.
plugins-detail-installing = Instaluje se…
plugins-detail-updating = Aktualizuje se…
plugins-detail-changing = Mění se…
plugins-update-to = Aktualizovat na v{ $version }
plugins-enable = Zapnout
plugins-disable = Vypnout
plugins-remove = Odebrat
plugins-remove-link = Odebrat (smazat propojení)
plugins-disabled-everywhere = Je vypnutý, takže neběží na žádném pracovním serveru.
plugins-no-working-servers = Zatím nejsou zaregistrované žádné pracovní servery.

## How its part on a working server stands

plugins-state-running = Běží
plugins-state-stopped = Spouští se
plugins-state-off = Vypnuto
plugins-state-old = gasho-daemon je zastaralý
plugins-state-failed = Selhalo

## Before it is installed

plugins-install-ask = Nainstalovat { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Po instalaci se hned zapne. Pluginy běží se stejnými oprávněními jako vlastní obrazovky Gasho.
plugins-install-servers = Část pro pracovní servery poběží na všech, včetně těch, které zaregistrujete později.

## Removing it, with 元に戻す

plugins-removed = Odebráno: { $name }
plugins-restored = Obnoveno: { $name }

## Its settings

plugins-setting-shared = Společné pro všechna zařízení
plugins-not-a-number = Zadejte číslo.

## Errors

plugins-not-installed-now = Instalace se nezdařila.
plugins-not-updated = Aktualizace se nezdařila.
plugins-not-updated-to = Aktualizace na { $version } se nezdařila.
plugins-not-removed = Odebrání se nezdařilo.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Plugin není nainstalovaný.
plugins-is-disabled = Plugin je vypnutý.
plugins-api-unsupported = Tato verze API pluginů není podporovaná.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Tento plugin nemá žádnou komponentu, která běží v aplikaci (app).
plugins-part-newer-api = Toto Gasho umí spouštět část „app“ jen u pluginů pro API { $api } nebo starší (tento plugin je pro { $wanted }).
plugins-part-disabled = Plugin { $name } je vypnutý.
plugins-part-unavailable = Na tomto počítači nelze část „app“ spustit.
plugins-part-not-here = Na této obrazovce nelze část „app“ pluginů spustit.
plugins-part-no-wasmtime = Nepodařilo se připravit wasmtime: { $error }
plugins-part-no-thread = Nelze spustit vlákno pluginu: { $error }
plugins-part-no-runtime = Nelze připravit běhové prostředí pluginu: { $error }
plugins-part-stopped = Plugin se zastavil.
plugins-part-panicked = Plugin byl zastaven, protože při jeho běhu nastal problém v Gasho.
plugins-part-failed = Něco se nepovedlo. Podrobnosti najdete v logu Gasho.
plugins-component-wrong-shape = Komponenta nemá správnou podobu: { $error }
plugins-component-too-large = Komponenta je příliš velká ({ $size } B).
plugins-component-unread = Komponentu se nepodařilo přečíst: { $error }
plugins-call-no-answer = Server Gasho neodpověděl.
plugins-call-not-sent = Odeslání na server Gasho se nezdařilo.
plugins-call-bad-json = Hodnota není JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Toto zobrazení už neexistuje. Otevřete ho znovu.
plugins-view-unknown-part = Tato verze Gasho neumí tento prvek zobrazit
plugins-view-bad-tree = Strom zobrazení nemá správnou podobu.
plugins-view-no-part = Část pluginu, která toto zobrazení vykresluje, teď neběží.
plugins-view-starting = Spouští se…
plugins-view-old-daemon = gasho-daemon na tomto pracovním serveru je na spuštění tohoto pluginu příliš starý. Aktualizujte gasho-daemon.
plugins-view-part-failed = Plugin se nepodařilo spustit.
plugins-view-server-missing = Pracovní server pro toto zobrazení nelze najít.
plugins-view-server-offline = Chybí připojení k pracovnímu serveru { $server }, takže toto zobrazení nelze vykreslit.
plugins-view-unusable = Toto zobrazení nelze vykreslit, protože plugin { $plugin } nelze na pracovním serveru { $server } používat ({ $why }).
plugins-view-why-old = verze, která tam běží, ho neumí vykreslit
plugins-view-why-not-there = není tam nainstalovaný
plugins-view-too-many = Je otevřeno příliš mnoho zobrazení pluginů. Zavřete ostatní.
plugins-view-timed-out = Trvalo to příliš dlouho, proto bylo zpracování zastaveno.
plugins-view-offline = Pracovní server je offline. Až se připojí, můžete pokračovat tam, kde jste skončili.
plugins-view-still-loading = Zobrazení se načítá. Chvíli počkejte a zkuste to znovu.
plugins-view-not-sent-why = Odeslání se nezdařilo. { $why }
plugins-view-hub-lost-unsent = Odeslání se nezdařilo: spojení se serverem Gasho se přerušilo.
plugins-view-server-lost = Spojení s pracovním serverem se přerušilo, takže výsledek není známý.
plugins-view-server-lost-unsent = Odeslání se nezdařilo: spojení s pracovním serverem se přerušilo.
plugins-view-part-lost = Plugin se zastavil, takže výsledek není známý.
plugins-view-part-lost-unsent = Odeslání se nezdařilo: plugin se zastavil.
plugins-view-no-terminal = Terminál této relace není otevřený.
plugins-number-between = Zadejte číslo od { $min } do { $max }.
plugins-number-at-least = Zadejte číslo { $min } nebo vyšší.
plugins-number-at-most = Zadejte číslo { $max } nebo nižší.
plugins-view-board-keys = Přesouvejte šipkami a položte klávesou Enter. Esc vrátí na původní místo.
plugins-view-menu = Nabídka
plugins-view-details = Podrobnosti
plugins-view-pick = Vybrat
plugins-view-choose = Vyberte možnost
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Odebrat: { $name }
plugins-view-lines-before = { $count ->
    [one] Zobrazit { $count } předchozí řádek
    [few] Zobrazit { $count } předchozí řádky
   *[other] Zobrazit { $count } předchozích řádků
}
plugins-view-lines-after = { $count ->
    [one] Zobrazit ještě { $count } řádek
    [few] Zobrazit ještě { $count } řádky
   *[other] Zobrazit ještě { $count } řádků
}
plugins-view-bad-image = Tento formát nelze přečíst
plugins-view-filter = Filtrovat
plugins-view-create = Vytvořit „{ $name }“
plugins-view-picker-loading = Načítá se…
plugins-view-picker-none = Nic nenalezeno.
plugins-view-picker-more = Jsou tu i další. Pokračujte v psaní názvu.
plugins-view-picker-apply = Použít
plugins-view-unknown-server = Neznámý pracovní server: { $server }.
plugins-view-no-session = Tuto relaci ({ $id }) nelze najít. Buď skončila, nebo není připojený gasho-daemon na jejím pracovním serveru.
plugins-view-no-worktree = Tento worktree ({ $path }) nelze najít.
plugins-view-one-talk = V jednom zobrazení může být jen jedna konverzace.
plugins-view-not-managed = Tato relace se nezobrazuje, protože nebyla spuštěna z Gasho.
plugins-view-may-not-send = Plugin { $plugin } nemá oprávnění odesílat zprávy do relací (permissions v gasho-plugin.json).
plugins-view-talk-unread = Konverzaci se nepodařilo přečíst: { $why }
plugins-view-talk-waits = Čeká na vás. Odpovězte na obrazovce relace.
plugins-view-talk-works = Pracuje…
plugins-no-page = Tato stránka neexistuje.
plugins-no-panel = Tento panel neexistuje.
plugins-no-settings = Obrazovka nastavení neexistuje.
plugins-no-tile = Tato dlaždice neexistuje.
plugins-no-view = Toto zobrazení neexistuje.
plugins-not-on-server = Tento plugin není na serveru Gasho nainstalovaný.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Relaci „{ $session }“ se nepodařilo přesunout ({ $why }).
