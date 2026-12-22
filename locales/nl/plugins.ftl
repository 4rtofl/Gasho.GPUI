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
plugins-permissions = Rechten: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Draait niet op een werkserver.
plugins-old-daemon = Een werkserver heeft een oude gasho-daemon.
plugins-not-in-catalog = Staat niet in de catalogus van GashoPlugins.
plugins-absorbed = Zit nu in Gasho zelf. Verwijder de plug-in.
plugins-two-themes = Er zijn twee of meer thema’s ingeschakeld. In gebruik is { $theme }. Schakel de thema’s uit die je niet gebruikt.
plugins-version-needs-api = { $version } vereist API { $api }.
plugins-needs-api = Werkt niet met deze Gasho (vereist plug-in-API { $api }).
plugins-disabled = Uitgeschakeld.
plugins-in-development = In ontwikkeling (gelinkt vanuit een map)
plugins-web-part = Het schermgedeelte werkt niet in de desktop-app van Gasho (wel in Gasho in een browser).

## Its detail

plugins-asks-nothing = Doet niets met sessies of worktrees
plugins-where = Waar de plug-in draait
plugins-where-everywhere = In de app en op elke werkserver
plugins-where-app = Alleen in de app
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
plugins-waiting = Er loopt nog een andere wijziging.
plugins-is-missing = De plug-in is niet geïnstalleerd.
plugins-is-disabled = De plug-in is uitgeschakeld.
plugins-api-unsupported = Deze versie van de plug-in-API wordt niet ondersteund.
plugins-result-unknown = De verbinding met de Gasho-server is verbroken, dus het resultaat is onbekend.
