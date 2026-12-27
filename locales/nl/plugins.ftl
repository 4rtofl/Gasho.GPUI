# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plug-ins
plugins-search = Zoeken op naam of functie
plugins-tab-installed = Geïnstalleerd
plugins-tab-find = Ontdekken
plugins-tab-updates = Updates
plugins-none-match = Geen plug-ins gevonden.
plugins-none-to-update = Er zijn geen plug-ins om bij te werken.
plugins-none-installed = Er zijn nog geen plug-ins geïnstalleerd.
plugins-no-catalog = Er is geen catalogus van GashoPlugins.
plugins-catalog-loading = Catalogus laden…
plugins-catalog-empty = GashoPlugins heeft geen plug-ins.
plugins-catalog-not-loaded = De catalogus is nog niet geladen.
plugins-on-server = De plug-ins die op de Gasho-server zijn geïnstalleerd.
plugins-catalog-failed = Kon de catalogus niet laden: { $why }

## Updating them all

plugins-update-all = Alles bijwerken ({ $count })
plugins-updating-all = Bijwerken ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] { $count } plug-in bijwerken?
   *[other] { $count } plug-ins bijwerken?
}
plugins-update-all-how = De nieuwe versies worden een voor een van GashoPlugins gedownload en vervangen de oude. Elke nieuwe versie draait meteen, op geopende schermen en in gasho-daemon.
plugins-update-all-failed-one = Een plug-in die niet kan worden bijgewerkt, blijft zoals die is en de rest gaat door.
plugins-update-all-leaving = Als je dit scherm verlaat, wordt de huidige plug-in nog bijgewerkt, maar de volgende niet meer.
plugins-confirm-update = Bijwerken

## A card and its button

plugins-actions = { $count ->
    [one] { $count } actie
   *[other] { $count } acties
}
plugins-asks = Wat de plug-in Gasho laat doen
plugins-runs = Opdrachten die de plug-in uitvoert
plugins-install = Installeren
plugins-installing = Installeren…
plugins-installed = Geïnstalleerd
plugins-is-installed = Geïnstalleerd
plugins-update = Bijwerken
plugins-updating = Bijwerken…
plugins-updated = Bijgewerkt

## What a plugin may do, one to a line

plugins-may-input = Berichten naar sessies versturen
plugins-may-launch = Sessies starten
plugins-may-remove-session = Sessies verwijderen
plugins-may-remove-worktree = Worktrees verwijderen
plugins-may-notification = Meldingen van sessies ontvangen
plugins-may-terminal = Terminals openen
plugins-may-process = Opdrachten uitvoeren
plugins-may-github-read = Van GitHub lezen
plugins-may-github-write = Naar GitHub schrijven
plugins-may-files-read = Bestanden in repository’s lezen
plugins-may-session-read = Gesprekken van sessies lezen
plugins-may-session-ask = Vragen stellen aan een kopie van een sessie
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = Rechten: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Draait niet op een werkserver.
plugins-old-daemon = Een werkserver heeft een oude gasho-daemon.
plugins-old-daemons = De gasho-daemon op { $servers } is te oud, dus deze versie werkt daar niet. Werk eerst gasho-daemon bij.
plugins-old-daemons-of-all = De gasho-daemon op { $servers } is te oud, dus de nieuwe versies van deze plug-ins werken daar niet: { $plugins }. Werk eerst gasho-daemon bij.
plugins-not-in-catalog = Staat niet in de catalogus van GashoPlugins.
plugins-absorbed = Zit nu in Gasho zelf. Verwijder de plug-in.
plugins-two-themes = Er zijn twee of meer thema’s ingeschakeld. In gebruik is { $theme }. Schakel de thema’s uit die je niet gebruikt.
plugins-version-needs-api = { $version } vereist API { $api }.
plugins-needs-api = Werkt niet met deze Gasho (vereist plug-in-API { $api }).
plugins-disabled = Uitgeschakeld.
plugins-in-development = In ontwikkeling (gelinkt vanuit een map)
plugins-web-part = Het schermgedeelte werkt niet in de desktop-app van Gasho (wel in Gasho in een browser).
plugins-component-views = Het schermgedeelte werkt niet in deze Gasho (wel in Gasho Canary).

## Its detail

