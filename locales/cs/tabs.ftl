# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] Mimo Gasho je otevřená { $count } konverzace
    [few] Mimo Gasho jsou otevřené { $count } konverzace
   *[other] Mimo Gasho je otevřeno { $count } konverzací
}
tabs-outside-move = Přesunout do Gasho

## The tabs

tabs-header-hide = Skrýt záhlaví
tabs-header-show = Zobrazit záhlaví
tabs-launch = Spustit v tomto worktree novou relaci
tabs-delete-asks = Smazat…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Účet: { $account }
tabs-background = { $count ->
    [one] Na pozadí běží { $count } úloha
    [few] Na pozadí běží { $count } úlohy
   *[other] Na pozadí běží { $count } úloh
}
tabs-order-not-saved = Pořadí karet se nepodařilo uložit. { $error }
tabs-not-pinned = Kartu se nepodařilo připnout.
tabs-not-unpinned = Kartu se nepodařilo odepnout.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Znovu otevřít minulou konverzaci
tabs-history = Minulé konverzace
tabs-history-agent-account = Účet { $agent }
tabs-history-own-account = Stejný jako předtím
tabs-history-loading = Načítá se…
tabs-history-untitled = (Konverzace bez názvu)
tabs-history-empty = Nejsou žádné minulé konverzace, které by šlo znovu otevřít.
tabs-history-open = Otevřít

## The header

tabs-home = Domů
tabs-session-account = Účet této relace (není výchozí)
tabs-session-api = Připojení této relace k API ({ $model })
tabs-header-account = Účet: { $account }
tabs-files = Soubory
tabs-files-tip = Otevřít soubory ve složce této relace
tabs-last-active = Poslední aktivita { $ago }
tabs-cost = Cena ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Více repozitářů…
tabs-repos-tip = Vybrat repozitář a otevřít ho na GitHubu
tabs-repos-count = Repozitáře ({ $count })
tabs-repo-on-github = Otevřít na GitHubu
tabs-repo-without-github = Není na GitHubu
tabs-repo-without-github-tip = Chybí vzdálený repozitář na GitHubu (origin)
tabs-branches = Větve…
tabs-branches-tip = Otevřít graf větví a přepínat mezi repozitáři
tabs-branch-tip = Otevřít graf větví
tabs-branch-on-github = Otevřít na GitHubu

tabs-island-more = Panely pluginů
tabs-island-close = Sbalit záhlaví
