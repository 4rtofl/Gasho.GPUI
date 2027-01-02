# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Nastavení
settings-none-found = Žádné odpovídající nastavení.
settings-agents-heading = Výchozí pro nové relace
settings-agents = Agenti

## 一般

settings-general = Obecné
settings-general-value-on = Ctrl+Enter odesílá: zapnuto
settings-general-value-off = Ctrl+Enter odesílá: vypnuto
settings-general-words = odesílat pomocí Ctrl+Enter nový řádek konec řádku Return

settings-ctrl-enter-send = Odesílat pomocí Ctrl+Enter
settings-ctrl-enter-send-description = Když je zapnuto, Enter v poli pro zprávu vloží nový řádek a Ctrl+Enter (v macOS ⌘+Enter) zprávu odešle. Když je vypnuto, Enter zprávu odešle a Shift+Enter vloží nový řádek. Toto nastavení platí jen pro toto zařízení.
settings-ctrl-enter-send-not-saved = Způsob odesílání zpráv se nepodařilo uložit. { $error }

## 表示

settings-display = Zobrazení
settings-display-value = Text konverzace { $size } px
settings-display-words = velikost textu konverzace písmo ukázka obnovit výchozí

settings-theme = Motiv
settings-theme-description = Barvy celé obrazovky. Dokud si nevyberete motiv, použijí se barvy zapnutého pluginu s motivem. Toto nastavení platí jen pro toto zařízení.
settings-theme-gasho = Gasho (výchozí)
settings-theme-light = Světlý
settings-theme-not-saved = Motiv se nepodařilo uložit. { $error }
settings-theme-plugin-note = Motiv si můžete vybrat v Nastavení v části „Zobrazení“.
settings-theme-words = motiv barevné schéma barvy

settings-island-header = Zobrazit záhlaví jako Dynamic Island
settings-island-header-description = Záhlaví na obrazovce relace se vznáší nad konverzací jako Dynamic Island. Obvykle je sbalené a otevře se, když na něj najedete ukazatelem. Toto nastavení platí jen pro toto zařízení.
settings-island-header-not-saved = Nastavení záhlaví se nepodařilo uložit. { $error }

settings-text-size = Velikost textu konverzace
settings-text-size-description = Text konverzace na obrazovce relace. Pole pro zprávu se nemění. Toto nastavení platí jen pro toto zařízení.
settings-text-size-description-plugins = Text konverzace na obrazovce relace a text, který čtete na obrazovkách pluginů. Pole pro zprávu a tlačítka se nemění. Toto nastavení platí jen pro toto zařízení.
settings-text-size-standard = { " " }(výchozí)
settings-text-size-reset = Obnovit výchozí
settings-text-size-smaller = Zmenšit
settings-text-size-larger = Zvětšit
settings-text-size-sample = Ukázka
settings-text-size-not-saved = Velikost textu se nepodařilo uložit. { $error }