plugins-asks-nothing = Doet niets met sessies of worktrees
plugins-where = Waar de plug-in draait
plugins-where-everywhere = In de app en op elke werkserver
plugins-where-app = Alleen in de app
plugins-where-hub = In de app en op de Gasho-server
plugins-where-hub-and-everywhere = In de app, op de Gasho-server en op elke werkserver
plugins-where-unknown = Draait mogelijk ook buiten de app
plugins-open-settings = Instellingen van deze plug-in openen
plugins-enabled-at-once = Wordt meteen na het installeren ingeschakeld.
plugins-detail-installing = Installeren…
plugins-detail-updating = Bijwerken…
plugins-detail-changing = Wijzigen…
plugins-update-to = Bijwerken naar v{ $version }
plugins-enable = Inschakelen
plugins-disable = Uitschakelen
plugins-remove = Verwijderen
plugins-remove-link = Verwijderen (alleen de link)
plugins-disabled-everywhere = Uitgeschakeld, dus de plug-in draait op geen enkele werkserver.
plugins-no-working-servers = Er zijn nog geen werkservers geregistreerd.

## How its part on a working server stands

plugins-state-running = Actief
plugins-state-stopped = Wordt gestart
plugins-state-off = Uit
plugins-state-old = gasho-daemon is verouderd
plugins-state-failed = Mislukt

## Before it is installed

plugins-install-ask = { $name } installeren?
plugins-version-description = { $version } · { $description }
plugins-install-note = De plug-in wordt meteen na het installeren ingeschakeld. Plug-ins draaien met dezelfde rechten als de eigen schermen van Gasho.
plugins-install-servers = Het deel dat op werkservers draait, draait op alle werkservers, ook op die je later registreert.

## Removing it, with 元に戻す

plugins-removed = { $name } is verwijderd
plugins-restored = { $name } is teruggezet

## Its settings

plugins-setting-shared = Gedeeld door alle apparaten
plugins-not-a-number = Voer een getal in.

## Errors

