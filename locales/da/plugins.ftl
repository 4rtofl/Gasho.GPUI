# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugins
plugins-search = Søg efter navn eller funktion
plugins-tab-installed = Installerede
plugins-tab-find = Find
plugins-tab-updates = Opdateringer
plugins-none-match = Ingen plugins matcher.
plugins-none-to-update = Der er ingen plugins at opdatere.
plugins-none-installed = Ingen plugins er installeret endnu.
plugins-no-catalog = Der er ikke noget GashoPlugins-katalog.
plugins-catalog-loading = Indlæser kataloget…
plugins-catalog-empty = GashoPlugins har ingen plugins.
plugins-catalog-not-loaded = Kataloget er ikke indlæst endnu.
plugins-on-server = De plugins, der er installeret på Gasho-serveren.
plugins-catalog-failed = Kunne ikke indlæse kataloget: { $why }

## Updating them all

plugins-update-all = Opdater alle ({ $count })
plugins-updating-all = Opdaterer ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Vil du opdatere { $count } plugin?
   *[other] Vil du opdatere { $count } plugins?
}
plugins-update-all-how = De nye versioner hentes fra GashoPlugins og installeres én ad gangen. Hver af dem begynder at køre med det samme, både på åbne sider og i gasho-daemon.
plugins-update-all-failed-one = Et plugin, der ikke kan opdateres, forbliver uændret, og resten fortsætter.
plugins-update-all-leaving = Hvis du forlader denne side, bliver det igangværende plugin færdigt, men de næste opdateres ikke.
plugins-confirm-update = Opdater

## A card and its button

plugins-actions = { $count ->
    [one] { $count } handling
   *[other] { $count } handlinger
}
plugins-asks = Hvad det beder Gasho om at gøre
plugins-runs = Kommandoer, det kører
plugins-install = Installer
plugins-installing = Installerer…
plugins-installed = Installeret
plugins-is-installed = Installeret
plugins-update = Opdater
plugins-updating = Opdaterer…
plugins-updated = Opdateret

## What a plugin may do, one to a line

plugins-may-input = Sende beskeder til sessioner
plugins-may-launch = Starte sessioner
plugins-may-remove-session = Slette sessioner
plugins-may-remove-worktree = Slette worktrees
plugins-may-notification = Modtage notifikationer fra sessioner
plugins-may-terminal = Åbne terminaler
plugins-may-process = Køre kommandoer
plugins-may-github-read = Læse fra GitHub
plugins-may-github-write = Skrive til GitHub
plugins-may-files-read = Læse filer i repositories
plugins-may-session-read = Læse samtaler i sessioner
plugins-may-session-ask = Stille spørgsmål i en kopi af en session
plugins-permissions = Tilladelser: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Det kører ikke på nogen arbejdsserver.
plugins-old-daemon = En arbejdsserver har en gammel gasho-daemon.
plugins-not-in-catalog = Det er ikke i GashoPlugins-kataloget.
plugins-absorbed = Nu en del af Gasho. Fjern pluginet.
plugins-two-themes = To eller flere temaer er aktiveret, og { $theme } er det, der bruges. Deaktiver dem, du ikke bruger.
plugins-version-needs-api = { $version } kræver API { $api }.
plugins-needs-api = Kan ikke bruges i denne Gasho (kræver plugin-API { $api }).
plugins-disabled = Det er deaktiveret.
plugins-in-development = Under udvikling (linket fra en mappe)
plugins-web-part = Det, pluginet føjer til siderne, kører ikke i Gashos desktopapp (brug Gasho i en browser).

## Its detail

plugins-asks-nothing = Udfører ikke handlinger på sessioner eller worktrees
plugins-where = Hvor det kører
plugins-where-everywhere = I appen og på alle arbejdsservere
plugins-where-app = Kun i appen
plugins-where-hub = I appen og på Gasho-serveren
plugins-where-hub-and-everywhere = I appen, på Gasho-serveren og på alle arbejdsservere
plugins-where-unknown = Kører måske også uden for appen
plugins-open-settings = Åbn pluginets indstillinger
plugins-enabled-at-once = Det aktiveres, så snart det er installeret.
plugins-detail-installing = Installerer…
plugins-detail-updating = Opdaterer…
plugins-detail-changing = Ændrer…
plugins-update-to = Opdater til v{ $version }
plugins-enable = Aktivér
plugins-disable = Deaktiver
plugins-remove = Fjern
plugins-remove-link = Fjern (slet linket)
plugins-disabled-everywhere = Det er deaktiveret, så det kører ikke på nogen arbejdsserver.
plugins-no-working-servers = Ingen arbejdsservere er registreret endnu.

