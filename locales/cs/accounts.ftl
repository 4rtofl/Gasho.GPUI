# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Účty
accounts-note = Účty na jednotlivých pracovních serverech: Claude Code, Codex, Antigravity a připojení k API.
accounts-note-two-agents = Účty Claude Code a Codex na jednotlivých pracovních serverech.
accounts-no-machines = Zatím žádné pracovní servery.
accounts-awaiting-machines = Čeká se na seznam pracovních serverů…
accounts-no-agents = Claude Code ani Codex se nepodařilo najít.
accounts-agents-untold = Tento gasho-daemon nehlásí stav agentů.
accounts-daemon-too-old = Tento gasho-daemon nepodporuje přihlašování ani přepínání účtů na této obrazovce. Zpřístupníte je jeho aktualizací.
accounts-log-in-by-command = Přihlásíte se spuštěním tohoto příkazu na pracovním serveru.
accounts-none = Žádné účty.
accounts-none-add = Žádné účty. Účet přidáte tlačítkem +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Připojení k API
accounts-how-claude = Přihlásit se v prohlížeči a vložit kód
accounts-how-codex = Zadat kód zařízení v prohlížeči
accounts-how-antigravity = Přihlásit se přes Google a vložit kód
accounts-how-api = Zaregistrovat URL, model a klíč API

## An account

accounts-home = Stávající přihlášení na tomto počítači
accounts-no-address = Účet s neznámou adresou
accounts-this-one = tento účet
accounts-state-ready = Připraveno k použití
accounts-state-logged-out = Nepřihlášeno
accounts-state-unchecked = Stav se nepodařilo ověřit
accounts-state-unknown = Neznámý stav
accounts-no-limits = Není to plán Claude.ai, takže nemá limity využití
accounts-reading-usage = Načítá se využití…

## The buttons of the list

accounts-add = Přidat účet
accounts-log-in = Přihlásit se
accounts-log-out = Odhlásit
accounts-make-default = Nastavit jako výchozí

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] V Codexu právě běží { $count } kolo. Přepnutím se Codex restartuje a toto kolo se zastaví. Přesto přepnout?
    [few] V Codexu právě běží { $count } kola. Přepnutím se Codex restartuje a tato kola se zastaví. Přesto přepnout?
   *[other] V Codexu právě běží { $count } kol. Přepnutím se Codex restartuje a tato kola se zastaví. Přesto přepnout?
}
accounts-ask-log-out = Odhlásit { $name }?
accounts-ask-log-out-default = Odhlásit { $name }? Jde o výchozí účet, takže výchozím se znovu stane stávající přihlášení na tomto počítači.
accounts-ask-log-out-of = Odhlásit { $name } ({ $provider })?
accounts-ask-log-out-in-use = Následující relace používají { $name }. Po odhlášení v nich s tímto účtem nepůjde pokračovat. Přesto odhlásit?
accounts-ask-remove-api = Odebrat připojení k API „{ $name }“? Z tohoto počítače se smaže i jeho klíč.
accounts-ask-remove-api-in-use = Následující relace používají připojení k API „{ $name }“. Po odebrání v nich s tímto připojením nepůjde pokračovat. Přesto odebrat?
accounts-switch-now = Zastavit a přepnout
accounts-log-out-now = Odhlásit
accounts-remove-now = Odebrat

## What was done, under the accounts

accounts-logged-in = Přihlášeno.
accounts-logged-out = Odhlášeno: { $name }.
accounts-removed = Odebráno: { $name }.
accounts-added = Přidáno: { $name }.
accounts-cvp-on = CVP pro { $name } je zapnuté. V relacích Opus, Sonnet a Mythos tohoto účtu se u názvu modelu zobrazuje „CVP“.
accounts-cvp-off = CVP pro { $name } je vypnuté.
accounts-switched = Přepnuto na { $name }. Použijí ho nové relace.
accounts-switched-stopped = { $count ->
    [one] Přepnuto na { $name }. V Codexu se zastavilo { $count } kolo.
    [few] Přepnuto na { $name }. V Codexu se zastavila { $count } kola.
   *[other] Přepnuto na { $name }. V Codexu se zastavilo { $count } kol.
}
accounts-default-set = Výchozí pro { $provider } je teď { $name }. Použijí ho nové relace.
accounts-default-set-stopped = { $count ->
    [one] Výchozí pro { $provider } je teď { $name }. V Codexu se zastavilo { $count } kolo.
    [few] Výchozí pro { $provider } je teď { $name }. V Codexu se zastavila { $count } kola.
   *[other] Výchozí pro { $provider } je teď { $name }. V Codexu se zastavilo { $count } kol.
}
accounts-failed = Nepodařilo se to.

