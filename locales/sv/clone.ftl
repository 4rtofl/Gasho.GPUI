# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Starta en ny session
clone-launch-note = Startar en session på en arbetsserver. Du kan skriva till den från Gasho.
clone-launch-note-claude = Startar { $command } på en arbetsserver. Du kan skriva till sessionen från Gasho och även använda den i den officiella appen.
clone-launch-no-server = Ingen arbetsserver kan starta en session. Du behöver en som är ansluten och kan öppna terminaler för sessioner (se raden om terminaler i gasho-daemon doctor).
clone-launch-server = Arbetsserver
clone-launch-name = Namn (valfritt)
clone-launch-name-claude = Namn (valfritt, visas i den officiella appen)
clone-launch-name-by-codex = Om tomt väljer Codex ett namn
clone-launch-name-by-message = Om tomt: första meddelandet
clone-launch-name-example = Exempel: Undersök Bobert
clone-launch-agent = Agent
clone-launch-account-default = { $name } (standard)
clone-launch-other-folder = Ange en annan mapp…
clone-launch-folder-example = /home/rg/repos/… (absolut sökväg)
clone-launch-folders-note = Listan visar mapparna som Claude Code litar på och deras överordnade mappar. Om Claude Code inte litar på en mapp än får du frågan om du litar på den innan sessionen startas där.
clone-launch-folders-note-old = Listan visar mapparna som Claude Code redan litar på. Om du vill använda en annan mapp startar du claude där en gång i en terminal och väljer att lita på den.
clone-launch-start = Starta
clone-launch-starting = Startar… (upp till 30 sekunder)
clone-launch-started = Sessionen har startats.
clone-launch-open = Öppna sessionen

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Uppdatera gasho-daemon på { $server } till 0.10.0 eller senare för att skapa mappar och klona repon.
clone-launch-new-folder = Ny mapp
clone-launch-from-github = Klona från GitHub
clone-launch-new-folder-name = Namn på mappen som ska skapas i den valda mappen
clone-launch-make = Skapa
clone-launch-making = Skapar…
clone-launch-made = Mappen har skapats och valts
clone-launch-not-made = Kunde inte skapa mappen.
clone-launch-repo = Repo (owner/name eller en GitHub-URL)
clone-launch-repo-example = Exempel: owner/repo
clone-launch-clone-name = Mappnamn (valfritt, repots namn om fältet är tomt)
clone-launch-clone-name-empty = Ange ett namn på mappen att klona till.
clone-launch-clone-note = Kör { $command } med GitHub CLI på { $server }. gh måste vara inloggat. Stora repon tar några minuter.
clone-launch-clone = Klona
clone-launch-cloning = Klonar…
clone-launch-cloned = { $repo } har klonats
clone-launch-pick-made = Använd den här mappen

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code litar inte på den här mappen än
clone-trust-note = Om du litar på mappen kan Claude Code läsa och skriva filerna i den och köra kommandon. Mappens inställningar används också (till exempel behörigheter och hooks i .claude/settings.json). Lita bara på sådant du har skapat själv och repon du känner väl till. Claude Code kommer ihåg ditt val, så du får inte frågan igen.
clone-trust-warnings = Varningar från Claude Code
clone-trust-mcp = Om mappens .mcp.json innehåller MCP-servrar aktiverar Gasho dem inte (sessionen startas med dem avstängda).
clone-trust-start = Lita på mappen och starta

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Ange ett mappnamn.
clone-folder-name-spaces = Mappnamnet får inte börja eller sluta med blanksteg.
clone-folder-name-reserved = Det här namnet kan inte användas.
clone-folder-name-slash = Mappnamnet får inte innehålla /.
clone-folder-name-control = Mappnamnet får inte innehålla radbrytningar eller styrtecken.
clone-folder-name-dash = Namnet får inte börja med ”-”.
clone-folder-name-long = Mappnamnet är för långt.
clone-repo-empty = Ange ett repo att klona.
clone-repo-long = Repots namn eller URL är för långt.
clone-repo-form = Ange repot som ”owner/name” eller med dess GitHub-URL.
clone-parent-empty = Ange en mapp att klona till.
clone-parent-not-absolute = Ange den absoluta sökvägen till mappen att klona till.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repo att klona (owner/name eller URL)
clone-search-place = Sök mapp eller skriv sökväg från /
clone-search-name = Mappnamn
clone-step-repo = Repo
clone-step-place = Plats
clone-step-name = Namn
clone-step-clone = Klona
clone-status-cloning = Klonar
clone-status-registering = Lägger till i sidofältet
clone-status-done = Klart
clone-status-not-registered = Kunde inte lägga till repot

## Its list where no working server can clone

clone-no-server = Ingen arbetsserver kan klona
clone-no-server-note = Du behöver en ansluten arbetsserver med gasho-daemon 0.10.0 eller senare.
clone-servers = Arbetsservrar
clone-server-old = gasho-daemon är äldre än 0.10.0

## Its list of the repositories

