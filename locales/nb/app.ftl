# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } er ferdig
app-notification-error = { $session } stoppet med en feil
app-notification-question = { $session } har et spørsmål til deg
app-notification-plan = { $session } venter på at du godkjenner planen
app-notification-permission = { $session } venter på tillatelse fra deg
app-notification-idle = { $session } er klar for ny prompt
app-notice-done = Ferdig
app-notice-permission = Venter på deg
app-notice-idle = Klar for ny prompt
app-notice-error = Stoppet med en feil
app-notification-open = Åpne

## Before the connection (src/ui/auth.rs)

app-connecting = Kobler til Gasho-serveren …
app-connect-failed = Kan ikke koble til Gasho-serveren
app-connect-failed-note = Prøver på nytt automatisk. Hvis du har endret URL-en, trykker du på «Koble til på nytt».
app-server-url = Server-URL
app-reconnect = Koble til på nytt
app-register-again = Registrer på nytt
app-register-title = Registrer denne enheten
app-register-note = For å bruke Gasho må du registrere denne enheten med en registreringskode.
app-registration-code = Registreringskode
app-device-name = Navn på denne enheten
app-code-how = Skaff en registreringskode på én av disse måtene. En kode er gyldig i 10 minutter og kan bare brukes én gang.
app-code-by-command = Kjør { $command } på Gasho-serveren
app-code-by-device = Åpne Enheter i Gasho på en registrert enhet
app-connects-to = Server: { $url }
app-change-server = Endre

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho-serveren (gasho-hub) er eldre enn denne appen, så noe vil ikke fungere som det skal. Oppdater Gasho-serveren under Enheter.
app-outdated = GPUI-appen (gasho-gpui) er eldre enn Gasho-serveren, så noe vil ikke fungere som det skal. Oppdater GPUI-appen.
app-open-devices = Åpne Enheter
app-open-releases = Åpne utgivelsene av GPUI-appen
app-list-unread-newer = Kunne ikke lese den nye listen fra Gasho-serveren (gasho-hub). Den forrige listen vises, så noe av innholdet er utdatert.
app-list-unread-first = Kunne ikke lese listen fra Gasho-serveren (gasho-hub), så arbeidsservere og økter kan ikke vises.
app-list-unread-update = { $told } Oppdater GPUI-appen og Gasho-serveren til de nyeste versjonene.
app-list-unread = Kunne ikke lese listen.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } er tilgjengelig. Oppdater appen på samme måte som du installerte den.
app-update-by-package = { $version } er tilgjengelig. Oppdater appen med denne kommandoen.
app-update-move-app = { $version } er tilgjengelig. Hvis du vil oppdatere herfra, flytter du { $app }.app til mappen Apper og åpner appen på nytt.
app-update-downloading = Laster ned { $version } ({ $percent }{ "\u00A0" }%)
app-update-checking = Sjekker { $version } …
app-update-ready = { $version } er klar. Hvis du åpner appen på nytt, mister du tekst du ikke har sendt.
app-update-ready-unsaved = { $version } er klar. Hvis du åpner appen på nytt, mister du tekst du ikke har sendt, og filendringer du ikke har lagret.
app-update-leave = Åpne på nytt
app-update-leaving = Åpner på nytt med { $version } …
app-update-failed = Kunne ikke oppdatere til { $version }. { $why }.
app-update-again = Prøv igjen
app-update-open-release = Åpne utgivelsen
app-update-did-not-start = { $version } startet ikke, så appen gikk tilbake til { $this }.
app-update-not-put = Kunne ikke bytte til { $version }, så appen ble åpnet på nytt med { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Hjem
app-worktree-not-listed = Dette worktreet er ikke i sidepanelet.
app-worktree-empty = Dette worktreet har ingen økter. Start en med + til høyre for fanene, eller åpne en tidligere samtale på nytt fra historikken til venstre.
app-worktree-empty-without-tabs = Dette worktreet har ingen økter. Start en, eller åpne en tidligere samtale på nytt fra historikken til venstre på raden over.
app-worktree-of-registered = Dette worktreet hører til et repo du har lagt til, så det vises i sidepanelet så lenge Git har det på listen.
app-worktree-of-registered-named = Dette worktreet hører til et repo du har lagt til ({ $repo }), så det vises i sidepanelet så lenge Git har det på listen.
app-worktree-forget = Fjern fra sidepanelet
app-session-starting = Starter økten. Den vises om et øyeblikk.
app-session-not-gasho = Denne økten vises ikke fordi den ikke ble startet fra Gasho.
app-session-missing = Fant ikke denne økten. Den er avsluttet, eller så er ikke gasho-daemon på denne arbeidsserveren tilkoblet.
app-session-missing-on = Fant ikke denne økten. Den er avsluttet, eller så er ikke gasho-daemon på { $server } tilkoblet.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Søk etter worktreer, økter og handlinger
app-palette-none = Ingen treff på «{ $query }»
app-palette-move = Naviger
app-palette-run = Kjør
app-palette-toggle = Åpne eller lukk
app-palette-actions = Handlinger
app-palette-pages = Sider
app-palette-worktrees = Worktreer
app-palette-sessions = Økter
app-palette-open-sidebar = Åpne sidepanelet
app-palette-fold-sidebar = Skjul sidepanelet
app-palette-next = Gå til neste worktree
app-palette-no-next = Dette er det siste worktreet i sidepanelet.
app-palette-previous = Gå til forrige worktree
app-palette-no-previous = Dette er det første worktreet i sidepanelet.
app-palette-next-session = Gå til neste økt
app-palette-no-next-session = Dette er den siste økten i sidepanelet.
app-palette-previous-session = Gå til forrige økt
app-palette-no-previous-session = Dette er den første økten i sidepanelet.
app-palette-delete-session = Slett den åpne økten …
app-palette-no-session = Tilgjengelig når en økt er åpen.
app-palette-new-session = Ny økt …
app-palette-repos = Legg til eller fjern repoer …
app-palette-clone = Klon et repo …
app-palette-settings = Innstillinger
app-palette-accounts = Kontoer
app-palette-branch = Gren { $branch }
app-palette-folder = Mappe { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = Navn på ny overskrift
app-heading-name = Navn på overskriften
app-filter-conversations = Filtrer på prompt eller første linje
app-search-settings = Søk i innstillinger
app-login-code = Kode
app-api-name = Eksempel: Firmaets inferensserver
app-reaction-name = Eksempel: epic-review
app-folder-name = Eksempel: my-workspace
app-clone-repo = owner/name eller en GitHub-URL
app-clone-folder = Navnet på repoet hvis feltet er tomt
app-other-answer = Annet (svar med egne ord)
app-plan-feedback = Skriv hva som bør endres, så lager Claude en ny plan
app-screen-feedback = Fortell { $agent } hvorfor, eller hva som skal gjøres i stedet (valgfritt)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = For å bruke den må du angi en modell og en API-nøkkel i ~/.qwen/ på { $server }.
app-agent-needs-login = For å bruke den må du kjøre { $command } på { $server }.
app-agent-not-checked = Kan ikke sjekke { $agent } på { $server }.
app-launch-tip = { $action }: { $agent } (høyreklikk eller trykk og hold for å velge agent)
app-folder-missing = Skriv inn en mappe.
app-launched = Startet
app-launched-warning = Startet ({ $warning })
app-not-launched = Kunne ikke starte.
app-not-launched-in = Ny økt i «{ $worktree }»: { $why }
app-unknown-reason = ukjent årsak
app-register-folder-in-panel = Du kan legge til denne mappen med «Legg til repo» i sidepanelet.
app-register-folder-in-menu = Du kan legge til denne mappen med «Legg til eller fjern repoer …» i filtermenyen.

## The open session (src/ui/mod.rs)

app-send-failed = Kunne ikke sende
app-not-sent = Kunne ikke sende.
app-task-not-stopped = Kunne ikke stoppe den.
app-not-answered = Kunne ikke sende svaret.
app-cancel-failed = Kunne ikke avbryte sendingen.
app-background-not-kept = Kunne ikke lagre om bakgrunnslisten er åpen. { $error }
app-skills-outdated = gasho-daemon på denne arbeidsserveren er for gammel til å foreslå skills. Oppdater gasho-daemon.
app-skills-failed = Kunne ikke laste inn skills: { $error }
app-skills-not-loaded = ukjent årsak
app-skills-loading = Laster inn skills …

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Kan ikke legge ved filer i denne økten.
app-attach-remove = Kan ikke legge ved filer i denne økten. Fjern vedleggene.
app-attach-pick = Velg filer du vil legge ved
app-attach-pick-failed = Kunne ikke åpne filvelgeren: { $error }
app-save-where-failed = Kunne ikke åpne lagringsdialogen: { $error }
app-file-saved = Lagret: { $path }
app-file-not-saved = Kunne ikke lagre: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Kunne ikke laste inn de tidligere samtalene.
app-history-not-reopened = Kunne ikke åpne samtalen på nytt.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Kunne ikke logge ut: { $error }
app-worktree-not-moved = Kunne ikke flytte { $worktrees } ({ $reason }).
app-worktree-not-moved-first = «{ $worktree }»
app-worktree-not-moved-next = { $worktrees }, «{ $worktree }»
app-sidebar-not-kept = Kunne ikke lagre tilstanden til sidepanelet. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Tilgjengelig
app-agent-logged-out = Ikke logget inn
app-agent-unknown = Kunne ikke sjekke tilstanden
app-agy-missing = Finner ikke agy (legg den i PATH, eller la GASHO_AGY_BIN peke på den)
app-agy-hub-outdated = Oppdater Gasho-serveren til { $version } eller nyere for å bruke den

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Åpen
app-ref-draft = Utkast
app-ref-done = Fullført
app-ref-not-planned = Ikke planlagt
app-ref-merged = Flettet
app-ref-closed = Lukket
app-ref-issue-opened = åpnet issuen { $date }
app-ref-pr-opened = åpnet PR-en { $date }
app-ref-pr-merged = · lukket { $date }
app-ref-files = { $count ->
    [one] { $count } fil
   *[other] { $count } filer
}
app-ref-no-changes = Ingen endringer
app-ref-sub-issues = Sub-issues { $done }/{ $total }
app-ref-no-sub-issues = Ingen sub-issues
app-ref-comments = { $count ->
    [one] { $count } kommentar
   *[other] { $count } kommentarer
}
app-ref-closed-on = Lukket { $date }
app-ref-missing = Finner ikke #{ $number }
app-ref-failed = Kunne ikke hente fra GitHub
app-ref-gh-logged-out = gh er ikke logget inn på denne maskinen. Kjør gh auth login i en terminal for å se dette.
app-ref-rate-limit = API-grensen er nådd. Prøv igjen om en stund.
app-ref-gh-missing = gh er ikke installert på denne maskinen.

## Small parts

app-resize-tip = Dra for å endre bredden (dobbeltklikk for å tilbakestille)
app-undo = Angre
app-badge = { $count ->
    [one] { $count } økt venter på deg
   *[other] { $count } økter venter på deg
}
app-desktop-comment = Den native appen for { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Kan ikke finne ut hvor innstillingsfilen skal ligge (angi { $variable })
app-config-failed = Kan ikke lese eller skrive innstillingsfilen: { $error }
app-settings-not-kept = Kunne ikke lagre innstillingene. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Denne enheten er ikke registrert.
app-hub-shuts-out = Gasho-serveren tillater ikke tilkoblinger fra nettverket til denne enheten. Sjekk innstillingene til serveren (GASHO_ALLOW_NETS), eller bruk en URL som begynner med https:// i stedet.
app-hub-too-old = Denne gasho-hub er for gammel. Den bruker protokoll { $protocol }, og denne appen støtter { $from }–{ $to }.
app-hub-too-new = Denne GPUI-appen er for gammel. gasho-hub bruker protokoll { $protocol }, og denne appen støtter { $from }–{ $to }.
app-hub-url = URL-en må begynne med http:// eller https://: { $url }
app-hub-not-there = { $url } svarer ikke som en Gasho-server ({ $why }). { $then }
app-hub-not-where-told = { $hub }, som { $url } peker til, svarer ikke som en Gasho-server ({ $why })
app-hub-unreachable = Kan ikke koble til Gasho-serveren.
app-hub-status = { $path } returnerte { $status }
app-hub-status-alone = Gasho-serveren returnerte { $status }
app-hub-status-why = Gasho-serveren returnerte { $status }: { $why }
app-hub-odd-answer = Svaret fra { $path } har ikke formatet til en Gasho-server
app-hub-not-ok = { $path } returnerte ok: false
app-hub-not-json = Svaret fra { $path } er ikke JSON med { "{" }"hub"{ "}" }
app-hub-not-url = hub i { $path } er ikke en URL: { $value }
app-hub-redirect-not-followed = Appen bytter ikke automatisk til adressen { $path } videresender til. Hvis du har flyttet serveren, registrerer du enheten på nytt med den nye URL-en.
app-hub-not-followed = Appen bytter ikke automatisk til { $hub }, som { $path } peker til. Hvis du har flyttet serveren, registrerer du enheten på nytt med den nye URL-en.
app-hub-no-cookie = Svaret fra Gasho-serveren mangler informasjonskapselen gasho_device
app-hub-refused-too-often = For mange forsøk. Vent noen minutter, og skriv inn koden på nytt.
app-hub-refused-code = Koden er feil, allerede brukt eller utløpt.
app-hub-refused = Feil ({ $status }): { $why }
app-hub-answer-unread = Kan ikke lese svaret: { $error }
app-hub-file-unread = Kunne ikke lese filen ({ $status })
app-hub-file-unread-why = Kunne ikke lese filen ({ $status }): { $why }
app-hub-file-cut = Kunne ikke lese hele filen: { $error }
app-hub-file-cut-or-changed = Forbindelsen ble brutt underveis, eller filen ble endret under lesingen
app-hub-file-size-unknown = Kunne ikke finne ut hvor stor filen er
app-hub-file-refused = Arbeidsserveren kunne ikke lese denne filen (403)
app-hub-file-gone = Filen finnes ikke (den er slettet eller flyttet)
app-hub-file-offline = Kunne ikke lese filen fordi arbeidsserveren er frakoblet (503)
app-hub-file-no-answer = Arbeidsserveren svarte ikke (504)
app-hub-file-too-large = Filen er for stor (grense: { $limit } MiB)
app-hub-image-failed = Kunne ikke lese bildet: { $error }
app-hub-image-unread = Kunne ikke lese bildet ({ $status })
app-hub-download-failed = Kunne ikke laste ned filen ({ $status })
app-hub-download-failed-why = Kunne ikke laste ned filen ({ $status }): { $why }
app-hub-save-cut = Kunne ikke lagre hele filen: { $error }
app-hub-save-not-placed = Kunne ikke plassere filen der den skulle lagres: { $error }
app-hub-no-temporary = Kunne ikke opprette en midlertidig fil
app-hub-no-temporary-why = Kunne ikke opprette en midlertidig fil: { $error }
app-hub-no-connection = Kan ikke koble til gasho-hub: { $error }
app-hub-component-refused = Kunne ikke laste ned komponenten ({ $status })
app-hub-component-refused-why = Kunne ikke laste ned komponenten ({ $status }): { $why }
app-hub-component-failed = Kunne ikke laste ned komponenten: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = En annen oppdatering pågår. Vent til den er ferdig.
app-update-unreachable = Kan ikke koble til nedlastingskilden: { $error }
app-update-status = Nedlastingskilden returnerte { $status }
app-update-answer-unread = Kan ikke lese svaret fra nedlastingskilden: { $error }
app-update-cut = Nedlastingen ble avbrutt: { $error }
app-update-no-folder = Kan ikke opprette en mappe for oppdateringen: { $error }
app-update-no-lock = Kan ikke få låsen for oppdateringen: { $error }
app-update-not-written = Kan ikke lagre nedlastingen: { $error }
app-update-wrong-size = { $file } er { $came } B, men ifølge nedlastingskilden skal størrelsen være { $told } B
app-update-wrong-sha256 = SHA-256 for { $file } stemmer ikke med den nedlastingskilden oppgir
app-update-not-unpacked = Kan ikke pakke ut { $file }: { $error }
app-update-bad-path = Arkivet inneholder en lenke, eller en bane som fører ut av arkivet: { $path }
app-update-without-app = { $file } inneholder ikke denne appen
app-update-no-program = Arkivet inneholder ingen kjørbar fil
app-update-not-run = Kan ikke kjøre den nye versjonen: { $error }
app-update-run-failed = Kan ikke kjøre den nye versjonen ({ $status })
app-update-says-nothing = Den nye versjonen oppgir ikke hvilken app den er
app-update-says-unread = Kan ikke lese svaret fra den nye versjonen
app-update-other-app = Arkivet inneholder { $found }, ikke { $told }
app-update-not-started = Kan ikke starte oppdateringsprosessen: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Kan ikke koble til { $url }: { $error }
app-ws-cookie = Kan ikke legge det lagrede tokenet i en informasjonskapsel
app-ws-no-wait = Kan ikke sette opp ventingen på WebSocket: { $error }
app-ws-no-thread = Kan ikke starte tråden for WebSocket: { $error }
app-ws-handshake = Tidsavbrudd under håndtrykket
app-ws-ping = gasho-hub svarer ikke på ping
app-ws-closed = gasho-hub lukket tilkoblingen
app-ws-closed-code = gasho-hub lukket tilkoblingen ({ $code })
app-ws-closed-why = gasho-hub lukket tilkoblingen ({ $code }: { $reason })
app-ws-cut = Tilkoblingen til gasho-hub ble brutt
app-ws-kind = Kan ikke vente på denne typen tilkobling
app-ws-address = Finner ingen adresse for { $host }
app-ws-full = Kunne ikke sende, fordi gasho-hub ikke tar imot meldinger
app-ws-too-large = Kunne ikke sende meldingen, fordi den er for stor

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Siden mangler gashoHost
app-page-version = Versjonene av gashoHost stemmer ikke overens (siden: { $page }, denne appen: { $app })
app-page-stopped = Appen stoppet: { $error }
app-page-no-reason = Siden oppga ingen årsak
app-page-no-answer = Siden svarte ikke
app-direct-registers-both = gasho-daemon på denne maskinen registreres også, og overskriftene og innstillingene beholdes.
app-direct-back = Bruk uten å registrere
app-direct-moved = gasho-daemon på denne maskinen er registrert på en Gasho-server. Registrer også denne enheten for å fortsette der du slapp.
app-direct-not-registered = Kunne ikke registrere gasho-daemon på denne maskinen: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Android-appen oppga ingen host
