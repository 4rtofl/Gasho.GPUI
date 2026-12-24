# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Uppdatera gasho-daemon på { $name } till 0.9.0 eller senare för att använda det här.
dialogs-working-server = Arbetsserver
dialogs-sessions = { $count ->
    [one] { $count } session
   *[other] { $count } sessioner
}
dialogs-rename-run = Byt namn
dialogs-renaming = Byter namn…
dialogs-not-renamed = Kunde inte byta namn
dialogs-not-deleted = Kunde inte radera
dialogs-not-removed = ”{ $name }”: { $error }
dialogs-session-gone = Hittade inte sessionen

## Registering repositories

dialogs-repos-title = Lägg till eller ta bort repon
dialogs-repos-note = Worktrees i ett repo som du lägger till visas i sidofältet även utan någon konversation i Gasho. Varje arbetsserver har sina egna repon.
dialogs-repos-no-server = Det finns inga arbetsservrar.
dialogs-repos-old = gasho-daemon på den här arbetsservern är för gammal för att lägga till repon. Uppdatera gasho-daemon.
dialogs-repos-offline = Repona du har lagt till visas här när arbetsservern är ansluten.
dialogs-repos-none = Inga repon har lagts till.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
   *[other] { $count } worktrees
}
dialogs-repos-unregister = Ta bort
dialogs-repos-unregistering = Tar bort…
dialogs-repos-not-unregistered = Kunde inte ta bort repot.
dialogs-repos-offered = Repon att lägga till
dialogs-repos-search = Filtrera på reponamn eller sökväg
dialogs-repos-no-match = Inga matchande repon.
dialogs-repos-offers-old = gasho-daemon på den här arbetsservern är för gammal för att föreslå repon. Uppdatera gasho-daemon för att få förslag.
dialogs-repos-none-trusted = Det finns inga Git-repon i mapparna som Claude Code litar på.
dialogs-repos-all-registered = Alla repon i mapparna som Claude Code litar på har lagts till.
dialogs-repos-other-folder = Lägg till en mapp som inte finns i listan (om du anger en worktree eller en mapp med worktrees läggs motsvarande repo till)
dialogs-repos-register = Lägg till
dialogs-repos-not-absolute = Ange mappens absoluta sökväg.
dialogs-repos-registered = { $path } har lagts till
dialogs-repos-not-registered = Kunde inte lägga till repot.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Vill du ta bort det här repot?
dialogs-repo-unregister-does = Tar bort { $name } från repona som har lagts till på { $server }. Mappar och filer raderas inte.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree med sessioner ({ $sessions }) ligger kvar i listan efteråt.
   *[other] { $count } worktrees med sessioner ({ $sessions }) ligger kvar i listan efteråt.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree utan sessioner försvinner från listan.
   *[other] { $count } worktrees utan sessioner försvinner från listan.
}
dialogs-repo-unregister-run = Ta bort
dialogs-repo-unregister-running = Tar bort…
dialogs-repo-unregister-failed = Kunde inte ta bort repot.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Sidofältet visar det här namnet i stället för branchnamnet, på alla enheter. Rensa namnet för att visa branchnamnet igen.
dialogs-worktree-name-clear = Rensa namnet
dialogs-worktree-names-title = { $count ->
    [one] Byt namn på { $count } worktree
   *[other] Byt namn på { $count } worktrees
}
dialogs-worktree-names-note = Ersätter texten du söker efter överallt i de nuvarande namnen (eller i branchnamnet, för en worktree utan eget namn).
dialogs-worktree-names-search = Sök efter
dialogs-worktree-names-replace = Ersätt med
dialogs-worktree-names-cleared = { $branch } (namnet rensas)
dialogs-worktree-names-unchanged = Ändras inte
dialogs-worktree-names-run = Byt namn på { $count }

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Vill du radera den här worktreen?
dialogs-worktree-remove-does = Raderar filerna på disken (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Avslutar { $count } session och raderar filerna på disken (git worktree remove).
   *[other] Avslutar { $count } sessioner och raderar filerna på disken (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Avslutar Claude Code i { $count } session och raderar filerna på disken (git worktree remove).
   *[other] Avslutar Claude Code i { $count } sessioner och raderar filerna på disken (git worktree remove).
}
dialogs-worktree-remove-stops = { " " }Sessioner som fortfarande arbetar stoppas mitt i arbetet.
dialogs-worktree-remove-kept = Konversationerna finns kvar på { $server }.
dialogs-worktree-remove-branch = Radera även den lokala branchen { $branch }
dialogs-worktree-remove-forced = Förkasta ändringar och radera
dialogs-worktree-no-branch = (ingen)
dialogs-changes-uncommitted = { $count ->
    [one] { $count } ocommittad ändring
   *[other] { $count } ocommittade ändringar
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } opushad commit
   *[other] { $count } opushade commits
}
dialogs-worktree-kept = Den raderades inte eftersom den har { $changes }. Om du raderar den går detta förlorat.
dialogs-worktree-removing = Den håller på att raderas.
dialogs-worktree-server-gone = Dess arbetsserver finns inte längre i listan.
dialogs-bulk-remove-title = { $count ->
    [one] Vill du radera { $count } worktree?
   *[other] Vill du radera { $count } worktrees?
}
dialogs-bulk-remove-kept = Konversationerna finns kvar på respektive arbetsserver.
dialogs-bulk-remove-left-out = Worktrees som inte raderas
dialogs-bulk-remove-branches = Radera även deras lokala brancher
dialogs-bulk-remove-has = Den har { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree raderades inte eftersom den har ocommittade ändringar eller opushade commits. Om du raderar den går de förlorade.
   *[other] { $count } worktrees raderades inte eftersom de har ocommittade ändringar eller opushade commits. Om du raderar dem går ändringarna förlorade.
}
dialogs-bulk-remove-done = Raderad
dialogs-bulk-remove-run = { $count ->
    [one] Radera { $count } worktree
   *[other] Radera { $count } worktrees
}
dialogs-bulk-remove-running = Raderar… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Vill du flytta worktreens konversationer till Gasho?
dialogs-end-outside-note = Avslutar Claude Code i de här konversationerna, som är öppna utanför Gasho (i Orca eller en terminal).
dialogs-end-outside-working = Avslutar Claude Code i de här konversationerna, som är öppna utanför Gasho (i Orca eller en terminal). Konversationer som fortfarande arbetar stoppas mitt i arbetet.
dialogs-end-outside-kept = Konversationerna finns kvar på { $server }. Du kan öppna dem du vill fortsätta med i Gasho, från de tidigare konversationerna till vänster om flikarna.
dialogs-end-outside-run = Avsluta Claude Code
dialogs-end-outside-running = Avslutar…
dialogs-end-outside-failed = Kunde inte avsluta Claude Code
dialogs-end-outside-changed = Konversationerna, eller om de arbetar, har ändrats. Kontrollera listan och tryck sedan på ”Avsluta Claude Code” igen.
dialogs-end-outside-none-left = Det finns inga fler sessioner utanför Gasho att avsluta.
dialogs-end-outside-no-server = Hittade inte arbetsservern.
dialogs-end-outside-offline = Arbetsservern är offline.
dialogs-end-outside-old = Den här arbetsservern kan inte avsluta sessioner utanför Gasho.

