# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Domů
sidebar-devices = Zařízení
sidebar-devices-update = Aktualizace
sidebar-plugins = Pluginy
sidebar-automations = Automatizace
sidebar-more = Další nástroje
sidebar-more-plugin = Plugin { $name }
sidebar-more-settings = Přizpůsobit boční panel
sidebar-settings = Nastavení
sidebar-accounts = Účty
sidebar-accounts-login = Přihlásit se
sidebar-mark-updates = { $count ->
    [one] { $count } dostupná aktualizace
    [few] { $count } dostupné aktualizace
   *[other] { $count } dostupných aktualizací
}
sidebar-mark-notices = { $count ->
    [one] { $count } oznámení
    [few] { $count } oznámení
   *[other] { $count } oznámení
}
sidebar-mark-update = Dostupná aktualizace
sidebar-reconnecting = Obnovuje se spojení…

## The Reactions

sidebar-reactions-none = Zatím žádné Reactions
sidebar-reactions-unfold = Rozbalit
sidebar-reactions-fold = Sbalit
sidebar-reactions-by-run = Od naposledy spuštěné
sidebar-reactions-not-run = Zatím nespuštěná

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Klonovat repozitář
sidebar-order-reset = Obnovit řazení podle posledního použití
sidebar-list-not-started = Plugin se ještě nespustil
sidebar-list-not-shown = Zobrazují se worktree, protože seznam pluginu { $plugin } nelze zobrazit (důvod je na obrazovce pluginu).
sidebar-list-trouble = Seznam relací v bočním panelu: { $why }
sidebar-worktree-deleting = Maže se
sidebar-worktree-waiting = Čeká
sidebar-worktree-unfold = Rozbalit
sidebar-worktree-fold = Sbalit
sidebar-worktree-branch = Větev { $branch }
sidebar-worktree-folder = Složka { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filtrovat podle repozitáře
sidebar-filter-grouping = Seskupení
sidebar-filter-flat = Žádné
sidebar-filter-by-repo = Repozitář
sidebar-filter-by-status = Pracuje nebo nečinné
sidebar-filter-by-hand = Vlastní stavy
sidebar-filter-view = Zobrazení
sidebar-filter-nest = Vnořovat worktree
sidebar-filter-manage = Přidat nebo odebrat repozitáře…
sidebar-filter-button = Filtrovat a seskupit
sidebar-filter-button-on = Filtrovat a seskupit ({ $states })
sidebar-filter-on-repos = filtr: { $repos }
sidebar-filter-on-grouping = seskupení: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Čeká na vás
sidebar-group-waiting-tip = Worktree s relací, která čeká na odpověď na žádost o povolení nebo otázku, případně na schválení plánu
sidebar-group-busy = Pracuje
sidebar-group-busy-tip = Worktree s relací, ve které Claude pracuje
sidebar-group-idle = Nečinné
sidebar-group-idle-tip = Worktree, kde je Claude připravený na další prompt
sidebar-group-offline-tip = Worktree s relacemi na pracovním serveru, který není připojený
sidebar-group-none = Bez relací
sidebar-group-none-tip = Worktree bez relací (ty, jejichž relace skončily, a ty z přidaných repozitářů, včetně těch na pracovním serveru, který není připojený)
sidebar-group-other = Ostatní
sidebar-group-outside = Mimo repozitáře
sidebar-group-outside-tip = { $machine } · Složky mimo repozitáře
sidebar-group-folder-unknown = Neznámá složka
sidebar-group-waiting-count = Čeká: { $count }

## Starting a session from a heading

sidebar-launch-in = Spustit novou relaci: { $group }
sidebar-launch-with-agent = Spustit s vybraným agentem
sidebar-launch-with-account = Spustit s vybraným agentem a účtem
sidebar-launch-failed = Relaci se nepodařilo spustit.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Obnovuje se
sidebar-state-waiting = Čeká
sidebar-state-failed = Chyba
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count ->
    [one] { $count } další
    [few] { $count } další
   *[other] { $count } dalších
}

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Zadejte název.
sidebar-name-too-long = Název může mít nejvýše { $count } znaků.
sidebar-name-control = Název nesmí obsahovat konce řádků ani řídicí znaky.
sidebar-delete-outside = Složky mimo repozitář Git nelze z Gasho smazat.
sidebar-delete-main = Hlavní worktree repozitáře (samotnou složku repozitáře) nelze smazat.
sidebar-delete-outdated = gasho-daemon na pracovním serveru { $machine } je na mazání worktree příliš starý. Aktualizujte gasho-daemon.
sidebar-remove-outdated = gasho-daemon na pracovním serveru { $machine } je na odebírání repozitářů příliš starý. Aktualizujte gasho-daemon.
sidebar-remove-not-added = Tento repozitář není na pracovním serveru { $machine } přidaný.
