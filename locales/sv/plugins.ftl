# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Tillägg
plugins-search = Sök på namn eller funktion
plugins-tab-installed = Installerade
plugins-tab-find = Bläddra
plugins-tab-updates = Uppdateringar
plugins-none-match = Inga tillägg matchar.
plugins-none-to-update = Det finns inga tillägg att uppdatera.
plugins-none-installed = Inga tillägg är installerade än.
plugins-no-catalog = Det finns ingen katalog för GashoPlugins.
plugins-catalog-loading = Laddar katalogen…
plugins-catalog-empty = GashoPlugins har inga tillägg.
plugins-catalog-not-loaded = Katalogen har inte laddats än.
plugins-on-server = Tilläggen som är installerade på Gasho-servern.
plugins-catalog-failed = Kunde inte ladda katalogen: { $why }

## Updating them all

plugins-update-all = Uppdatera alla ({ $count })
plugins-updating-all = Uppdaterar ({ $index }/{ $total }): { $name }
plugins-update-all-ask = Vill du uppdatera { $count } tillägg?
plugins-update-all-how = De nya versionerna hämtas från GashoPlugins och byts in en i taget. Varje ny version börjar köras direkt, på öppna sidor och i gasho-daemon.
plugins-update-all-failed-one = Ett tillägg som inte går att uppdatera lämnas som det är, och resten fortsätter.
plugins-update-all-leaving = Om du lämnar den här sidan slutförs uppdateringen som pågår, men tilläggen efter den uppdateras inte.
plugins-confirm-update = Uppdatera

## A card and its button

plugins-actions = { $count ->
    [one] { $count } åtgärd
   *[other] { $count } åtgärder
}
plugins-asks = Vad tillägget ber Gasho göra
plugins-runs = Kommandon som tillägget kör
plugins-install = Installera
plugins-installing = Installerar…
plugins-installed = Installerat
plugins-is-installed = Installerat
plugins-update = Uppdatera
plugins-updating = Uppdaterar…
plugins-updated = Uppdaterat

## What a plugin may do, one to a line

plugins-may-input = Skicka meddelanden till sessioner
plugins-may-launch = Starta sessioner
plugins-may-remove-session = Radera sessioner
plugins-may-remove-worktree = Radera worktrees
plugins-may-notification = Ta emot notiser från sessioner
plugins-may-terminal = Öppna terminaler
plugins-may-process = Köra kommandon
plugins-may-github-read = Läsa från GitHub
plugins-may-github-write = Skriva till GitHub
plugins-may-files-read = Läsa filer i repon
plugins-may-session-read = Läsa konversationer i sessioner
plugins-may-session-ask = Ställa frågor i en kopia av en session
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Behörigheter: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Körs inte på någon arbetsserver.
plugins-old-daemon = En arbetsserver har en gammal gasho-daemon.
plugins-old-daemons = gasho-daemon på { $servers } är för gammal, så den här versionen körs inte där. Uppdatera gasho-daemon först.
plugins-old-daemons-of-all = gasho-daemon på { $servers } är för gammal, så de nya versionerna av följande tillägg körs inte där: { $plugins }. Uppdatera gasho-daemon först.
plugins-not-in-catalog = Finns inte i GashoPlugins katalog.
plugins-absorbed = Ingår nu i Gasho. Ta bort tillägget.
plugins-two-themes = Två eller fler teman är aktiverade, och { $theme } är det som används. Inaktivera dem du inte använder.
plugins-version-needs-api = { $version } kräver API { $api }.
plugins-needs-api = Kan inte användas här (kräver tilläggs-API { $api }).
plugins-disabled = Inaktiverat.
plugins-in-development = Under utveckling (länkat från en mapp)
plugins-web-part = Det som läggs till på sidorna körs inte i Gashos skrivbordsapp (använd Gasho i en webbläsare).
plugins-component-views = Det som läggs till på sidorna körs inte i den här versionen av Gasho (det fungerar i Gasho Canary).

## Its detail