clone-repos-mine = Dina GitHub-repon
clone-repos-loading = Laddar
clone-repos-matching = Matchande repon
clone-repos-no-match = Inga matchande repon. Skriv owner/name eller en URL för att klona direkt.
clone-repos-failed = Kunde inte hämta dina repon
clone-repos-failed-hint = Skriv owner/name eller en URL för att klona direkt.
clone-repo-typed = Klonar exakt det du skrev

## Its list of the folders to clone into

clone-place-typed = Mapp du angav
clone-place-repos = { $count ->
    [one] Innehåller { $count } repo som du har lagt till
   *[other] Innehåller { $count } repon som du har lagt till
}
clone-place-holder = { $count ->
    [one] Innehåller { $count } betrodd mapp
   *[other] Innehåller { $count } betrodda mappar
}
clone-place-trusted = Claude Code litar på mappen
clone-place-no-match = Inga matchande mappar. Skriv en sökväg som börjar med / för att klona till den mappen.
clone-place-server-offline = Offline, så det går inte att klona nu
clone-place-server-old = Kan inte klona nu: gasho-daemon är äldre än 0.10.0

## Its folder's name

clone-name-at = Klona till
clone-name-does = Klonar { $repo } till { $server }
clone-name-taken = Mappen finns redan. Använd ett annat namn.
clone-name-server-offline = Det går inte att klona på { $server } nu eftersom den är offline. Välj en annan plats.
clone-name-server-old = Det går inte att klona på { $server } nu eftersom dess gasho-daemon är äldre än 0.10.0. Välj en annan plats.

## The clone as it goes, and how it ended

clone-stage-register = Lägg till i sidofältet
clone-stage-wait = Stora repon kan ta upp till 10 minuter. Du kan inte stänga det här förrän det är klart.
clone-done-start = Starta en session här
clone-failed = Kunde inte klona repot
clone-failed-unknown = Kunde inte klona repot.
clone-failed-again = Välj ett annat repo
clone-not-registered = Repot klonades men kunde inte läggas till
clone-not-registered-unknown = Orsaken är okänd.
clone-not-registered-again = Försök lägga till igen

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Det är osäkert om repot klonades
clone-lost-cloning-hub = Anslutningen till Gasho-servern bröts under kloningen. Kloningen kanske fortfarande pågår på arbetsservern.
clone-lost-cloning-server = Arbetsservern tappade anslutningen till Gasho-servern under kloningen. Kloningen kanske fortfarande pågår där.
clone-lost-cloning-hint = Mappen finns där när kloningen är klar. { $register }
clone-lost-cloning-server-hint = Mappen finns där när kloningen är klar. Vänta tills arbetsservern är ansluten igen. { $register }
clone-lost-registering = Repot klonades, men det är osäkert om det lades till
clone-lost-registering-hub = Anslutningen till Gasho-servern bröts medan repot lades till.
clone-lost-registering-server = Arbetsservern tappade anslutningen till Gasho-servern medan repot lades till.
clone-lost-registering-hint = Finns det inte i sidofältets lista? { $register }
clone-lost-registering-server-hint = Finns det fortfarande inte i sidofältets lista när arbetsservern är ansluten igen? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Mappen har skapats: { $path }
clone-left-folder-not-made = Kunde inte skapa mappen: { $why }
clone-left-cloned = Repot har klonats till { $path }
clone-left-not-cloned = Kunde inte klona repot: { $why }
clone-left-needs-trust = Claude Code frågar om du litar på mappen. Starta sessionen igen för att svara.

## The panel that adds a repository, beside the worktrees' title

clone-add = Lägg till repo
clone-add-search = Sök, eller skriv en sökväg som börjar med /
clone-add-from-github = Klona från GitHub…
clone-add-offered = Repon att lägga till
clone-add-typed = Mapp du angav
clone-add-unreadable = Repon som inte kan läsas
clone-add-unregister = Ta bort
clone-add-done = Tillagt
clone-add-start = Starta session
clone-add-registered = Redan tillagt
clone-add-failed = Kunde inte lägga till repot.
clone-add-refused = { $name } lades inte till: { $why }

## What the panel says in place of repositories

clone-add-no-server = Det finns inga arbetsservrar.
clone-add-none-connected = Ingen arbetsserver är ansluten.
clone-add-server-offline = { $server } är offline. Du kan lägga till repon när den är ansluten.
clone-add-server-old = gasho-daemon på { $server } är för gammal för att lägga till repon. Uppdatera gasho-daemon.
clone-add-offers-old = gasho-daemon på { $server } är för gammal för att föreslå repon. Uppdatera gasho-daemon för att få förslag.
clone-add-no-match =
    Inga matchande repon.
    Skriv en sökväg som börjar med / för att lägga till en mapp som inte finns i listan.
clone-add-none-trusted =
    Det finns inga Git-repon i mapparna som Claude Code litar på.
    Skriv en sökväg som börjar med / för att lägga till en annan mapp.
clone-add-all-registered =
    Alla repon som hittades har redan lagts till.
    Skriv en sökväg som börjar med / för att lägga till en annan mapp.

## The sidebar's list while it is empty

clone-add-none-yet = Inga repon än.
clone-add-none-shown = Inga repon att visa.