## A login under way

accounts-open-login-page = Otevřít přihlášení
accounts-copy-url = Kopírovat URL
accounts-login-page = 1. Otevřete přihlašovací stránku a přihlaste se.
accounts-login-enter-code = 2. Na stránce zadejte tento kód.
accounts-login-paste-code = 2. Vložte kód, který stránka zobrazí po přihlášení.
accounts-code = Kód
accounts-send-code = Odeslat
accounts-login-waiting = Čeká se na dokončení přihlášení…
accounts-cancel-login = Zrušit

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Přidat účet { $provider }
accounts-add-api-title = Zaregistrovat připojení k API
accounts-add-saved-on = Uloží se na pracovní server { $machine }
accounts-add-done = Přidáno: { $detail }
accounts-step-page = Otevřete přihlašovací stránku a přihlaste se
accounts-step-google = Přihlaste se účtem Google
accounts-step-enter-code = Na stránce zadejte tento kód
accounts-step-paste-code = Vložte kód, který stránka zobrazí po přihlášení
accounts-step-paste-code-google = Vložte autorizační kód, který stránka zobrazí
accounts-step-wait = Počkejte na dokončení přihlášení
accounts-login-starting = Zahajuje se přihlášení…
accounts-login-again = Začít znovu
accounts-login-not-started = Přihlášení se nepodařilo zahájit.
accounts-code-refused = Kód nebyl přijat.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL rozhraní API kompatibilního s Anthropic
accounts-api-model = Název modelu
accounts-api-context = Kontext (nepovinné)
accounts-api-key = Klíč API
accounts-api-key-note = Uloží se jen na tomto pracovním serveru. Server Gasho si ho neponechá.
accounts-api-key-show = Zobrazit klíč
accounts-api-key-hide = Skrýt klíč
accounts-api-name-wrong = Název musí mít 1–{ $max } znaků a nesmí obsahovat řídicí znaky.
accounts-api-model-wrong = Název modelu musí mít 1–{ $max } znaků a nesmí obsahovat řídicí znaky.
accounts-api-context-wrong = Kontext musí mít 1–{ $max } tokenů.
accounts-api-key-wrong = Klíč API musí být jeden řádek o délce 1–{ $max } bajtů bez mezer a řídicích znaků.
accounts-api-url-wrong = URL není platná.
accounts-api-url-scheme = URL musí začínat https:// nebo http://.
accounts-api-url-login = URL nesmí obsahovat uživatelské jméno ani heslo.
accounts-api-url-far = URL s http lze použít jen pro tento počítač, privátní adresu nebo adresu Tailscale. Pro ostatní použijte https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Přepnout účet
accounts-switch-about = Pozastaví tuto relaci a obnoví stejnou konverzaci s vybraným účtem. Cache promptů se ztratí, takže další odpověď potrvá déle a spotřebuje větší část limitu.
accounts-switch-about-paused = Tato relace je pozastavená. Až se příště obnoví, použije vybraný účet.
accounts-switch-current = Aktuální účet: { $name }
accounts-switch-run = Přepnout
accounts-switch-running = Přepíná se…
accounts-switch-failed = Účet se nepodařilo přepnout.
accounts-switch-not-claude = Účet lze přepnout jen v relacích Claude Code.
accounts-switch-api-stays = Konverzaci s připojením k API nelze přepnout na jiný účet (aby se její obsah neodeslal jiné službě).
accounts-switch-in-turn = Během kola nelze účet přepnout. Přepněte ho, až bude relace připravená na další prompt.
accounts-switch-input-waits = Některý prompt ještě čeká na odeslání. Účet přepněte, až se odešle a relace bude připravená na další prompt.
accounts-switch-background = Na pozadí běží práce. Účet přepněte, až skončí nebo až ji zastavíte.
accounts-switch-no-target = Není žádný účet, na který by šlo přepnout. Přihlaste se na obrazovce Účty.
