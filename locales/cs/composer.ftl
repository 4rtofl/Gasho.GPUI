# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Výchozí ({ $model })
composer-model-default-note = Výchozí (doporučený) model Claude Code
composer-model-opus-note = Pro složité úkoly i každodenní práci
composer-model-fable-note = Pro nejtěžší problémy
composer-model-sonnet-note = Efektivní pro jednoduché úkoly
composer-model-haiku-note = Nejrychlejší odpovědi na krátké otázky
composer-model-now = Aktuální model
composer-model-api-note = Model připojení k API (nelze přepnout)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Další modely
composer-switches-on-send = Přepne se při odeslání
composer-switches-on-send-simplify = Přepne se při odeslání (Zjednodušit odpovědi: zapnuto)
composer-switches-on-send-to = Při odeslání se přepne na { $names }
composer-effort-low = Upřednostňuje rychlost
composer-effort-medium = Standardní
composer-effort-high = Přemýšlí důkladně
composer-effort-xhigh = Přemýšlí ještě důkladněji
composer-effort-max = Přemýšlí co nejdůkladněji
composer-effort-and-ultracode = Effort a Ultracode
composer-tools-heading = Nástroje
composer-tools-both = Ultracode a Fast
composer-tools-simplify = Zjednodušit odpovědi
composer-tools-simplify-on = Zjednodušit odpovědi (zapnuto)
composer-tools-goal = Cíl
composer-tools-goal-about = Nastaví další zprávu jako cíl

## The message box

composer-placeholder = Napište prompt pro agenta…
composer-chat-placeholder = Napište zprávu…
composer-read-only = Do této relace nelze z Gasho psát
composer-shell = Shell
composer-shell-tip = Text, který začíná znakem „!“, se spustí jako příkaz shellu v režimu shellu Claude Code
composer-send = Odeslat
composer-send-run = Spustit
composer-send-schedule = Naplánovat
composer-send-stop = Zastavit (Esc)
composer-session-starting = Čeká se na spuštění relace…
composer-session-ended = Tato relace skončila

## The line under the message box

composer-hint-send = { $keys } odešle zprávu
composer-hint-run = { $keys } spustí příkaz shellu
composer-hint-break = { $keys } vloží nový řádek
composer-hint-not-started-here = Tato relace nebyla spuštěna z Gasho, takže do ní nelze nic odeslat
composer-too-long = Zpráva je příliš dlouhá. Může mít nejvýše 20 000 znaků.
composer-waiting-to-send = { $count ->
    [one] { $count } zpráva čeká na odeslání. Odešle se po dokončení práce.
    [few] { $count } zprávy čekají na odeslání. Odešlou se postupně po dokončení práce.
   *[other] { $count } zpráv čeká na odeslání. Odešlou se postupně po dokončení práce.
}
composer-waiting-elsewhere = Na tuto žádost nelze z Gasho odpovědět. Odpovězte v terminálu nebo v oficiální aplikaci.
composer-unsent = Spojení se přerušilo, takže poslední prompt možná nedorazil.
composer-unsent-put-back = Vrátit do pole pro zprávu
composer-unsent-put-back-of = Vrátit do pole pro zprávu (zbývá { $count })
composer-session-no-model = V této relaci nelze přepnout model.
composer-session-no-effort = V této relaci nelze změnit Effort.
composer-session-no-ultracode = V této relaci nelze používat Ultracode.
composer-session-no-fast = V této relaci nelze používat Fast.
composer-model-no-model = Aktuální model nelze přepnout.
composer-model-no-effort = U aktuálního modelu nelze změnit Effort.
composer-model-no-ultracode = S aktuálním modelem nelze používat Ultracode.
composer-model-no-fast = S aktuálním modelem nelze používat Fast.

## Attachments (src/attachment.rs)

composer-attach = Přiložit soubory
composer-plus-tip = Přiložení souborů a další možnosti
composer-drop = Puštěním přiložíte
composer-attach-not-to-shell = K příkazu shellu nelze přiložit soubory
composer-attach-shell = K příkazu shellu nelze přiložit soubory.
composer-attach-shell-remove = K příkazu shellu nelze přiložit soubory. Odeberte přílohy.
composer-attach-too-many = { $count ->
    [one] Přiložit lze nejvýše { $count } soubor
    [few] Přiložit lze nejvýše { $count } soubory
   *[other] Přiložit lze nejvýše { $count } souborů
}
composer-attach-too-large = { $name } má více než { $size } MB
composer-attach-too-large-together = Přílohy mohou mít dohromady nejvýše { $size } MB
composer-attach-too-large-to-send = Přílohy mohou mít dohromady nejvýše { $size } MB.
composer-attach-unreadable = Nepodařilo se přečíst { $name }: { $error }
composer-attach-folder = { $name } nelze přiložit, protože je to složka
composer-attach-not-a-file = { $name } nelze přiložit, protože to není běžný soubor
composer-attach-problems = { $first } (a další: { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } odeslaný prompt
    [few] { $count } odeslané prompty
   *[other] { $count } odeslaných promptů
}
composer-waiting-cancel = Zrušit
composer-waiting-sending = Odesílá se…
composer-waiting-until-done = Odešle se po dokončení práce
composer-waiting-until-done-turn = Odešle se po dokončení práce · bude to kolo { $turn }
composer-waiting-for-step = Doručí se po aktuálním kroku · nelze zrušit
composer-waiting-until-step = Doručí se po aktuálním kroku
composer-waiting-for-answer = Doručí se, až odpovíte na žádost
composer-waiting-to-join = Připojí se k práci na předchozím promptu

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Naplánovat zprávu
composer-schedule-at = { $date } { $hour }:{ $minute }
composer-schedule-sending = Odešle se { $time } ({ $left })
composer-schedule-soon = každou chvíli
composer-schedule-in-minutes = za { $count } min
composer-schedule-in-hours = za { $count } h
composer-schedule-in-hours-minutes = za { $hours } h { $minutes } min
composer-schedule-in-days = { $count ->
    [one] za { $count } den
    [few] za { $count } dny
   *[other] za { $count } dní
}
composer-schedule-in-days-hours = { $days ->
    [one] za { $days } den { $hours } h
    [few] za { $days } dny { $hours } h
   *[other] za { $days } dní { $hours } h
}
composer-schedule-sends-note = { $sending }, i když bude tato obrazovka zavřená.
composer-schedule-failed = Zprávu naplánovanou na { $time } se nepodařilo odeslat
composer-schedule-change = Změnit
composer-schedule-cancel = Zrušit
composer-schedule-dismiss = Odebrat
composer-schedule-no-files = Zprávu s přílohami nelze naplánovat. Přílohy odeberte, nebo zprávu neplánujte.
composer-schedule-no-goal = Cíl nelze naplánovat. Vypněte Cíl, nebo zprávu neplánujte.
composer-schedule-past = Čas odeslání už uplynul. Vyberte jiný.
composer-schedule-not-kept = Naplánování se nezdařilo.
composer-schedule-not-canceled = Zrušení se nezdařilo.
composer-schedule-heading = Naplánovat zprávu
composer-schedule-edit-heading = Změnit čas odeslání
composer-schedule-time = Čas
composer-schedule-pick-later = Nelze vybrat čas v minulosti.
composer-schedule-confirm = Potvrdit
composer-schedule-not-changed = Čas se nepodařilo změnit.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = Kolo { $turn } · { $heading }
composer-next-if-stopped = Pokud zastavíte bez odpovědi, přijde na řadu první z odeslaných promptů
composer-next-if-denied = Pokud žádost zamítnete, přijde na řadu první z odeslaných promptů

