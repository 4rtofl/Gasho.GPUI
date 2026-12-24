# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Chcete-li tuto funkci používat, aktualizujte gasho-daemon na pracovním serveru { $name } na verzi 0.9.0 nebo novější.
dialogs-working-server = Pracovní server
dialogs-sessions = { $count ->
    [one] { $count } relace
    [few] { $count } relace
   *[other] { $count } relací
}
dialogs-rename-run = Přejmenovat
dialogs-renaming = Přejmenovává se…
dialogs-not-renamed = Přejmenování se nezdařilo
dialogs-not-deleted = Smazání se nezdařilo
dialogs-not-removed = „{ $name }“: { $error }
dialogs-session-gone = Relaci se nepodařilo najít

## Registering repositories

dialogs-repos-title = Přidat nebo odebrat repozitáře
dialogs-repos-note = Worktree přidaných repozitářů se v bočním panelu zobrazují i bez konverzace v Gasho. Každý pracovní server má vlastní repozitáře.
dialogs-repos-no-server = Nejsou tu žádné pracovní servery.
dialogs-repos-old = gasho-daemon na tomto pracovním serveru je na přidávání repozitářů příliš starý. Aktualizujte gasho-daemon.
dialogs-repos-offline = Přidané repozitáře se tu zobrazí po připojení serveru.
dialogs-repos-none = Nebyly přidány žádné repozitáře.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Odebrat
dialogs-repos-unregistering = Odebírá se…
dialogs-repos-not-unregistered = Odebrání se nezdařilo.
dialogs-repos-offered = Repozitáře k přidání
dialogs-repos-search = Filtrovat podle názvu nebo cesty repozitáře
dialogs-repos-no-match = Žádné odpovídající repozitáře.
dialogs-repos-offers-old = gasho-daemon na tomto pracovním serveru je na navrhování repozitářů příliš starý. Návrhy se zobrazí po jeho aktualizaci.
dialogs-repos-none-trusted = Ve složkách, kterým Claude Code důvěřuje, nejsou žádné repozitáře Git.
dialogs-repos-all-registered = Všechny repozitáře ve složkách, kterým Claude Code důvěřuje, už jsou přidané.
dialogs-repos-other-folder = Přidat složku, která v seznamu není (u worktree nebo u složky s více worktree se přidá jejich repozitář)
dialogs-repos-register = Přidat
dialogs-repos-not-absolute = Zadejte absolutní cestu ke složce.
dialogs-repos-registered = Přidáno: { $path }
dialogs-repos-not-registered = Přidání se nezdařilo.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Odebrat tento repozitář?
dialogs-repo-unregister-does = Odebere { $name } z repozitářů přidaných na pracovním serveru { $server }. Složky ani soubory se nesmažou.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree s relacemi ({ $sessions }) v seznamu zůstane.
    [few] { $count } worktree s relacemi ({ $sessions }) v seznamu zůstanou.
   *[other] { $count } worktree s relacemi ({ $sessions }) v seznamu zůstane.
}
dialogs-repo-unregister-leaving = { $count } worktree bez relací ze seznamu zmizí.
dialogs-repo-unregister-run = Odebrat
dialogs-repo-unregister-running = Odebírá se…
dialogs-repo-unregister-failed = Repozitář se nepodařilo odebrat.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Boční panel bude na všech zařízeních místo větve zobrazovat tento název. Když název vymažete, znovu se zobrazí větev.
dialogs-worktree-name-clear = Vymazat název
dialogs-worktree-names-title = Přejmenovat { $count } worktree
dialogs-worktree-names-note = Nahradí hledaný text všude v aktuálních názvech (nebo v názvu větve, pokud worktree název nemá).
dialogs-worktree-names-search = Hledat
dialogs-worktree-names-replace = Nahradit čím
dialogs-worktree-names-cleared = { $branch } (název vymazán)
dialogs-worktree-names-unchanged = Beze změny
dialogs-worktree-names-run = Přejmenovat ({ $count })

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Smazat tento worktree?
dialogs-worktree-remove-does = Smaže soubory na disku (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Ukončí { $count } relaci uvnitř a smaže soubory na disku (git worktree remove).
    [few] Ukončí { $count } relace uvnitř a smaže soubory na disku (git worktree remove).
   *[other] Ukončí { $count } relací uvnitř a smaže soubory na disku (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Ukončí Claude Code v { $count } relaci uvnitř a smaže soubory na disku (git worktree remove).
    [few] Ukončí Claude Code ve { $count } relacích uvnitř a smaže soubory na disku (git worktree remove).
   *[other] Ukončí Claude Code v { $count } relacích uvnitř a smaže soubory na disku (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Relace, které ještě pracují, se zastaví uprostřed práce.
dialogs-worktree-remove-kept = Konverzace zůstanou na pracovním serveru { $server }.
dialogs-worktree-remove-branch = Smazat i místní větev { $branch }
dialogs-worktree-remove-forced = Zahodit změny a smazat
dialogs-worktree-no-branch = (žádná)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } změna bez commitu
    [few] { $count } změny bez commitu
   *[other] { $count } změn bez commitu
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } neodeslaný commit
    [few] { $count } neodeslané commity
   *[other] { $count } neodeslaných commitů
}
dialogs-worktree-kept = Nesmazáno, protože worktree obsahuje: { $changes }. Smazáním byste o ně přišli.
dialogs-worktree-removing = Právě se maže.
dialogs-worktree-server-gone = Jeho pracovní server už není v seznamu.
dialogs-bulk-remove-title = Smazat { $count } worktree?
dialogs-bulk-remove-kept = Konverzace zůstanou na svých pracovních serverech.
dialogs-bulk-remove-left-out = Worktree, které se nesmažou
dialogs-bulk-remove-branches = Smazat i jejich místní větve
dialogs-bulk-remove-has = Obsahuje: { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree nebyl smazán, protože obsahuje změny bez commitu nebo neodeslané commity. Smazáním byste o ně přišli.
    [few] { $count } worktree nebyly smazány, protože obsahují změny bez commitu nebo neodeslané commity. Smazáním byste o ně přišli.
   *[other] { $count } worktree nebylo smazáno, protože obsahují změny bez commitu nebo neodeslané commity. Smazáním byste o ně přišli.
}
dialogs-bulk-remove-done = Smazáno
dialogs-bulk-remove-run = Smazat { $count } worktree
dialogs-bulk-remove-running = Maže se… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Přesunout konverzace tohoto worktree do Gasho?
dialogs-end-outside-note = Ukončí Claude Code v těchto konverzacích otevřených mimo Gasho (v Orca nebo v terminálu).
dialogs-end-outside-working = Ukončí Claude Code v těchto konverzacích otevřených mimo Gasho (v Orca nebo v terminálu). Konverzace, ve kterých se ještě pracuje, se zastaví uprostřed práce.
dialogs-end-outside-kept = Konverzace zůstanou na pracovním serveru { $server }. Ty, ve kterých chcete pokračovat, můžete v Gasho znovu otevřít z minulých konverzací vlevo od karet.
dialogs-end-outside-run = Ukončit Claude Code
dialogs-end-outside-running = Ukončuje se…
dialogs-end-outside-failed = Claude Code se nepodařilo ukončit
dialogs-end-outside-changed = Konverzace nebo to, zda se v nich pracuje, se změnily. Zkontrolujte seznam a znovu stiskněte „Ukončit Claude Code“.
dialogs-end-outside-none-left = Mimo Gasho už nejsou žádné relace, které by šlo ukončit.
dialogs-end-outside-no-server = Pracovní server se nepodařilo najít.
dialogs-end-outside-offline = Pracovní server je offline.
dialogs-end-outside-old = Tento pracovní server neumí ukončovat relace mimo Gasho.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Spustí ve stejné složce novou relaci s dosavadní konverzací. Původní relaci můžete dál používat.
dialogs-fork-name = Název nové relace (zobrazí se i v oficiální aplikaci)
dialogs-fork-name-codex = Název nové relace (zobrazí se i v Codexu)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Zadejte název.
dialogs-fork-name-long = Název může mít nejvýše 60 znaků.
dialogs-fork-name-control = V názvu nelze použít konce řádků ani řídicí znaky.
dialogs-fork-account-own = { $name } (stejný jako u původní relace)
dialogs-fork-run = Vytvořit fork
dialogs-fork-running = Spouští se…
dialogs-fork-failed = Fork relace se nepodařilo vytvořit.
dialogs-fork-opened = Fork je otevřený.

