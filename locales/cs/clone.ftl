# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Spustit novou relaci
clone-launch-note = Spustí relaci na pracovním serveru. Psát do ní můžete z Gasho.
clone-launch-note-claude = Spustí na pracovním serveru { $command }. Do relace můžete psát z Gasho a používat ji i z oficiální aplikace.
clone-launch-no-server = Relaci nemůže spustit žádný pracovní server. Potřebujete takový, který je připojený a umí pro relace otevírat terminály (viz řádek o terminálech ve výstupu gasho-daemon doctor).
clone-launch-server = Pracovní server
clone-launch-name = Název (nepovinné)
clone-launch-name-claude = Název (nepovinné, i pro oficiální aplikaci)
clone-launch-name-by-codex = Jinak ji pojmenuje Codex
clone-launch-name-by-message = Jinak podle první zprávy
clone-launch-name-example = Příklad: průzkum Bobert
clone-launch-agent = Agent
clone-launch-account-default = { $name } (výchozí)
clone-launch-other-folder = Zadat jinou složku…
clone-launch-folder-example = /home/rg/repos/… (absolutní cesta)
clone-launch-folders-note = V seznamu jsou složky, kterým Claude Code důvěřuje, a jejich nadřazené složky. Pokud Claude Code složce ještě nedůvěřuje, Gasho se před spuštěním relace zeptá, zda jí důvěřovat.
clone-launch-folders-note-old = V seznamu jsou složky, kterým už Claude Code důvěřuje. Chcete-li použít jinou, spusťte v ní jednou z terminálu claude a potvrďte, že jí důvěřujete.
clone-launch-start = Spustit
clone-launch-starting = Spouští se… (až 30 sekund)
clone-launch-started = Relace byla spuštěna.
clone-launch-open = Otevřít relaci

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Chcete-li vytvářet složky a klonovat repozitáře, aktualizujte gasho-daemon na pracovním serveru { $server } na verzi 0.10.0 nebo novější.
clone-launch-new-folder = Nová složka
clone-launch-from-github = Klonovat z GitHubu
clone-launch-new-folder-name = Název složky, která se vytvoří ve vybrané složce
clone-launch-make = Vytvořit
clone-launch-making = Vytváří se…
clone-launch-made = Složka byla vytvořena a vybrána
clone-launch-not-made = Složku se nepodařilo vytvořit.
clone-launch-repo = Repozitář (owner/name nebo URL na GitHubu)
clone-launch-repo-example = Příklad: owner/repo
clone-launch-clone-name = Název složky (nepovinné; když je prázdný, použije se název repozitáře)
clone-launch-clone-name-empty = Zadejte název složky, do které se má klonovat.
clone-launch-clone-note = Na pracovním serveru { $server } spustí pomocí GitHub CLI příkaz { $command }. Nástroj gh musí být přihlášený. U velkých repozitářů to trvá několik minut.
clone-launch-clone = Klonovat
clone-launch-cloning = Klonuje se…
clone-launch-cloned = Naklonováno: { $repo }
clone-launch-pick-made = Použít tuto složku

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code této složce zatím nedůvěřuje
clone-trust-note = Pokud jí budete důvěřovat, Claude Code bude moct číst a zapisovat soubory v této složce a spouštět příkazy. Použijí se i nastavení ze složky (například oprávnění a hooks v .claude/settings.json). Důvěřujte jen tomu, co jste sami vytvořili, a repozitářům, které dobře znáte. Claude Code si vaši volbu zapamatuje a příště se už nezeptá.
clone-trust-warnings = Upozornění od Claude Code
clone-trust-mcp = I když soubor .mcp.json ve složce obsahuje servery MCP, Gasho je nezapne (relace se spustí bez nich).
clone-trust-start = Důvěřovat a spustit

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Zadejte název složky.
clone-folder-name-spaces = Název složky nesmí začínat ani končit mezerou.
clone-folder-name-reserved = Tento název nelze použít.
clone-folder-name-slash = V názvu složky nelze použít /.
clone-folder-name-control = V názvu složky nelze použít konce řádků ani řídicí znaky.
clone-folder-name-dash = Název nesmí začínat znakem „-“.
clone-folder-name-long = Název složky je příliš dlouhý.
clone-repo-empty = Zadejte repozitář, který chcete klonovat.
clone-repo-long = Zadání repozitáře je příliš dlouhé.
clone-repo-form = Zadejte repozitář jako „owner/name“ nebo jeho URL na GitHubu.
clone-parent-empty = Zadejte složku, do které se má klonovat.
clone-parent-not-absolute = Zadejte absolutní cestu ke složce, do které se má klonovat.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repozitář ke klonování (owner/name nebo URL)
clone-search-place = Najděte složku nebo zadejte cestu od /
clone-search-name = Název složky
clone-step-repo = Repozitář
clone-step-place = Umístění
clone-step-name = Název
clone-step-clone = Klonování
clone-status-cloning = Klonuje se
clone-status-registering = Přidává se do bočního panelu
clone-status-done = Hotovo
clone-status-not-registered = Přidání se nezdařilo

## Its list where no working server can clone

clone-no-server = Klonovat nemůže žádný pracovní server
clone-no-server-note = Potřebujete připojený pracovní server s gasho-daemon 0.10.0 nebo novějším.
clone-servers = Pracovní servery
clone-server-old = gasho-daemon je starší než 0.10.0

## Its list of the repositories