plugins-asks-nothing = Styr inte sessioner eller worktrees
plugins-where = Var det körs
plugins-where-everywhere = I appen och på alla arbetsservrar
plugins-where-app = Bara i appen
plugins-where-hub = I appen och på Gasho-servern
plugins-where-hub-and-everywhere = I appen, på Gasho-servern och på alla arbetsservrar
plugins-where-unknown = Kan även köras utanför appen
plugins-open-settings = Öppna tilläggets inställningar
plugins-enabled-at-once = Tillägget aktiveras så snart det har installerats.
plugins-detail-installing = Installerar…
plugins-detail-updating = Uppdaterar…
plugins-detail-changing = Ändrar…
plugins-update-to = Uppdatera till v{ $version }
plugins-enable = Aktivera
plugins-disable = Inaktivera
plugins-remove = Ta bort
plugins-remove-link = Ta bort (radera länken)
plugins-disabled-everywhere = Tillägget är inaktiverat, så det körs inte på någon arbetsserver.
plugins-no-working-servers = Inga arbetsservrar har registrerats än.

## How its part on a working server stands

plugins-state-running = Körs
plugins-state-stopped = Startar
plugins-state-off = Av
plugins-state-old = gasho-daemon är för gammal
plugins-state-failed = Misslyckades

## Before it is installed