plugins-not-installed-now = Installeren is niet gelukt.
plugins-not-updated = Bijwerken is niet gelukt.
plugins-not-updated-to = Bijwerken naar { $version } is niet gelukt.
plugins-not-removed = Verwijderen is niet gelukt.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = De plug-in is niet geïnstalleerd.
plugins-is-disabled = De plug-in is uitgeschakeld.
plugins-api-unsupported = Deze versie van de plug-in-API wordt niet ondersteund.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Deze plug-in heeft geen component die in de app draait (app).
plugins-part-newer-api = Deze Gasho kan het app-deel van plug-ins uitvoeren tot en met plug-in-API { $api } (deze plug-in vereist { $wanted }).
plugins-part-disabled = { $name } is uitgeschakeld.
plugins-part-unavailable = Het app-deel van plug-ins kan niet op deze machine draaien.
plugins-part-not-here = Het app-deel van plug-ins kan niet op dit scherm draaien.
plugins-part-no-wasmtime = Kon wasmtime niet gereedmaken: { $error }
plugins-part-no-thread = Kan de thread van de plug-in niet starten: { $error }
plugins-part-no-runtime = Kan de runtimeomgeving van de plug-in niet gereedmaken: { $error }
plugins-part-stopped = De plug-in is gestopt.
plugins-part-panicked = De plug-in is gestopt, omdat Gasho een probleem had bij het uitvoeren ervan.
plugins-part-failed = Er is iets misgegaan. Bekijk het logboek van Gasho voor meer informatie.
plugins-component-wrong-shape = De component heeft niet het juiste formaat: { $error }
plugins-component-too-large = De component is te groot ({ $size } B).
plugins-component-unread = Kon de component niet lezen: { $error }
plugins-call-no-answer = De Gasho-server gaf geen antwoord.
plugins-call-not-sent = Versturen naar de Gasho-server is niet gelukt.
plugins-call-bad-json = De waarde is geen JSON.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Deze weergave bestaat niet meer. Open de weergave opnieuw.
plugins-view-unknown-part = Deze versie van Gasho kan dit onderdeel niet tonen
plugins-view-bad-tree = De boomstructuur van de weergave heeft niet het juiste formaat.
plugins-view-no-part = Het deel van de plug-in dat deze weergave verzorgt, is niet actief.
plugins-view-starting = Starten…
plugins-view-old-daemon = De gasho-daemon op deze werkserver is te oud om deze plug-in uit te voeren. Werk gasho-daemon bij.
plugins-view-part-failed = Kon de plug-in niet uitvoeren.
plugins-view-server-missing = Kan de werkserver van deze weergave niet vinden.
plugins-view-server-offline = Geen verbinding met { $server }, dus deze weergave kan niet worden getoond.
plugins-view-unusable = Deze weergave kan niet worden getoond, omdat { $plugin } niet kan worden gebruikt op { $server } ({ $why }).
plugins-view-why-old = de versie die daar draait, ondersteunt deze weergave niet
plugins-view-why-not-there = daar niet geïnstalleerd
plugins-view-too-many = Er staan te veel weergaven van plug-ins open. Sluit andere weergaven.
plugins-view-timed-out = Dit duurde te lang en is daarom gestopt.
plugins-view-offline = De werkserver is offline. Zodra die weer verbonden is, kun je verdergaan waar je was gebleven.
plugins-view-still-loading = De weergave wordt nog geladen. Wacht even en probeer het opnieuw.
plugins-view-not-sent-why = Versturen is niet gelukt. { $why }
plugins-view-hub-lost-unsent = Versturen is niet gelukt, omdat de verbinding met de Gasho-server is verbroken.
plugins-view-server-lost = De verbinding met de werkserver is verbroken, dus het resultaat is onbekend.
plugins-view-server-lost-unsent = Versturen is niet gelukt, omdat de verbinding met de werkserver is verbroken.
plugins-view-part-lost = De plug-in is gestopt, dus het resultaat is onbekend.
plugins-view-part-lost-unsent = Versturen is niet gelukt, omdat de plug-in is gestopt.
plugins-view-no-terminal = De terminal van deze sessie is niet geopend.
plugins-number-between = Voer een getal van { $min } tot en met { $max } in.
plugins-number-at-least = Voer een getal van minimaal { $min } in.
plugins-number-at-most = Voer een getal van maximaal { $max } in.
plugins-view-board-keys = Verplaats de kaart met de pijltoetsen en zet die neer met Enter. Met Esc gaat de kaart terug.
plugins-view-menu = Menu
plugins-view-details = Details
plugins-view-pick = Kiezen
plugins-view-choose = Maak een keuze
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = { $name } weghalen
plugins-view-lines-before = { $count ->
    [one] { $count } eerdere regel tonen
   *[other] { $count } eerdere regels tonen
}
plugins-view-lines-after = { $count ->
    [one] Nog { $count } regel tonen
   *[other] Nog { $count } regels tonen
}
plugins-view-bad-image = Kan deze indeling niet lezen
plugins-view-filter = Filteren
plugins-view-create = “{ $name }” maken
plugins-view-picker-loading = Laden…
plugins-view-picker-none = Niets gevonden.
plugins-view-picker-more = Er zijn er meer. Typ verder aan de naam.
plugins-view-picker-apply = Toepassen
plugins-view-unknown-server = Onbekende werkserver: { $server }.
plugins-view-no-session = Deze sessie ({ $id }) is niet te vinden. De sessie is beëindigd of gasho-daemon op de werkserver ervan is niet verbonden.
plugins-view-no-worktree = Deze worktree ({ $path }) is niet te vinden.
plugins-view-one-talk = Een weergave kan maar één gesprek tonen.
plugins-view-not-managed = Deze sessie wordt niet getoond, omdat die niet vanuit Gasho is gestart.
plugins-view-may-not-send = { $plugin } heeft geen rechten om berichten naar sessies te versturen (permissions in gasho-plugin.json).
plugins-view-talk-unread = Kon het gesprek niet lezen: { $why }
plugins-view-talk-waits = Wacht op jou. Antwoord op het scherm van de sessie.
plugins-view-talk-works = Bezig…
plugins-no-page = Deze pagina bestaat niet.
plugins-no-panel = Dit paneel bestaat niet.
plugins-no-settings = Er is geen instellingenscherm.
plugins-no-tile = Deze tegel bestaat niet.
plugins-no-view = Deze weergave bestaat niet.
plugins-not-on-server = Deze plug-in is niet geïnstalleerd op de Gasho-server.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Kon “{ $session }” niet verplaatsen ({ $why }).