## Renaming a session

dialogs-session-rename-claude = Změní název v Gasho a v oficiální aplikaci. Claude Code ho dostane příkazem /rename (pokud pracuje, až po dokončení práce).
dialogs-session-rename-codex = Změní název v Gasho a v Codexu.
dialogs-session-rename-antigravity = Změní název v Gasho. Název konverzace v Antigravity zůstane stejný.
dialogs-session-rename-qwen = Změní název v Gasho. Název konverzace v Qwen Code zůstane stejný.
dialogs-session-renamed = Název byl změněn.
dialogs-session-not-renamed = Název se nepodařilo změnit.

## Deleting a session

dialogs-session-remove-title = Smazat tuto relaci?
dialogs-session-remove-does = Odebere „{ $name }“ ze seznamu v Gasho.
dialogs-session-remove-does-claude = Ukončí Claude Code v relaci „{ $name }“ a odebere ji ze seznamu v Gasho.
dialogs-session-remove-stops = { " " }Zastaví se uprostřed práce.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } zpráva čekající na odeslání se neodešle.
    [few] { " " }{ $count } zprávy čekající na odeslání se neodešlou.
   *[other] { " " }{ $count } zpráv čekajících na odeslání se neodešle.
}
dialogs-session-remove-kept = Konverzace zůstane na pracovním serveru { $server }. Znovu ji můžete otevřít z minulých konverzací vlevo od karet.
dialogs-session-remove-kept-terminal = Konverzace zůstane na pracovním serveru { $server }. Znovu ji můžete otevřít v terminálu příkazem { $command }.
dialogs-session-remove-kept-codex = Konverzace zůstane v Codexu. Na pracovním serveru { $server } ji můžete otevřít příkazem codex resume.
dialogs-session-remove-kept-agent = Konverzace zůstane u agenta { $agent } na pracovním serveru { $server }. Znovu ji můžete otevřít z minulých konverzací vlevo od karet (bez odeslaných obrázků).

## The menus a right click opens

dialogs-menu-rename = Přejmenovat…
dialogs-menu-delete = Smazat…
dialogs-menu-unregister = Odebrat…
dialogs-menu-unregister-named = Odebrat { $name }…
dialogs-menu-worktrees = Vybrané worktree: { $count }
dialogs-menu-worktrees-kept = Žádný z vybraných worktree nelze smazat.
dialogs-menu-fork = Vytvořit fork…
dialogs-menu-pin = Připnout kartu
dialogs-menu-unpin = Odepnout kartu
dialogs-menu-account-add = Přidat na pracovní server { $server }
dialogs-menu-account-add-old = Nejdřív aktualizujte gasho-daemon
dialogs-menu-account-default = Nastavit výchozí pro { $provider }
dialogs-menu-account-cvp = CVP zapnuto
dialogs-menu-account-cvp-note = Zobrazuje „CVP“ u názvu modelu v relacích Opus, Sonnet a Mythos
dialogs-menu-account-remove = Odebrat…
dialogs-menu-account-logout = Odhlásit…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Potvrzení
dialogs-plugin-button-yes = Pokračovat
