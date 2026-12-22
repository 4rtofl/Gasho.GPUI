# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Domů
home-server-count = { $count ->
    [one] { $count } pracovní server
    [few] { $count } pracovní servery
   *[other] { $count } pracovních serverů
}
home-session-count = { $count ->
    [one] { $count } relace
    [few] { $count } relace
   *[other] { $count } relací
}
home-new-session = Nová relace
home-reset-order = Obnovit rozložení
home-reset-order-tip = Vrátí dlaždice do původního pořadí
home-order-not-saved = Pořadí dlaždic se nepodařilo uložit. { $error }
home-tile-move = Tažením přesunete (fungují i šipky)

## The numbers at the top

home-busy = Pracuje
home-waiting = Čeká na vás
home-idle = Nečinné
home-sent = Odeslané prompty
home-tokens = Tokeny
home-names-more = { $names } a další ({ $count })
home-names-none = Žádná
home-last-day = Posledních 24 hodin
home-last-day-both = 24 hodin (Claude Code a Codex)
home-last-day-subagents = 24 hodin (včetně subagentů)
home-day-before = Ve srovnání s předchozími 24 hodinami
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Relace
home-sessions-none = Zatím žádné relace spuštěné z Gasho.
home-sessions-loading = Čeká se na seznam…
home-start-session = Spustit relaci
home-show-less = Zobrazit méně
home-show-all = Zobrazit vše ({ $count })
home-queued = { $count } ve frontě
home-session-tokens = { $total } tokenů
home-session-tokens-with = Tokeny, které tato relace zatím spotřebovala (včetně subagentů)
home-session-tokens-without = Tokeny, které tato relace zatím spotřebovala (bez subagentů)
home-cost = ${ $cost }
home-needs-permission = Žádost o povolení
home-needs-answer = Čeká na odpověď
home-waits-for-answer = Čeká, až odpovíte na otázku
home-waits-for-plan = Čeká, až schválíte plán
home-waits = Čeká na vás

## The notifications

home-notifications = Oznámení
home-notifications-count = { " " }({ $count })
home-notifications-spread = Zobrazit vše
home-notifications-stack = Seskupit
home-notifications-read = Vše přečteno
home-notifications-none = Žádná nová oznámení

## The tokens

home-breakdown = Rozpis tokenů (posledních 24 hodin)
home-breakdown-none = Za posledních 24 hodin se nespotřebovaly žádné tokeny.
home-tokens-input = Vstup
home-tokens-output = Výstup
home-tokens-cache-write = Zápis do cache
home-tokens-cache-read = Čtení z cache
home-tokens-cache-read-note = Čtení z cache je dosavadní konverzace, která se pokaždé čte znovu.
home-heatmap = Teplotní mapa tokenů
home-heatmap-loading = Načítá se…
home-heatmap-none = Zatím se nespotřebovaly žádné tokeny. Jakmile je začne spotřebovávat relace spuštěná z Gasho, zobrazí se tu jejich množství po dnech.
home-heatmap-outdated = Žádný gasho-daemon neposílá počty tokenů po dnech. Zobrazí se tu po aktualizaci gasho-daemon.
home-heatmap-note = Dny se počítají podle japonského času. Subagenti jsou započítáni.
home-heatmap-note-both = Dny se počítají podle japonského času. U Claude Code jsou subagenti započítáni, u Codexu ne.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokenů
home-heatmap-less = Méně
home-heatmap-more = Více
home-heatmap-best = Maximum: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } za poslední rok
home-heatmap-months = { $count ->
    [one] { $total } { $unit } za poslední { $count } měsíc
    [few] { $total } { $unit } za poslední { $count } měsíce
   *[other] { $total } { $unit } za posledních { $count } měsíců
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } za poslední { $count } týden
    [few] { $total } { $unit } za poslední { $count } týdny
   *[other] { $total } { $unit } za posledních { $count } týdnů
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] Odeslán { $count } soubor
    [few] Odeslány { $count } soubory
   *[other] Odesláno { $count } souborů
}
home-did-send-prompt = Odeslán prompt
home-did-what = { $did }: { $what }
home-did-allow = Povoleno
home-did-allow-always = Vždy povoleno
home-did-deny = Zamítnuto
home-did-answer = Zodpovězena otázka
home-did-approve = Schválen plán
home-did-revise = Vyžádány změny plánu
home-did-answer-permission = Zodpovězena žádost o povolení
home-did-stop-at-question = Zastaveno bez odpovědi na otázku
home-did-stop-at-plan = Zastaveno bez schválení plánu
home-did-screen = Akce na obrazovce
home-did-screen-times = { $count ->
    [one] { $count } akce na obrazovce
    [few] { $count } akce na obrazovce
   *[other] { $count } akcí na obrazovce
}
home-did-screen-times-on = { $count ->
    [one] { $count } akce na obrazovce · { $device }
    [few] { $count } akce na obrazovce · { $device }
   *[other] { $count } akcí na obrazovce · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } akce na obrazovce · { $device } a další
    [few] { $count } akce na obrazovce · { $device } a další
   *[other] { $count } akcí na obrazovce · { $device } a další
}
home-did-enable-plugin = Zapnut plugin
home-did-disable-plugin = Vypnut plugin
home-did-move-plugin = Změněny pracovní servery pluginu
home-did-set-plugin = Změněno nastavení pluginu
home-did-add-plugin = Přidán plugin
home-did-update-plugin = Aktualizován plugin
home-did-remove-plugin = Odebrán plugin
home-did-update-daemon = Aktualizován gasho-daemon
home-did-open-terminal = Otevřen terminál
home-did-close-terminal = Zavřen terminál
home-did-end-terminal = Ukončen terminál
home-did-create-folder = Vytvořena složka
home-did-start = Spuštěno
home-did-trust-and-start = Potvrzena důvěra a spuštěno
home-did-clone = Naklonováno
home-did-add-repo = Přidán repozitář
home-did-remove-repo = Odebrán repozitář
home-did-create-file = Vytvořen soubor
home-did-save-file = Uložen soubor
home-did-interrupt = Zastavena práce
home-did-stop-task = Zastavena úloha na pozadí
home-did-stop-tasks = Zastaveny všechny úlohy na pozadí
home-did-rename = Přejmenováno
home-did-rename-unnamed = Přejmenována relace
home-did-fork = Vytvořen fork
home-did-fork-unnamed = Vytvořen fork relace
home-did-delete = Smazáno
home-did-delete-unnamed = Smazána relace
home-did-pin = Připnuta karta
home-did-unpin = Odepnuta karta
home-did-end-outside = Ukončena konverzace mimo Gasho
home-did-delete-worktree = Smazán worktree
home-did-delete-worktree-force = Smazán worktree (změny zahozeny)
home-operations = Poslední akce
home-operations-none = Zatím žádné akce.
home-operation-of-plugin = Plugin
home-operation-of-ended = Ukončená relace

## The working servers

home-machines = Pracovní servery
home-machines-none = Nejsou zaregistrované žádné pracovní servery.
home-machine-sessions = { $count ->
    [one] { $count } relace
    [few] { $count } relace
   *[other] { $count } relací
}
home-machine-can-update = { $facts } (lze aktualizovat)
home-machine-offline = Offline · Naposledy připojeno { $when }

## The memory

home-memory = Paměť
home-memory-caution = Pozor
home-memory-warning = Varování
home-memory-unsupported = Nepodporováno
