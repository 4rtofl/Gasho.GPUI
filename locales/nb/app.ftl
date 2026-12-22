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
app-notification-open = Åpne

## Before the connection (src/ui/auth.rs)

app-connecting = Kobler til gasho-hub …
app-connect-failed = Kan ikke koble til gasho-hub
app-connect-failed-note = Sjekk URL-en til serveren, og koble til på nytt.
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

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Hjem
app-worktree-not-listed = Dette worktreet er ikke i sidepanelet.
app-worktree-empty = Dette worktreet har ingen økter. Start en med + til høyre for fanene, eller åpne en tidligere samtale på nytt fra historikken til venstre.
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

app-new-name = Nytt navn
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
app-no-server-launches = Ingen arbeidsserver kan starte en økt.
app-folder-missing = Skriv inn en mappe.
app-launched = Startet
app-launched-warning = Startet ({ $warning })
app-launch-failed = Kunne ikke starte
app-launch-failed-why = Kunne ikke starte: { $error }
app-not-launched = Kunne ikke starte.
app-not-launched-in = Ny økt i «{ $worktree }»: { $why }
app-unknown-reason = ukjent årsak
app-register-folder-in-panel = Du kan legge til denne mappen med «Legg til repo» i sidepanelet.
app-register-folder-in-menu = Du kan legge til denne mappen med «Legg til eller fjern repoer …» i filtermenyen.

## The open session (src/ui/mod.rs)

app-result-lost = Tilkoblingen ble brutt før resultatet kom. Send på nytt hvis det ikke kom fram.
app-refused = gasho-hub godtok det ikke: { $error }
app-send-failed = Kunne ikke sende
app-send-failed-why = Kunne ikke sende: { $error }
app-not-sent = Kunne ikke sende.
app-sent-unknown = Tilkoblingen til Gasho-serveren ble brutt, så prompten din ble kanskje ikke sendt. En prompt som kommer fram mens Claude jobber, vises i samtalen når arbeidet er ferdig. Hvis den ikke dukker opp, legger du den tilbake i meldingsfeltet og sender den på nytt.
app-sent-unknown-unread = Tilkoblingen til Gasho-serveren ble brutt, så prompten din ble kanskje ikke sendt. En prompt som kommer fram mens Claude jobber, vises i samtalen når arbeidet er ferdig. Rull opp for å laste inn det som ble sagt mens du var frakoblet. Hvis den ikke er der heller, legger du den tilbake i meldingsfeltet og sender den på nytt.
app-hub-connection-lost = Tilkoblingen til gasho-hub ble brutt.
app-resume-unknown = Tilkoblingen ble brutt, så økten ble kanskje ikke gjenopptatt.
app-stopped = Avbrutt
app-stop-failed = Kunne ikke avbryte
app-task-not-stopped = Kunne ikke stoppe den.
app-task-stop-failed = Kunne ikke stoppe den
app-not-answered = Kunne ikke sende svaret.
app-cancel-failed = Kunne ikke avbryte sendingen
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
app-history-read-failed = Kunne ikke laste inn historikken. { $error }
app-history-resume-failed = Kunne ikke gjenoppta samtalen. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Kunne ikke logge ut: { $error }
app-not-marked-read = Kunne ikke merke som lest: { $error }
app-worktree-not-moved = Kunne ikke flytte «{ $worktree }» ({ $reason }).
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

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Registreringen av denne enheten er ikke lenger gyldig. Registrer den på nytt.
app-hub-too-old = Denne gasho-hub er for gammel. Den bruker protokoll { $protocol }, og denne appen støtter { $from }–{ $to }.
app-hub-too-new = Denne GPUI-appen er for gammel. gasho-hub bruker protokoll { $protocol }, og denne appen støtter { $from }–{ $to }.
app-hub-url = URL-en må begynne med http:// eller https://: { $url }
app-hub-not-there = { $url } svarer ikke som gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, som { $url } peker til, svarer ikke som gasho-hub ({ $why })
app-hub-no-answer = Kan ikke koble til: { $error }
app-hub-unreachable = Kan ikke koble til gasho-hub: { $error }
app-hub-status = { $what } returnerte { $status }
app-hub-status-why = gasho-hub returnerte { $status }: { $why }
app-hub-odd-answer = Svaret fra { $path } har ikke formatet til gasho-hub
app-hub-not-ok = { $path } returnerte ok: false
app-hub-path-unread = Kan ikke lese { $path }: { $error }
app-hub-not-json = Svaret fra { $path } er ikke JSON med { "{" }"hub"{ "}" }
app-hub-not-url = hub i { $path } er ikke en URL: { $value }
app-hub-no-cookie = Svaret fra gasho-hub mangler informasjonskapselen gasho_device
app-hub-answer-unread = Kan ikke lese svaret: { $error }
app-hub-file-unread = Kunne ikke lese filen ({ $status })
app-hub-file-unread-why = Kunne ikke lese filen ({ $status }): { $why }
app-hub-file-cut = Kunne ikke lese hele filen: { $error }
app-hub-file-too-large = Filen er for stor (grense: { $limit } MiB)
app-hub-image-failed = Kunne ikke lese bildet: { $error }
app-hub-image-unread = Kunne ikke lese bildet ({ $status })
app-hub-download-failed = Kunne ikke laste ned filen ({ $status })
app-hub-download-failed-why = Kunne ikke laste ned filen ({ $status }): { $why }
app-hub-save-cut = Kunne ikke lagre hele filen: { $error }
app-hub-save-not-placed = Kunne ikke plassere filen der den skulle lagres: { $error }
app-hub-no-temporary = Kunne ikke opprette en midlertidig fil
app-hub-no-temporary-why = Kunne ikke opprette en midlertidig fil: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Kan ikke koble til { $url }: { $error }
app-ws-cookie = Kan ikke legge det lagrede tokenet i en informasjonskapsel
app-ws-no-wait = Kan ikke sette opp ventingen på WebSocket: { $error }
app-ws-no-thread = Kan ikke starte tråden for WebSocket: { $error }
app-ws-over = Tilkoblingen til gasho-hub er lukket
app-ws-handshake = Tidsavbrudd under håndtrykket
app-ws-ping = gasho-hub svarer ikke på ping
app-ws-closed = gasho-hub lukket tilkoblingen
app-ws-closed-code = gasho-hub lukket tilkoblingen ({ $code })
app-ws-closed-why = gasho-hub lukket tilkoblingen ({ $code }: { $reason })
app-ws-kind = Kan ikke vente på denne typen tilkobling
app-ws-address = Finner ingen adresse for { $host }
