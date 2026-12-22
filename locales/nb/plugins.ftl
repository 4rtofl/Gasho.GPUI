# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Pluginer
plugins-search = Søk på navn eller funksjon
plugins-tab-installed = Installert
plugins-tab-find = Utforsk
plugins-tab-updates = Oppdateringer
plugins-none-match = Ingen pluginer samsvarer.
plugins-none-to-update = Det er ingen pluginer å oppdatere.
plugins-none-installed = Ingen pluginer er installert ennå.
plugins-no-catalog = Det finnes ingen GashoPlugins-katalog.
plugins-catalog-loading = Laster inn katalogen …
plugins-catalog-empty = GashoPlugins har ingen pluginer.
plugins-catalog-not-loaded = Katalogen er ikke lastet inn ennå.
plugins-on-server = Pluginene som er installert på Gasho-serveren.
plugins-catalog-failed = Kunne ikke laste inn katalogen: { $why }

## Updating them all

plugins-update-all = Oppdater alle ({ $count })
plugins-updating-all = Oppdaterer ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Vil du oppdatere { $count } plugin?
   *[other] Vil du oppdatere { $count } pluginer?
}
plugins-update-all-how = De nye versjonene lastes ned fra GashoPlugins og byttes inn én om gangen. Hver av dem begynner å kjøre med en gang, på åpne sider og i gasho-daemon.
plugins-update-all-failed-one = En plugin som ikke kan oppdateres, blir stående som den er, og resten fortsetter.
plugins-update-all-leaving = Hvis du forlater denne siden, blir oppdateringen som pågår, fullført, men pluginene etter den oppdateres ikke.
plugins-confirm-update = Oppdater

## A card and its button

plugins-actions = { $count ->
    [one] { $count } handling
   *[other] { $count } handlinger
}
plugins-asks = Hva den ber Gasho om å gjøre
plugins-install = Installer
plugins-installing = Installerer …
plugins-installed = Installert
plugins-is-installed = Installert
plugins-update = Oppdater
plugins-updating = Oppdaterer …
plugins-updated = Oppdatert

## What a plugin may do, one to a line

plugins-may-input = Sende meldinger til økter
plugins-may-launch = Starte økter
plugins-may-remove-session = Slette økter
plugins-may-remove-worktree = Slette worktreer
plugins-may-notification = Motta varsler fra økter
plugins-may-terminal = Åpne terminaler
plugins-permissions = Tillatelser: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Den kjører ikke på en arbeidsserver.
plugins-old-daemon = En arbeidsserver har en utdatert gasho-daemon.
plugins-not-in-catalog = Den er ikke i GashoPlugins-katalogen.
plugins-absorbed = Dette er nå en del av Gasho. Fjern pluginen.
plugins-two-themes = To eller flere temaer er aktivert, og { $theme } er det som brukes. Deaktiver dem du ikke bruker.
plugins-version-needs-api = { $version } trenger API { $api }.
plugins-needs-api = Denne Gasho kan ikke bruke den (trenger plugin-API { $api }).
plugins-disabled = Den er deaktivert.
plugins-in-development = Under utvikling (lenket fra en mappe)
plugins-web-part = Det den legger til på sidene, kjører ikke i skrivebordsappen (bruk Gasho i en nettleser).

## Its detail

plugins-asks-nothing = Gjør ingenting med økter eller worktreer
plugins-where = Hvor den kjører
plugins-where-everywhere = I appen og på alle arbeidsservere
plugins-where-app = Bare i appen
plugins-open-settings = Åpne innstillingene for denne pluginen
plugins-enabled-at-once = Den aktiveres så snart den er installert.
plugins-detail-installing = Installerer …
plugins-detail-updating = Oppdaterer …
plugins-detail-changing = Endrer …
plugins-update-to = Oppdater til v{ $version }
plugins-enable = Aktiver
plugins-disable = Deaktiver
plugins-remove = Fjern
plugins-remove-link = Fjern (slett lenken)
plugins-disabled-everywhere = Den er deaktivert, så den kjører ikke på noen arbeidsserver.
plugins-no-working-servers = Ingen arbeidsservere er registrert ennå.

## How its part on a working server stands

plugins-state-running = Kjører
plugins-state-stopped = Starter
plugins-state-off = Av
plugins-state-old = gasho-daemon er utdatert
plugins-state-failed = Mislyktes

## Before it is installed

plugins-install-ask = Vil du installere { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Den aktiveres så snart den er installert. Pluginer kjører med de samme tillatelsene som sidene i Gasho selv.
plugins-install-servers = Delen som kjører på arbeidsservere, kjører på alle, også dem du registrerer senere.

## Removing it, with 元に戻す

plugins-removed = Fjernet { $name }
plugins-restored = Gjenopprettet { $name }

## Its settings

plugins-setting-shared = Felles for alle enheter
plugins-not-a-number = Skriv inn et tall.

## Errors

plugins-not-installed-now = Kunne ikke installere den.
plugins-not-updated = Kunne ikke oppdatere den.
plugins-not-updated-to = Kunne ikke oppdatere til { $version }.
plugins-not-removed = Kunne ikke fjerne den.
plugins-failed-why = { $failed } { $why }
plugins-waiting = En annen endring pågår fortsatt.
plugins-is-missing = Pluginen er ikke installert.
plugins-is-disabled = Pluginen er deaktivert.
plugins-api-unsupported = Denne versjonen av plugin-API-et støttes ikke.
plugins-result-unknown = Tilkoblingen til Gasho-serveren ble brutt, så resultatet er ukjent.