plugins-install-ask = Vill du installera { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Tillägget aktiveras så snart det har installerats. Tillägg körs med samma behörigheter som Gashos egna sidor.
plugins-install-servers = Delen som körs på arbetsservrar körs på alla, även de du registrerar senare.

## Removing it, with 元に戻す

plugins-removed = { $name } har tagits bort
plugins-restored = { $name } har återställts

## Its settings

plugins-setting-shared = Gemensamt för alla enheter
plugins-not-a-number = Ange ett tal.

## Errors

plugins-not-installed-now = Kunde inte installera tillägget.
plugins-not-updated = Kunde inte uppdatera tillägget.
plugins-not-updated-to = Kunde inte uppdatera till { $version }.
plugins-not-removed = Kunde inte ta bort tillägget.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Tillägget är inte installerat.
plugins-is-disabled = Tillägget är inaktiverat.
plugins-api-unsupported = Den här versionen av tilläggs-API:et stöds inte.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Det här tillägget har ingen komponent (app) som körs i appen.
plugins-part-newer-api = Den här versionen av Gasho kan köra appdelar för tilläggs-API { $api } eller tidigare (det här tillägget är gjort för { $wanted }).
plugins-part-disabled = { $name } är inaktiverat.
plugins-part-unavailable = Appdelar kan inte köras på den här maskinen.
plugins-part-not-here = Tilläggens appdelar kan inte köras på den här sidan.
plugins-part-no-wasmtime = Kunde inte förbereda wasmtime: { $error }
plugins-part-no-thread = Kan inte starta tilläggets tråd: { $error }
plugins-part-no-runtime = Kan inte förbereda tilläggets körmiljö: { $error }
plugins-part-stopped = Tillägget har stoppats.
plugins-part-panicked = Tillägget stoppades eftersom ett problem uppstod när Gasho körde det.
plugins-part-failed = Något gick fel. Mer information finns i Gashos logg.
plugins-component-wrong-shape = Komponenten har fel format: { $error }
plugins-component-too-large = Komponenten är för stor ({ $size } byte).
plugins-component-unread = Kunde inte läsa komponenten: { $error }
plugins-call-no-answer = Gasho-servern svarade inte.
plugins-call-not-sent = Kunde inte skicka till Gasho-servern.
plugins-call-bad-json = Värdet är inte JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Den här vyn finns inte längre. Öppna den igen.
plugins-view-unknown-part = Den här versionen av Gasho kan inte visa det här elementet
plugins-view-bad-tree = Vyns trädstruktur har fel format.
plugins-view-no-part = Den del av tillägget som visar den här vyn körs inte just nu.
plugins-view-starting = Startar…
plugins-view-old-daemon = gasho-daemon på den här arbetsservern är för gammal för att köra tillägget. Uppdatera gasho-daemon.
plugins-view-part-failed = Kunde inte köra tillägget.
plugins-view-server-missing = Hittar inte arbetsservern för den här vyn.
plugins-view-server-offline = Inte ansluten till { $server }, så den här vyn kan inte visas.
plugins-view-unusable = Den här vyn kan inte visas eftersom { $plugin } inte kan användas på { $server } ({ $why }).
plugins-view-why-old = versionen som körs där kan inte visa den
plugins-view-why-not-there = tillägget är inte installerat där
plugins-view-too-many = För många tilläggsvyer är öppna. Stäng de andra.
plugins-view-timed-out = Det tog för lång tid och stoppades därför.
plugins-view-offline = Arbetsservern är offline. Du kan fortsätta där du slutade när den är ansluten igen.
plugins-view-still-loading = Vyn laddas. Vänta en stund och försök igen.
plugins-view-not-sent-why = Kunde inte skicka. { $why }
plugins-view-hub-lost-unsent = Kunde inte skicka eftersom anslutningen till Gasho-servern bröts.
plugins-view-server-lost = Anslutningen till arbetsservern bröts, så resultatet är okänt.
plugins-view-server-lost-unsent = Kunde inte skicka eftersom anslutningen till arbetsservern bröts.
plugins-view-part-lost = Tillägget stoppades, så resultatet är okänt.
plugins-view-part-lost-unsent = Kunde inte skicka eftersom tillägget stoppades.
plugins-view-no-terminal = Sessionens terminal är inte öppen.
plugins-number-between = Ange ett tal från { $min } till { $max }.
plugins-number-at-least = Ange ett tal som är minst { $min }.
plugins-number-at-most = Ange ett tal som är högst { $max }.
plugins-view-board-keys = Flytta kortet med piltangenterna och släpp det med Enter. Esc lägger tillbaka det.
plugins-view-menu = Meny
plugins-view-details = Detaljer
plugins-view-pick = Välj
plugins-view-choose = Välj ett alternativ
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Ta bort { $name }
plugins-view-lines-before = { $count ->
    [one] Visa { $count } tidigare rad
   *[other] Visa { $count } tidigare rader
}
plugins-view-lines-after = { $count ->
    [one] Visa { $count } rad till
   *[other] Visa { $count } rader till
}
plugins-view-bad-image = Formatet kan inte läsas
plugins-view-filter = Filtrera
plugins-view-create = Skapa ”{ $name }”
plugins-view-picker-loading = Laddar…
plugins-view-picker-none = Inga träffar.
plugins-view-picker-more = Det finns fler. Fortsätt skriva namnet.
plugins-view-picker-apply = Använd
plugins-view-unknown-server = Okänd arbetsserver: { $server }.
plugins-view-no-session = Sessionen ({ $id }) hittades inte. Den har avslutats, eller så är gasho-daemon på dess arbetsserver inte ansluten.
plugins-view-no-worktree = Den här worktreen ({ $path }) hittades inte.
plugins-view-one-talk = En vy kan bara visa en konversation.
plugins-view-not-managed = Den här sessionen visas inte eftersom den inte startades från Gasho.
plugins-view-may-not-send = { $plugin } har inte behörighet att skicka meddelanden till sessioner (permissions i gasho-plugin.json).
plugins-view-talk-unread = Kunde inte läsa konversationen: { $why }
plugins-view-talk-waits = Väntar på dig. Svara på sessionens sida.
plugins-view-talk-works = Arbetar…
plugins-no-page = Den här sidan finns inte.
plugins-no-panel = Den här panelen finns inte.
plugins-no-settings = Det finns ingen sida för inställningar.
plugins-no-tile = Den här rutan finns inte.
plugins-no-view = Den här vyn finns inte.
plugins-not-on-server = Det här tillägget är inte installerat på Gasho-servern.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Kunde inte flytta ”{ $session }” ({ $why }).
