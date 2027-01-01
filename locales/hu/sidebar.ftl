# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Kezdőlap
sidebar-devices = Eszközök
sidebar-devices-update = Frissítés
sidebar-plugins = Bővítmények
sidebar-automations = Automatizálások
sidebar-more = További funkciók
sidebar-more-plugin = { $name } bővítmény
sidebar-more-settings = Oldalsáv testreszabása
sidebar-settings = Beállítások
sidebar-accounts = Fiókok
sidebar-accounts-login = Bejelentkezés
sidebar-mark-updates = { $count } frissítés érhető el
sidebar-mark-notices = { $count } értesítés
sidebar-mark-update = Frissítés érhető el
sidebar-reconnecting = Újracsatlakozás…

## The Reactions

sidebar-reactions-none = Még nincs Reaction
sidebar-reactions-unfold = Kibontás
sidebar-reactions-fold = Összecsukás
sidebar-reactions-by-run = Legutóbb futott elöl
sidebar-reactions-not-run = Még nem futott

## The list of worktrees

sidebar-worktrees = Worktree-k
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = Adattár klónozása
sidebar-order-reset = Sorrend visszaállítása (legutóbb használt elöl)
sidebar-list-not-started = Még nem indult el
sidebar-list-not-shown = Worktree-k láthatók, mert { $plugin } listája nem jeleníthető meg (az ok a bővítmény képernyőjén olvasható).
sidebar-list-trouble = Munkamenetek listája az oldalsávon: { $why }
sidebar-worktree-deleting = Törlődik
sidebar-worktree-waiting = Önre vár
sidebar-worktree-unfold = Kibontás
sidebar-worktree-fold = Összecsukás
sidebar-worktree-branch = Ág: { $branch }
sidebar-worktree-folder = Mappa: { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Szűrés adattár szerint
sidebar-filter-grouping = Csoportosítás
sidebar-filter-flat = Nincs
sidebar-filter-by-repo = Adattár
sidebar-filter-by-status = Dolgozik vagy tétlen
sidebar-filter-by-hand = Saját állapotok
sidebar-filter-view = Nézet
sidebar-filter-nest = Worktree-k egymásba ágyazása
sidebar-filter-manage = Adattárak kezelése…
sidebar-filter-button = Szűrés és csoportosítás
sidebar-filter-button-on = Szűrés és csoportosítás ({ $states })
sidebar-filter-on-repos = szűrés: { $repos }
sidebar-filter-on-grouping = csoportosítás: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Önre vár
sidebar-group-waiting-tip = Worktree-k, amelyekben egy munkamenet engedélyre, egy kérdés megválaszolására vagy egy terv jóváhagyására vár
sidebar-group-busy = Dolgozik
sidebar-group-busy-tip = Worktree-k, amelyekben van olyan munkamenet, ahol Claude dolgozik
sidebar-group-idle = Tétlen
sidebar-group-idle-tip = Worktree-k, amelyekben Claude kész a következő utasításra
sidebar-group-offline-tip = Munkamenetet tartalmazó worktree-k olyan munkaszerveren, amely nincs csatlakozva
sidebar-group-none = Nincs munkamenet
sidebar-group-none-tip = Munkamenet nélküli worktree-k: azok, amelyekben a munkamenetek véget értek, valamint a hozzáadott adattárak worktree-i, a nem csatlakozott munkaszervereken lévők is
sidebar-group-other = Egyéb
sidebar-group-outside = Adattáron kívül
sidebar-group-outside-tip = { $machine } · Adattáron kívüli mappák
sidebar-group-folder-unknown = Ismeretlen mappa
sidebar-group-waiting-count = { $count } vár

## Starting a session from a heading

sidebar-launch-in = Új munkamenet indítása itt: { $group }
sidebar-launch-with-agent = Indítás választott ügynökkel
sidebar-launch-with-account = Indítás választott ügynökkel és fiókkal
sidebar-launch-failed = Nem sikerült elindítani a munkamenetet.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Folytatódik
sidebar-state-waiting = Önre vár
sidebar-state-failed = Hiba
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = Még { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Adjon meg egy nevet.
sidebar-name-too-long = A név legfeljebb { $count } karakter lehet.
sidebar-name-control = A névben nem lehet sortörés vagy vezérlőkarakter.
sidebar-delete-outside = Git-adattáron kívüli mappa nem törölhető a Gashóból.
sidebar-delete-main = Az adattár fő worktree-je (maga az adattár mappája) nem törölhető.
sidebar-delete-outdated = { $machine }: a gasho-daemon túl régi a worktree-k törléséhez. Frissítse a gasho-daemont.
sidebar-remove-outdated = { $machine }: a gasho-daemon túl régi az adattárak eltávolításához. Frissítse a gasho-daemont.
sidebar-remove-not-added = Ez az adattár nincs hozzáadva itt: { $machine }.