## How its part on a working server stands

plugins-state-running = Kører
plugins-state-stopped = Starter
plugins-state-off = Slået fra
plugins-state-old = gasho-daemon er forældet
plugins-state-failed = Mislykkedes

## Before it is installed

plugins-install-ask = Vil du installere { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Det aktiveres, så snart det er installeret. Plugins kører med de samme tilladelser som Gashos egne sider.
plugins-install-servers = Den del, der kører på arbejdsservere, kører på dem alle, også dem, du registrerer senere.

## Removing it, with 元に戻す

plugins-removed = { $name } er fjernet
plugins-restored = { $name } er gendannet

## Its settings

plugins-setting-shared = Fælles for alle enheder
plugins-not-a-number = Angiv et tal.

## Errors

plugins-not-installed-now = Kunne ikke installere det.
plugins-not-updated = Kunne ikke opdatere det.
plugins-not-updated-to = Kunne ikke opdatere til { $version }.
plugins-not-removed = Kunne ikke fjerne det.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Pluginet er ikke installeret.
plugins-is-disabled = Pluginet er deaktiveret.
plugins-api-unsupported = Denne version af plugin-API’en understøttes ikke.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Dette plugin har ingen komponent, der kører i appen (app).
plugins-part-newer-api = Denne Gasho kan køre app-delen af plugins til og med plugin-API { $api } (dette plugin kræver { $wanted }).
plugins-part-disabled = { $name } er deaktiveret.
plugins-part-unavailable = App-delen af plugins kan ikke køre på denne maskine.
plugins-part-not-here = App-delen af plugins kan ikke køre på denne side.
plugins-part-no-wasmtime = Kunne ikke gøre wasmtime klar: { $error }
plugins-part-no-thread = Kan ikke starte pluginets tråd: { $error }
plugins-part-no-runtime = Kan ikke gøre pluginets kørselsmiljø klar: { $error }
plugins-part-stopped = Pluginet stoppede.
plugins-part-panicked = Pluginet blev stoppet, fordi der opstod et problem i Gasho, da det skulle køres.
plugins-part-failed = Noget gik galt. Se detaljerne i Gashos log.
plugins-component-not-started = Kunne ikke starte komponenten: { $error }
plugins-component-wrong-shape = Komponenten har ikke det rigtige format: { $error }
plugins-component-too-large = Komponenten er for stor ({ $size } B).
plugins-component-unread = Kunne ikke læse komponenten: { $error }
plugins-call-no-answer = Gasho-serveren svarede ikke.
plugins-call-not-sent = Kunne ikke sende det til Gasho-serveren.
plugins-call-bad-json = Værdien er ikke JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Denne visning findes ikke længere. Åbn den igen.
plugins-view-unknown-part = Denne version af Gasho kan ikke vise dette element
plugins-view-bad-tree = Visningens træstruktur har ikke det rigtige format.
plugins-view-no-part = Den del af pluginet, der står for denne visning, kører ikke.
plugins-view-server-missing = Kan ikke finde arbejdsserveren til denne visning.
plugins-view-server-offline = Kan ikke åbne denne visning, fordi der ikke er forbindelse til { $server }.
plugins-view-unusable = Kan ikke åbne denne visning, fordi { $plugin } ikke kan bruges på { $server } ({ $why }).
plugins-view-why-old = den version, der kører, understøtter ikke visningen
plugins-view-why-not-there = ikke installeret
plugins-view-too-many = Der er for mange åbne visninger fra plugins. Luk nogle af de andre.
plugins-view-timed-out = Det tog for lang tid, så det blev stoppet.
plugins-view-session = Session { $id }