## A permission request

composer-permission-heading = Žádost o povolení
composer-permission-input = Vstup
composer-permission-allow = Povolit
composer-permission-always = Vždy povolit ({ $what })
composer-permission-always-tip = Odteď povolí bez ptaní: { $what }
composer-permission-deny = Zamítnout
composer-permission-deny-claude = Claude přestane pracovat a počká na váš další prompt
composer-permission-deny-agent = { $agent } dostane zprávu o zamítnutí a zareaguje na ni
composer-permission-old-daemon = Z Gasho nelze odpovědět, protože gasho-daemon na tomto pracovním serveru je příliš starý. Odpovězte v terminálu nebo v oficiální aplikaci.

## A question

composer-question-from = { $agent } se ptá
composer-question-many = Můžete vybrat libovolný počet možností
composer-question-as-message = Na tuto otázku nelze z Gasho odpovědět přímo. Když odpovíte, otázka v terminálu se zavře a vaše odpověď se odešle agentovi Claude jako další zpráva.
composer-question-answered = Zodpovězeno { $answered } z { $total }
composer-question-sent = Odesláno
composer-question-answer = Odpovědět
composer-question-answer-all = Odpovězte na všechny otázky
composer-question-stop = Zastavit bez odpovědi
composer-question-stop-claude = Zastaví práci bez odpovědi. Claude počká na váš další prompt.
composer-question-stop-agent = Vrátí se agentovi { $agent } bez odpovědi
composer-question-bubble = ✋ Otázka

## A question to answer in the terminal

composer-terminal-badge = Odpovědět v terminálu
composer-terminal-expired = Otázka vypršela, takže na ni už z Gasho nelze odpovědět. Odpovězte v terminálu.
composer-terminal-undelivered = Tato otázka do Gasho nedorazila, takže na ni odsud nelze odpovědět. Odpovězte v terminálu.
composer-terminal-unanswerable = Na tuto otázku už z Gasho nelze odpovědět. Odpovězte v terminálu.
composer-terminal-attach = Spuštěním tohoto příkazu na pracovním serveru otevřete terminál této relace (opustíte ho pomocí Ctrl+]).
composer-terminal-list = Spuštěním tohoto příkazu na pracovním serveru vypíšete terminály relací.
composer-terminal-pick = V seznamu najděte název pro složku této relace ({ $folder }) a otevřete ho příkazem { $command } (terminál opustíte pomocí Ctrl+]).
composer-terminal-pick-command = gasho-daemon attach <název>
composer-open-official-app = Otevřít v oficiální aplikaci

## A plan to approve

composer-plan-heading = Schválení plánu
composer-plan-question = { $agent } má hotový plán. Pokračovat podle něj?
composer-plan-auto = Ano, v režimu auto
composer-plan-edits = Ano, a schvalovat každou úpravu
composer-plan-edits-tip = Při každé úpravě souboru požádá o povolení
composer-plan-revise = Napsat, co změnit
composer-plan-send = Odeslat
composer-plan-stop = Zastavit
composer-plan-stop-tip = Zastaví práci bez schválení plánu. Claude počká na váš další prompt.

## The work running in the background

composer-background-heading = Běží na pozadí
composer-background-show = Zobrazit, co běží na pozadí
composer-background-hide = Skrýt, co běží na pozadí
composer-background-stop = Zastavit
composer-background-stop-tip = Zastaví úlohu v seznamu úloh Claude Code. Claude se o zastavení dozví.
composer-background-stop-all = Zastavit vše
composer-background-stop-all-tip = Zastaví vše, co běží na pozadí
composer-background-stopping = Zastavuje se…

## A paused session coming back

composer-resuming = Obnovuje se { $agent }.
composer-not-resumed = Obnovení se nezdařilo: { $error }
composer-resume-again = Zkusit znovu