settings-sample-request = Přihlašovací tlačítko někdy nejde stisknout. Zjisti proč a oprav to
settings-sample-cause = Příčinou byla podmínka, která tlačítko vypíná. E-mailová adresa s **mezerami** na začátku nebo na konci se vyhodnotila jako neplatná.
settings-sample-trimmed = Mezery na začátku a na konci adresy se teď před kontrolou odstraní
settings-sample-tested = Přidán test pro `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = Popis: { $title }

## 通知

settings-notifications = Oznámení
settings-notifications-on = { $count ->
    [one] Zapnuto · { $count } druh
    [few] Zapnuto · { $count } druhy
   *[other] Zapnuto · { $count } druhů
}
settings-notifications-off = Vypnuto
settings-notifications-words = zvoneček oznámení na ploše upozorňovat na tomto zařízení oznámení na obrazovce Domů hotovo čeká na vás připraveno na prompt chyba

settings-notify = Upozorňovat na tomto zařízení
settings-notify-description = Když Gasho běží, systémová oznámení ukazují jen název relace a druh oznámení, nikdy obsah konverzace. Dokud je Gasho v popředí, na tomto zařízení se neupozorňuje. Toto nastavení platí jen pro toto zařízení.
settings-notify-choose = Po zapnutí si můžete vybrat, na co chcete upozorňovat.
settings-notify-not-saved = Nastavení oznámení se nepodařilo uložit. { $error }
settings-notify-not-shown = Na tomto zařízení se nepodařilo zobrazit oznámení: { $why }

settings-home-notify = Oznámení na obrazovce Domů
settings-home-notify-description = Druhy, které se objeví v seznamu na obrazovce Domů, v čísle vedle „Domů“ a na zvonečcích v bočním panelu a na kartách. Oznámení druhů, které vypnete, se dál uchovávají. O tom, která dorazí na toto zařízení, rozhoduje „Upozorňovat na tomto zařízení“. Na všech zařízeních stejné.

settings-notify-done = Hotovo
settings-notify-done-note = Když agent dokončí odpověď
settings-notify-permission = Čeká na vás
settings-notify-permission-note = Když žádost o povolení, otázka nebo plán potřebuje vaši odpověď
settings-notify-idle = Připraveno na prompt
settings-notify-idle-note = Když po odpovědi chvíli nepřijde žádný vstup
settings-notify-error = Chyba
settings-notify-error-note = Když se relace zastaví kvůli chybě

## The agents' defaults

settings-agent-default = Výchozí pro { $agent }
settings-no-effort = Bez Effort
settings-claude-words = výchozí agent výchozí model výchozí Effort Opus Fable Sonnet Haiku
settings-agent-words = výchozí agent model Effort
settings-qwen-words = výchozí agent model Effort bez přemýšlení
settings-defaults-words = výchozí agent model Effort ceny

settings-default-agent = Nastavit jako výchozího agenta
settings-default-agent-claude = Tlačítko „+“ spouští Claude Code. Vypne se, když nastavíte jako výchozího jiného agenta. Na všech zařízeních stejné.
settings-default-agent-other = Tlačítko „+“ spouští { $agent }, nebo Claude Code na pracovním serveru, který { $agent } použít nemůže. Vypnutím se vrátíte ke Claude Code. Na všech zařízeních stejné.
settings-defaults-agent = Výchozí agent
settings-defaults-agent-description = Agent, kterého spouští tlačítko „+“. Na pracovním serveru, který vybraného agenta použít nemůže, se spustí Claude Code. Na všech zařízeních stejné.
settings-defaults-claude-description = Model a Effort pro nové relace Claude Code, ať už spuštěné z obrazovky, z pluginu, nebo příkazem gasho-daemon session launch. Pokud model daný Effort nemá, relace se spustí s nejbližším, který má. Po spuštění můžete model i Effort relace přepnout v poli pro zprávu. Nepoužijí se, když relaci znovu otevřete nebo vytvoříte její fork. Na všech zařízeních stejné.
settings-defaults-pick-model = Vybrat model
settings-defaults-models = Modely agenta { $agent }
settings-defaults-price = Vstup ${ $input } · výstup ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = Model pro nové relace Claude Code, ať už spuštěné z obrazovky, z pluginu, nebo příkazem gasho-daemon session launch. Po spuštění můžete model relace přepnout v poli pro zprávu. Nepoužije se, když relaci znovu otevřete nebo vytvoříte její fork. Na všech zařízeních stejné.
settings-claude-effort-description = Effort pro nové relace Claude Code. Pokud ho model nemá, relace se spustí s nejbližším, který má. Nepoužije se, když relaci znovu otevřete nebo vytvoříte její fork. Na všech zařízeních stejné.
settings-agent-model-description = Model a Effort pro nové relace agenta { $agent }, ať už spuštěné z obrazovky, z pluginu, nebo příkazem gasho-daemon session launch. Pokud { $agent } na pracovním serveru některý z nich nemá, relace se spustí bez něj a na obrazovce se to uvede. Nepoužijí se, když relaci znovu otevřete nebo vytvoříte její fork. Na všech zařízeních stejné.
settings-agent-model-description-near = Model a Effort pro nové relace agenta { $agent }, ať už spuštěné z obrazovky, z pluginu, nebo příkazem gasho-daemon session launch. Pokud { $agent } na pracovním serveru model nemá, relace se spustí bez něj. Pokud model nemá daný Effort, použije se nejbližší. V obou případech se to uvede na obrazovce. Nepoužijí se, když relaci znovu otevřete nebo vytvoříte její fork. Na všech zařízeních stejné.

settings-model-own = Podle nastavení agenta { $agent } na pracovním serveru
settings-model-not-listed = Není v seznamu
settings-model-not-anywhere = Není v seznamu žádného pracovního serveru
settings-model-not-on-pro = V plánu Pro není k dispozici
settings-more-models = Další modely
settings-no-fable-on-pro = Na pracovním serveru s plánem Pro nelze používat Fable. I když je Fable výchozí model, relace se tam spustí s výchozím modelem Claude Code.
settings-no-models-yet = Otevřete relaci agenta { $agent } a budete tu moct vybírat z jeho modelů.

settings-claude-effort-own = Spustí se podle nastavení Claude Code na pracovním serveru (effortLevel).
settings-agent-effort-own = Spustí se podle nastavení agenta { $agent }.
settings-model-without-effort = { $model } nemá úrovně Effort.
settings-effort-none = Bez přemýšlení
settings-effort-none-note = Odpovídá bez přemýšlení
settings-effort-minimal-note = Odpovídá téměř bez přemýšlení
settings-effort-ultra-note = Přemýšlí nejdéle a práci si sám rozdělí

settings-default-model-gone = Výchozí model „{ $model }“ není v seznamu agenta { $agent } na žádném pracovním serveru. Relace se místo něj spustí s výchozím modelem agenta { $agent }.
settings-default-effort-without = { $model } nemá úrovně Effort. Relace se spustí bez výchozího Effort „{ $effort }“.
settings-default-effort-near = { $model } nemá výchozí Effort „{ $effort }“. Relace se spustí s nejbližším, který má.
settings-default-effort-not-on-model = Výchozí Effort „{ $effort }“ nelze s modelem { $model } použít. Relace se místo něj spustí s výchozím Effort agenta { $agent }.
settings-default-effort-not-on-any = Výchozí Effort „{ $effort }“ nelze použít se žádným modelem agenta { $agent }. Relace se místo něj spustí s výchozím Effort agenta { $agent }.

## サイドバー

settings-sidebar = Boční panel
settings-sidebar-value-no-headings = Žádné sekce worktree
settings-sidebar-value-headings = { $count ->
    [one] { $count } sekce worktree
    [few] { $count } sekce worktree
   *[other] { $count } sekcí worktree
}
settings-sidebar-value-items = { $count ->
    [one] { $count } položka · skryto { $hidden }
    [few] { $count } položky · skryto { $hidden }
   *[other] { $count } položek · skryto { $hidden }
}
settings-sidebar-words = sekce worktree vlastní stavy položky bočního panelu změnit pořadí další nástroje obnovit původní pořadí

settings-item-look = Zobrazení položek bočního panelu
settings-item-look-description = Jak se zobrazují položky v horní části bočního panelu, od „Domů“ po „Nastavení“. Toto nastavení platí jen pro toto zařízení.
settings-item-look-names = S názvy
settings-item-look-standard = (výchozí)
settings-item-look-tiles = Jen ikony
settings-item-look-not-saved = Zobrazení položek bočního panelu se nepodařilo uložit. { $error }
settings-item-look-words = zobrazení položek bočního panelu s názvy jen ikony dlaždice

settings-items = Položky bočního panelu
settings-items-description = Pořadí změníte přetažením nebo pomocí ↑↓. Když vypnete položku přidanou pluginem, skryje se z bočního panelu, ale dál ji otevřete přes „Další nástroje“ nad „Nastavení“. Na všech zařízeních stejné.
settings-items-reset = Obnovit původní pořadí
settings-items-drag = Přetažením změníte pořadí
settings-items-show = Zobrazit { $item } v bočním panelu
settings-items-of-gasho = Součást Gasho
settings-items-of-plugin = Plugin { $plugin }
settings-items-of-plugin-hidden = Plugin { $plugin } · V části „Další nástroje“
settings-items-more = Další nástroje
settings-items-more-holds = { $count ->
    [one] Obsahuje { $count } skrytou položku. Vždy nad „Nastavení“
    [few] Obsahuje { $count } skryté položky. Vždy nad „Nastavení“
   *[other] Obsahuje { $count } skrytých položek. Vždy nad „Nastavení“
}
settings-items-more-empty = Zobrazí se, jen když jsou některé položky skryté
settings-items-last = Vždy na konci

settings-headings = Sekce worktree
settings-headings-description = Sekce, do kterých boční panel řadí worktree při seskupení „Vlastní stavy“. Chcete-li je vidět v tomto pořadí, otevřete nabídku ▤ u seznamu worktree v bočním panelu a zvolte seskupení „Vlastní stavy“. Worktree zařadíte tak, že ho přetáhnete na sekci. Worktree, které jste do žádné sekce nezařadili, a ty, jejichž sekce byla smazána, jsou na konci v části „Ostatní“. Sekce i worktree v nich jsou na všech zařízeních stejné.
settings-headings-count = { $count ->
    [one] { $count } sekce
    [few] { $count } sekce
   *[other] { $count } sekcí
}
settings-headings-none = Zatím žádné sekce. Všechny worktree jsou v části „Ostatní“.
settings-headings-add = Přidat sekci
settings-headings-delete = Smazat
settings-headings-too-long = Název sekce může mít nejvýše { $max } znaků.
settings-move-up = Posunout nahoru
settings-move-down = Posunout dolů

## プラグイン

settings-plugins = Pluginy
settings-plugins-words = nastavení pluginů
settings-orchestration-words = orchestrátor role modely pro role kandidáti Effort přidat roli limit téměř vyčerpaný limity silné stránky modelů obnovit výchozí

## バージョン

settings-versions = Verze
settings-versions-words = verze gasho-hub gasho-daemon gasho-gpui API pluginů kopírovat aktualizovat
settings-versions-hub = Server Gasho (gasho-hub)
settings-versions-build = Sestavení aplikace
settings-versions-plugin-api = API pluginů
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API pluginů { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Kopírovat verze
settings-versions-copied = Zkopírováno
settings-versions-update = Lze aktualizovat na { $version }
settings-versions-newer = Vyšla verze { $version }
settings-versions-open-updates = Otevřít aktualizace na obrazovce Zařízení

## ログ

settings-logs = Logy
settings-logs-words = log záznam chyba varování export
settings-logs-source = Zobrazený log
settings-logs-level = Úroveň
settings-logs-level-all = Všechny úrovně
settings-logs-level-info = Informace a vyšší
settings-logs-level-warn = Varování a vyšší
settings-logs-level-error = Jen chyby
settings-logs-since = První den
settings-logs-since-all = Od začátku
settings-logs-since-day = Od: { $day }
settings-logs-until = Poslední den
settings-logs-until-all = Po nejnovější
settings-logs-until-day = Do: { $day }
settings-logs-search = Filtrovat podle slov
settings-logs-refresh = Načíst znovu
settings-logs-export = Exportovat
settings-logs-offline = Log nelze načíst, protože chybí připojení.
settings-logs-outdated = Log půjde číst po aktualizaci: { $programs }
settings-logs-off = Ukládání logu je v nastavení vypnuté.
settings-logs-unreadable = Log se nepodařilo načíst.
settings-logs-no-answer = Nepřišla žádná odpověď.
settings-logs-none = Žádné řádky neodpovídají.
settings-logs-empty = Zatím žádné logy.
settings-logs-end = Žádné starší logy.
settings-logs-searched = Zatím žádné odpovídající řádky.
settings-logs-search-on = Hledat dál
settings-logs-skipped = Řádky, které nešlo načíst: { $count }
settings-logs-saved = Uloženo: { $file }
settings-logs-not-saved = Uložení se nezdařilo: { $error }

## モニタ

settings-monitor = Monitor
settings-monitor-words = hardware monitor CPU GPU paměť disk síť zátěž využití
settings-monitor-every = Aktualizace každé 2 sekundy
settings-monitor-outdated = Hodnoty se zobrazí po aktualizaci gasho-daemon a serveru Gasho.
settings-monitor-outdated-direct = Hodnoty se zobrazí po aktualizaci gasho-daemon.
settings-monitor-behind = Když je okno za jiným oknem, aktualizace je pozastavená.
settings-monitor-stopped = Aktualizace se zastavila.
settings-monitor-cores = { $count ->
    [one] { $count } jádro
    [few] { $count } jádra
   *[other] { $count } jader
}
settings-monitor-load = Zátěž { $load }
settings-monitor-disk = Disk
settings-monitor-network = Síť
settings-monitor-read = Čtení { $speed }
settings-monitor-written = Zápis { $speed }
settings-monitor-received = Příjem { $speed }
settings-monitor-sent = Odesílání { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = Maximum { $speed }
settings-monitor-graph = Posledních 5 minut: { $values }
settings-monitor-range = { $low } až { $high }
settings-monitor-gpus-unreadable = Hodnoty GPU nelze načíst
settings-monitor-no-gpu = Žádné GPU
settings-monitor-gpu-driver = Využití nelze načíst, protože nvidia-smi není k dispozici
settings-monitor-gpu-permission = Využití nelze bez oprávnění načíst
settings-monitor-gpu-unsupported = Využití tohoto GPU nelze načíst
settings-monitor-unreadable = Nelze načíst
settings-monitor-disk-space-unreadable = Obsazené místo nelze načíst
settings-monitor-disk-speed-unreadable = Rychlost čtení a zápisu nelze načíst

## Errors

settings-file-missing = Soubor nastavení nebyl nalezen.
settings-not-saved = Uložení se nezdařilo: { $error }
settings-refused = Server Gasho změnu odmítl.
settings-no-answer = Nepřišla žádná odpověď.