clone-repos-mine = Vaše repozitáře na GitHubu
clone-repos-loading = Načítá se
clone-repos-matching = Odpovídající repozitáře
clone-repos-no-match = Žádné odpovídající repozitáře. Zadáte-li owner/name nebo URL, repozitář se naklonuje přímo.
clone-repos-failed = Vaše repozitáře se nepodařilo získat
clone-repos-failed-hint = Zadáte-li owner/name nebo URL, repozitář se naklonuje přímo.
clone-repo-typed = Naklonuje se přesně to, co jste zadali

## Its list of the folders to clone into

clone-place-typed = Zadaná složka
clone-place-repos = { $count ->
    [one] Obsahuje { $count } přidaný repozitář
    [few] Obsahuje { $count } přidané repozitáře
   *[other] Obsahuje { $count } přidaných repozitářů
}
clone-place-holder = { $count ->
    [one] Obsahuje { $count } důvěryhodnou složku
    [few] Obsahuje { $count } důvěryhodné složky
   *[other] Obsahuje { $count } důvěryhodných složek
}
clone-place-trusted = Claude Code jí důvěřuje
clone-place-no-match = Žádné odpovídající složky. Zadáte-li cestu začínající /, naklonuje se do této složky.
clone-place-server-offline = Je offline, takže teď nemůže klonovat
clone-place-server-old = Teď nelze klonovat: gasho-daemon je starší než 0.10.0

## Its folder's name

clone-name-at = Klonovat do
clone-name-does = Naklonuje { $repo } na pracovní server { $server }
clone-name-taken = Tato složka už existuje. Použijte jiný název.
clone-name-server-offline = Na pracovní server { $server } teď nelze klonovat, protože je offline. Vyberte jiné umístění.
clone-name-server-old = Na pracovní server { $server } teď nelze klonovat, protože jeho gasho-daemon je starší než 0.10.0. Vyberte jiné umístění.

## The clone as it goes, and how it ended

clone-stage-register = Přidat do bočního panelu
clone-stage-wait = U velkých repozitářů to může trvat až 10 minut. Dokud klonování neskončí, nelze toto okno zavřít.
clone-done-start = Spustit tady relaci
clone-failed = Klonování se nezdařilo
clone-failed-unknown = Klonování se nezdařilo.
clone-failed-again = Vybrat jiný repozitář
clone-not-registered = Naklonováno, ale přidání se nezdařilo
clone-not-registered-unknown = Důvod není známý.
clone-not-registered-again = Zkusit přidat znovu

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Není jisté, zda se klonování dokončilo
clone-lost-cloning-hub = Během klonování se přerušilo spojení se serverem Gasho. Na pracovním serveru může klonování dál běžet.
clone-lost-cloning-server = Během klonování ztratil pracovní server spojení se serverem Gasho. Klonování na něm může dál běžet.
clone-lost-cloning-hint = Tato složka vznikne, až se klonování dokončí. { $register }
clone-lost-cloning-server-hint = Tato složka vznikne, až se klonování dokončí. Počkejte, až se pracovní server znovu připojí. { $register }
clone-lost-registering = Naklonováno, ale není jisté, zda proběhlo přidání
clone-lost-registering-hub = Během přidávání se přerušilo spojení se serverem Gasho.
clone-lost-registering-server = Během přidávání ztratil pracovní server spojení se serverem Gasho.
clone-lost-registering-hint = Není v seznamu v bočním panelu? { $register }
clone-lost-registering-server-hint = Není v seznamu v bočním panelu ani po opětovném připojení pracovního serveru? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Vytvořena složka: { $path }
clone-left-folder-not-made = Složku se nepodařilo vytvořit: { $why }
clone-left-cloned = Naklonováno do složky { $path }
clone-left-not-cloned = Klonování se nezdařilo: { $why }
clone-left-needs-trust = Claude Code se ptá, zda složce důvěřujete. Chcete-li odpovědět, spusťte relaci znovu.

## The panel that adds a repository, beside the worktrees' title

clone-add = Přidat repozitář
clone-add-search = Hledejte nebo zadejte cestu od /
clone-add-from-github = Klonovat z GitHubu…
clone-add-offered = Repozitáře k přidání
clone-add-typed = Zadaná složka
clone-add-unreadable = Repozitáře, které nelze přečíst
clone-add-unregister = Odebrat
clone-add-done = Přidáno
clone-add-start = Spustit relaci
clone-add-registered = Už přidáno
clone-add-failed = Přidání se nezdařilo.
clone-add-refused = Přidání repozitáře { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Nejsou tu žádné pracovní servery.
clone-add-none-connected = Není připojený žádný pracovní server.
clone-add-server-offline = Pracovní server { $server } je offline. Repozitáře můžete přidat, až se připojí.
clone-add-server-old = gasho-daemon na pracovním serveru { $server } je na přidávání repozitářů příliš starý. Aktualizujte gasho-daemon.
clone-add-offers-old = gasho-daemon na pracovním serveru { $server } je na navrhování repozitářů příliš starý. Návrhy se zobrazí po jeho aktualizaci.
clone-add-no-match =
    Žádné odpovídající repozitáře.
    Zadáním cesty začínající / přidáte složku, která v seznamu není.
clone-add-none-trusted =
    Ve složkách, kterým Claude Code důvěřuje, nejsou žádné repozitáře Git.
    Zadáním cesty začínající / přidáte jinou složku.
clone-add-all-registered =
    Všechny nalezené repozitáře už jsou přidané.
    Zadáním cesty začínající / přidáte jinou složku.

## The sidebar's list while it is empty

clone-add-none-yet = Zatím žádné repozitáře.
clone-add-none-shown = Žádné repozitáře k zobrazení.