## Forking a session

dialogs-fork-title = Forka
dialogs-fork-note = Startar en ny session i samma mapp med konversationen hittills. Du kan fortsätta att använda den ursprungliga sessionen.
dialogs-fork-name = Den nya sessionens namn (visas även i den officiella appen)
dialogs-fork-name-codex = Den nya sessionens namn (visas även i Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Ange ett namn.
dialogs-fork-name-long = Namnet får vara högst 60 tecken långt.
dialogs-fork-name-control = Namnet får inte innehålla radbrytningar eller styrtecken.
dialogs-fork-account-own = { $name } (samma som den ursprungliga sessionen)
dialogs-fork-run = Forka
dialogs-fork-running = Startar…
dialogs-fork-failed = Kunde inte forka sessionen.
dialogs-fork-opened = Den forkade sessionen är öppen.

## Renaming a session

dialogs-session-rename-claude = Ändrar namnet i Gasho och den officiella appen. Claude Code får det nya namnet med /rename (om det arbetar, när arbetet är klart).
dialogs-session-rename-codex = Ändrar namnet i Gasho och Codex.
dialogs-session-rename-antigravity = Ändrar namnet i Gasho. Konversationens titel i Antigravity ändras inte.
dialogs-session-rename-qwen = Ändrar namnet i Gasho. Konversationens titel i Qwen Code ändras inte.
dialogs-session-renamed = Namnet har ändrats.
dialogs-session-not-renamed = Kunde inte ändra namnet.

## Deleting a session

dialogs-session-remove-title = Vill du radera den här sessionen?
dialogs-session-remove-does = Tar bort ”{ $name }” från Gashos lista.
dialogs-session-remove-does-claude = Avslutar Claude Code i ”{ $name }” och tar bort sessionen från Gashos lista.
dialogs-session-remove-stops = { " " }Den stoppas mitt i arbetet.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } meddelande som väntar på att skickas kommer inte att skickas.
   *[other] { " " }{ $count } meddelanden som väntar på att skickas kommer inte att skickas.
}
dialogs-session-remove-kept = Konversationen finns kvar på { $server }. Du kan öppna den igen från de tidigare konversationerna till vänster om flikarna.
dialogs-session-remove-kept-terminal = Konversationen finns kvar på { $server }. Du kan öppna den igen med { $command } i en terminal.
dialogs-session-remove-kept-codex = Konversationen finns kvar i Codex. Du kan öppna den med codex resume på { $server }.
dialogs-session-remove-kept-agent = Konversationen finns kvar i { $agent } på { $server }. Du kan öppna den igen från de tidigare konversationerna till vänster om flikarna (utan bilderna du skickade).

## The menus a right click opens

dialogs-menu-rename = Byt namn…
dialogs-menu-delete = Radera…
dialogs-menu-unregister = Ta bort…
dialogs-menu-unregister-named = Ta bort { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree markerad
   *[other] { $count } worktrees markerade
}
dialogs-menu-worktrees-kept = Ingen av de worktrees du har markerat kan raderas.
dialogs-menu-fork = Forka…
dialogs-menu-pin = Fäst fliken
dialogs-menu-unpin = Lossa fliken
dialogs-menu-account-add = Lägg till på { $server }
dialogs-menu-account-add-old = Kräver uppdatering av gasho-daemon
dialogs-menu-account-default = Gör till standard för { $provider }
dialogs-menu-account-cvp = CVP aktiverat
dialogs-menu-account-cvp-note = Visa ”CVP” vid modellnamnet i sessioner med Opus, Sonnet och Mythos
dialogs-menu-account-remove = Ta bort…
dialogs-menu-account-logout = Logga ut…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Bekräfta
dialogs-plugin-button-yes = Fortsätt
