# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } er færdig
app-notification-error = { $session } stoppede med en fejl
app-notification-question = { $session } har et spørgsmål til dig
app-notification-plan = { $session } venter på, at du godkender planen
app-notification-permission = { $session } venter på din tilladelse
app-notification-idle = { $session } er klar til input
app-notification-open = Åbn

## Before the connection (src/ui/auth.rs)

app-connecting = Opretter forbindelse til gasho-hub…
app-connect-failed = Kan ikke oprette forbindelse til gasho-hub
app-connect-failed-note = Tjek serverens URL, og opret forbindelse igen.
app-server-url = Serverens URL
app-reconnect = Opret forbindelse igen
app-register-again = Registrer igen
app-register-title = Registrer denne enhed
app-register-note = For at bruge Gasho skal du registrere enheden med en registreringskode.
app-registration-code = Registreringskode
app-device-name = Enhedens navn
app-code-how = Få en registreringskode på en af disse måder. En kode kan bruges én gang inden for 10 minutter.
app-code-by-command = Kør { $command } på Gasho-serveren
app-code-by-device = Åbn Enheder i Gasho på en registreret enhed
app-connects-to = Server: { $url }
app-change-server = Skift

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho-serveren (gasho-hub) er ældre end denne app, så noget virker ikke, som det skal. Opdater Gasho-serveren under Enheder.
app-outdated = GPUI-appen (gasho-gpui) er ældre end Gasho-serveren, så noget virker ikke, som det skal. Opdater GPUI-appen.
app-open-devices = Åbn Enheder
app-open-releases = Åbn GPUI-appens udgivelser

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Hjem
app-worktree-not-listed = Dette worktree er ikke i sidepanelet.
app-worktree-empty = Dette worktree har ingen sessioner. Start en med + til højre for fanerne, eller genåbn en tidligere samtale fra historikken til venstre.
app-worktree-of-registered = Dette worktree hører til et repository, du har tilføjet, så det bliver i sidepanelet, så længe det er på Gits liste.
app-worktree-of-registered-named = Dette worktree hører til et repository, du har tilføjet ({ $repo }), så det bliver i sidepanelet, så længe det er på Gits liste.
app-worktree-forget = Fjern fra sidepanelet
app-session-starting = Starter sessionen. Den vises om lidt.
app-session-not-gasho = Sessionen vises ikke, fordi den ikke blev startet fra Gasho.
app-session-missing = Sessionen blev ikke fundet. Enten er den afsluttet, eller også er gasho-daemon på denne arbejdsserver ikke forbundet.
app-session-missing-on = Sessionen blev ikke fundet. Enten er den afsluttet, eller også er gasho-daemon på { $server } ikke forbundet.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Søg efter worktrees, sessioner og handlinger
app-palette-none = Intet matcher “{ $query }”
app-palette-move = Naviger
app-palette-run = Kør
app-palette-toggle = Åbn eller luk
app-palette-actions = Handlinger
app-palette-pages = Sider
app-palette-worktrees = Worktrees
app-palette-sessions = Sessioner
app-palette-open-sidebar = Åbn sidepanelet
app-palette-fold-sidebar = Fold sidepanelet sammen
app-palette-next = Gå til næste worktree
app-palette-no-next = Dette er det sidste worktree i sidepanelet.
app-palette-previous = Gå til forrige worktree
app-palette-no-previous = Dette er det første worktree i sidepanelet.
app-palette-delete-session = Slet den åbne session…
app-palette-no-session = Kan bruges, når en session er åben.
app-palette-new-session = Ny session…
app-palette-repos = Tilføj eller fjern repositories…
app-palette-clone = Klon et repository…
app-palette-settings = Indstillinger
app-palette-accounts = Konti
app-palette-branch = Branch { $branch }
app-palette-folder = Mappe { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = Nyt navn
app-new-heading-name = Navn på ny overskrift
app-heading-name = Overskriftens navn
app-filter-conversations = Filtrer efter prompt eller første linje
app-search-settings = Søg i indstillinger
app-login-code = Kode
app-api-name = Eksempel: Firmaets inferensserver
app-reaction-name = Eksempel: epic-review
app-folder-name = Eksempel: my-workspace
app-clone-repo = owner/name eller en GitHub-URL
app-clone-folder = Repositoryets navn, hvis feltet er tomt
app-other-answer = Andet (svar med dine egne ord)
app-plan-feedback = Skriv, hvad der skal ændres, så laver Claude en ny plan
app-screen-feedback = Fortæl { $agent } hvorfor, eller hvad der skal gøres i stedet (valgfrit)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = For at bruge den skal du angive en model og en API-nøgle i ~/.qwen/ på { $server }.
app-agent-needs-login = For at bruge den skal du køre { $command } på { $server }.
app-agent-not-checked = Kan ikke tjekke { $agent } på { $server }.
app-launch-tip = { $action }: { $agent } (højreklik eller hold nede for at vælge en agent)
app-no-server-launches = Ingen arbejdsserver kan starte en session.
app-folder-missing = Angiv en mappe.
app-launched = Startet
app-launched-warning = Startet ({ $warning })
app-launch-failed = Kunne ikke starte sessionen
app-launch-failed-why = Kunne ikke starte sessionen: { $error }
app-not-launched = Kunne ikke starte sessionen.
app-not-launched-in = Ny session i “{ $worktree }”: { $why }
app-unknown-reason = ukendt årsag
app-register-folder-in-panel = Du kan tilføje mappen via “Tilføj repository” i sidepanelet.
app-register-folder-in-menu = Du kan tilføje mappen via “Tilføj eller fjern repositories…” i filtermenuen.

## The open session (src/ui/mod.rs)

app-result-lost = Forbindelsen blev afbrudt, før resultatet kom. Hvis det ikke gik igennem, så send det igen.
app-refused = gasho-hub accepterede det ikke: { $error }
app-send-failed = Kunne ikke sende
app-send-failed-why = Kunne ikke sende: { $error }
app-not-sent = Kunne ikke sende.
app-sent-unknown = Forbindelsen til Gasho-serveren blev afbrudt, så din prompt er måske ikke sendt. En prompt, der når frem, mens Claude arbejder, vises i samtalen, når arbejdet er færdigt. Hvis den ikke dukker op, så læg den tilbage i beskedfeltet, og send den igen.
app-sent-unknown-unread = Forbindelsen til Gasho-serveren blev afbrudt, så din prompt er måske ikke sendt. En prompt, der når frem, mens Claude arbejder, vises i samtalen, når arbejdet er færdigt. Rul op for at indlæse det, der blev sagt, mens forbindelsen var afbrudt. Hvis den heller ikke er der, så læg den tilbage i beskedfeltet, og send den igen.
app-hub-connection-lost = Forbindelsen til gasho-hub blev afbrudt.
app-resume-unknown = Forbindelsen blev afbrudt, så sessionen er måske ikke genoptaget.
app-stopped = Afbrudt
app-stop-failed = Kunne ikke afbryde
app-task-not-stopped = Kunne ikke stoppe det.
app-task-stop-failed = Kunne ikke stoppe det
app-not-answered = Kunne ikke sende svaret.
app-cancel-failed = Kunne ikke annullere
app-background-not-kept = Kunne ikke gemme, om baggrundslisten er åben. { $error }
app-skills-outdated = gasho-daemon på denne arbejdsserver er for gammel til at foreslå skills. Opdater gasho-daemon.
app-skills-failed = Kunne ikke indlæse skills: { $error }
app-skills-not-loaded = ukendt årsag
app-skills-loading = Indlæser skills…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Kan ikke vedhæfte filer i denne session.
app-attach-remove = Kan ikke vedhæfte filer i denne session. Fjern de vedhæftede filer.
app-attach-pick = Vælg filer, der skal vedhæftes
app-attach-pick-failed = Kunne ikke åbne filvælgeren: { $error }
app-save-where-failed = Kunne ikke åbne dialogboksen til at gemme: { $error }
app-file-saved = Gemt: { $path }
app-file-not-saved = Kunne ikke gemme: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Kunne ikke indlæse de tidligere samtaler.
app-history-not-reopened = Kunne ikke genåbne samtalen.
app-history-read-failed = Kunne ikke indlæse historikken. { $error }
app-history-resume-failed = Kunne ikke genoptage den. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Kunne ikke logge ud: { $error }
app-not-marked-read = Kunne ikke markere som læst: { $error }
app-worktree-not-moved = Kunne ikke flytte “{ $worktree }” ({ $reason }).
app-sidebar-not-kept = Kunne ikke gemme sidepanelets tilstand. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Klar til brug
app-agent-logged-out = Ikke logget ind
app-agent-unknown = Kunne ikke tjekke status
app-agy-missing = Kan ikke finde agy (læg den i PATH, eller peg på den med GASHO_AGY_BIN)
app-agy-hub-outdated = Opdater Gasho-serveren til { $version } eller nyere for at bruge den

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Åben
app-ref-draft = Kladde
app-ref-done = Færdig
app-ref-not-planned = Ikke planlagt
app-ref-merged = Merget
app-ref-closed = Lukket
app-ref-issue-opened = åbnede dette den { $date }
app-ref-pr-opened = åbnede dette den { $date }
app-ref-pr-merged = · lukket den { $date }
app-ref-files = { $count ->
    [one] { $count } fil
   *[other] { $count } filer
}
app-ref-no-changes = Ingen ændringer
app-ref-sub-issues = Sub-issues { $done }/{ $total }
app-ref-no-sub-issues = Ingen sub-issues
app-ref-comments = { $count ->
    [one] { $count } kommentar
   *[other] { $count } kommentarer
}
app-ref-closed-on = Lukket den { $date }
app-ref-missing = Kan ikke finde #{ $number }
app-ref-failed = Kunne ikke hente det fra GitHub
app-ref-gh-logged-out = gh er ikke logget ind på denne maskine. Kør gh auth login i en terminal for at se det.
app-ref-rate-limit = API’ens grænse er nået. Prøv igen om et stykke tid.
app-ref-gh-missing = gh er ikke installeret på denne maskine.

## Small parts

app-resize-tip = Træk for at ændre bredden (dobbeltklik for at nulstille)
app-undo = Fortryd
app-badge = { $count ->
    [one] { $count } session venter på dig
   *[other] { $count } sessioner venter på dig
}
app-desktop-comment = Den native app til { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Kan ikke afgøre, hvor indstillingsfilen skal ligge (angiv { $variable })
app-config-failed = Kan ikke læse eller skrive til indstillingsfilen: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Enhedens registrering er ikke længere gyldig. Registrer enheden igen.
app-hub-too-old = Denne gasho-hub er for gammel. Dens protokol er { $protocol }, og denne app fungerer med { $from }–{ $to }.
app-hub-too-new = Denne GPUI-app er for gammel. Protokollen i gasho-hub er { $protocol }, og denne app fungerer med { $from }–{ $to }.
app-hub-url = URL’en skal starte med http:// eller https://: { $url }
app-hub-not-there = { $url } svarer ikke som gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, som { $url } peger på, svarer ikke som gasho-hub ({ $why })
app-hub-no-answer = Kan ikke oprette forbindelse: { $error }
app-hub-unreachable = Kan ikke oprette forbindelse til gasho-hub: { $error }
app-hub-status = { $what } returnerede { $status }
app-hub-status-why = gasho-hub returnerede { $status }: { $why }
app-hub-odd-answer = Svaret fra { $path } er ikke i gasho-hubs format
app-hub-not-ok = { $path } returnerede ok: false
app-hub-path-unread = Kan ikke læse { $path }: { $error }
app-hub-not-json = Svaret fra { $path } er ikke JSON med { "{" }"hub"{ "}" }
app-hub-not-url = hub i { $path } er ikke en URL: { $value }
app-hub-no-cookie = Svaret fra gasho-hub har ingen gasho_device-cookie
app-hub-answer-unread = Kan ikke læse svaret: { $error }
app-hub-file-unread = Kunne ikke læse filen ({ $status })
app-hub-file-unread-why = Kunne ikke læse filen ({ $status }): { $why }
app-hub-file-cut = Kunne ikke læse hele filen: { $error }
app-hub-file-too-large = Filen er for stor (grænse: { $limit } MiB)
app-hub-image-failed = Kunne ikke læse billedet: { $error }
app-hub-image-unread = Kunne ikke læse billedet ({ $status })
app-hub-download-failed = Kunne ikke hente filen ({ $status })
app-hub-download-failed-why = Kunne ikke hente filen ({ $status }): { $why }
app-hub-save-cut = Kunne ikke gemme hele filen: { $error }
app-hub-save-not-placed = Kunne ikke lægge filen der, hvor den skulle gemmes: { $error }
app-hub-no-temporary = Kunne ikke oprette en midlertidig fil
app-hub-no-temporary-why = Kunne ikke oprette en midlertidig fil: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Kan ikke oprette forbindelse til { $url }: { $error }
app-ws-cookie = Kan ikke lægge det gemte token i en cookie
app-ws-no-wait = Kan ikke gøre klar til at vente på WebSocket: { $error }
app-ws-no-thread = Kan ikke starte tråden til WebSocket: { $error }
app-ws-over = Forbindelsen til gasho-hub er lukket
app-ws-handshake = Der opstod timeout under handshake
app-ws-ping = gasho-hub svarer ikke på ping
app-ws-closed = gasho-hub lukkede forbindelsen
app-ws-closed-code = gasho-hub lukkede forbindelsen ({ $code })
app-ws-closed-why = gasho-hub lukkede forbindelsen ({ $code }: { $reason })
app-ws-kind = Kan ikke vente på denne type forbindelse
app-ws-address = Kan ikke finde en adresse for { $host }
