# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } is klaar met antwoorden
app-notification-error = { $session } is gestopt met een fout
app-notification-question = { $session } heeft een vraag voor je
app-notification-plan = { $session } wacht tot je het plan goedkeurt
app-notification-permission = { $session } wacht op je toestemming
app-notification-idle = { $session } is klaar voor invoer
app-notification-open = Openen

## Before the connection (src/ui/auth.rs)

app-connecting = Verbinden met gasho-hub…
app-connect-failed = Kan geen verbinding maken met gasho-hub
app-connect-failed-note = Controleer de URL van de server en maak opnieuw verbinding.
app-server-url = Server-URL
app-reconnect = Opnieuw verbinden
app-register-again = Opnieuw registreren
app-register-title = Dit apparaat registreren
app-register-note = Registreer dit apparaat met een registratiecode om Gasho te gebruiken.
app-registration-code = Registratiecode
app-device-name = Naam van dit apparaat
app-code-how = Je krijgt een registratiecode op een van deze manieren. Een code is 10 minuten geldig en werkt maar één keer.
app-code-by-command = Voer { $command } uit op de Gasho-server
app-code-by-device = Open op een geregistreerd apparaat het scherm Apparaten van Gasho
app-connects-to = Server: { $url }
app-change-server = Wijzigen

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = De Gasho-server (gasho-hub) is ouder dan deze app, dus sommige dingen werken niet goed. Werk de Gasho-server bij op het scherm Apparaten.
app-outdated = De GPUI-app (gasho-gpui) is ouder dan de Gasho-server, dus sommige dingen werken niet goed. Werk de GPUI-app bij.
app-open-devices = Apparaten openen
app-open-releases = Releases van de GPUI-app openen

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Home
app-worktree-not-listed = Deze worktree staat niet in de zijbalk.
app-worktree-empty = Deze worktree heeft geen sessies. Start er een met de + rechts van de tabbladen, of heropen links een eerder gesprek uit de geschiedenis.
app-worktree-of-registered = Dit is een worktree van een repository die je hebt toegevoegd. Hij blijft in de zijbalk zolang Git hem vermeldt.
app-worktree-of-registered-named = Dit is een worktree van een repository die je hebt toegevoegd ({ $repo }). Hij blijft in de zijbalk zolang Git hem vermeldt.
app-worktree-forget = Uit de zijbalk halen
app-session-starting = De sessie wordt gestart en verschijnt zo.
app-session-not-gasho = Deze sessie wordt niet getoond, omdat die niet vanuit Gasho is gestart.
app-session-missing = Deze sessie is niet te vinden. De sessie is beëindigd of gasho-daemon op deze werkserver is niet verbonden.
app-session-missing-on = Deze sessie is niet te vinden. De sessie is beëindigd of gasho-daemon op { $server } is niet verbonden.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Worktrees, sessies en acties zoeken
app-palette-none = Niets gevonden voor “{ $query }”
app-palette-move = Navigeren
app-palette-run = Uitvoeren
app-palette-toggle = Openen of sluiten
app-palette-actions = Acties
app-palette-pages = Pagina’s
app-palette-worktrees = Worktrees
app-palette-sessions = Sessies
app-palette-open-sidebar = Zijbalk openen
app-palette-fold-sidebar = Zijbalk inklappen
app-palette-next = Naar de volgende worktree
app-palette-no-next = Dit is de laatste worktree in de zijbalk.
app-palette-previous = Naar de vorige worktree
app-palette-no-previous = Dit is de eerste worktree in de zijbalk.
app-palette-delete-session = Geopende sessie verwijderen…
app-palette-no-session = Beschikbaar als er een sessie is geopend.
app-palette-new-session = Nieuwe sessie…
app-palette-repos = Repository’s beheren…
app-palette-clone = Repository klonen…
app-palette-settings = Instellingen
app-palette-accounts = Accounts
app-palette-branch = Branch { $branch }
app-palette-folder = Map { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = Nieuwe naam
app-new-heading-name = Naam van de nieuwe kop
app-heading-name = Naam van de kop
app-filter-conversations = Filteren op prompt of eerste regel
app-search-settings = Instellingen zoeken
app-login-code = Code
app-api-name = Voorbeeld: Inferentieserver van het bedrijf
app-reaction-name = Voorbeeld: epic-review
app-folder-name = Voorbeeld: my-workspace
app-clone-repo = owner/name of een GitHub-URL
app-clone-folder = Indien leeg: de naam van de repository
app-other-answer = Anders (antwoord in je eigen woorden)
app-plan-feedback = Schrijf wat er anders moet, dan maakt Claude een nieuw plan
app-screen-feedback = Vertel { $agent } waarom, of wat er in plaats daarvan moet gebeuren (optioneel)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Zet een model en een API-sleutel in ~/.qwen/ op { $server } om dit te gebruiken.
app-agent-needs-login = Voer { $command } uit op { $server } om dit te gebruiken.
app-agent-not-checked = Kan { $agent } op { $server } niet controleren.
app-launch-tip = { $action }: { $agent } (klik met de rechtermuisknop of houd ingedrukt om een agent te kiezen)
app-no-server-launches = Geen enkele werkserver kan een sessie starten.
app-folder-missing = Voer een map in.
app-launched = Gestart
app-launched-warning = Gestart ({ $warning })
app-launch-failed = Starten is niet gelukt
app-launch-failed-why = Starten mislukt: { $error }
app-not-launched = Starten is niet gelukt.
app-not-launched-in = Nieuwe sessie in “{ $worktree }”: { $why }
app-unknown-reason = onbekende reden
app-register-folder-in-panel = Je kunt deze map toevoegen via “Repository toevoegen” in de zijbalk.
app-register-folder-in-menu = Je kunt deze map toevoegen via “Repository’s beheren…” in het filtermenu.

## The open session (src/ui/mod.rs)

app-result-lost = De verbinding werd verbroken voordat het resultaat binnen was. Verstuur het opnieuw als het niet is aangekomen.
app-refused = gasho-hub heeft het niet geaccepteerd: { $error }
app-send-failed = Versturen is niet gelukt
app-send-failed-why = Versturen mislukt: { $error }
app-not-sent = Versturen is niet gelukt.
app-sent-unknown = De verbinding met de Gasho-server is verbroken, dus je prompt is misschien niet verstuurd. Een prompt die aankomt terwijl Claude bezig is, verschijnt in het gesprek zodra het werk voltooid is. Verschijnt hij niet, zet hem dan terug in het berichtveld en verstuur hem opnieuw.
app-sent-unknown-unread = De verbinding met de Gasho-server is verbroken, dus je prompt is misschien niet verstuurd. Een prompt die aankomt terwijl Claude bezig is, verschijnt in het gesprek zodra het werk voltooid is. Scrol omhoog om te laden wat er is gezegd terwijl je geen verbinding had. Staat hij daar ook niet, zet hem dan terug in het berichtveld en verstuur hem opnieuw.
app-hub-connection-lost = De verbinding met gasho-hub is verbroken.
app-resume-unknown = De verbinding is verbroken, dus de sessie is misschien niet hervat.
app-stopped = Onderbroken
app-stop-failed = Onderbreken is niet gelukt
app-task-not-stopped = Stoppen is niet gelukt.
app-task-stop-failed = Stoppen is niet gelukt
app-not-answered = Kon het antwoord niet versturen.
app-cancel-failed = Annuleren is niet gelukt
app-background-not-kept = Kon niet opslaan of de achtergrondlijst open is. { $error }
app-skills-outdated = De gasho-daemon van deze werkserver is te oud om skills voor te stellen. Werk gasho-daemon bij.
app-skills-failed = Kon de skills niet laden: { $error }
app-skills-not-loaded = onbekende reden
app-skills-loading = Skills laden…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = In deze sessie kun je geen bestanden bijvoegen.
app-attach-remove = In deze sessie kun je geen bestanden bijvoegen. Verwijder de bijlagen.
app-attach-pick = Bestanden kiezen om bij te voegen
app-attach-pick-failed = Kon de bestandskiezer niet openen: { $error }
app-save-where-failed = Kon het opslagvenster niet openen: { $error }
app-file-saved = Opgeslagen: { $path }
app-file-not-saved = Opslaan mislukt: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Kon de eerdere gesprekken niet laden.
app-history-not-reopened = Kon het gesprek niet heropenen.
app-history-read-failed = Kon de geschiedenis niet laden. { $error }
app-history-resume-failed = Hervatten is niet gelukt. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Uitloggen mislukt: { $error }
app-not-marked-read = Kon het niet als gelezen markeren: { $error }
app-worktree-not-moved = Kon “{ $worktree }” niet verplaatsen ({ $reason }).
app-sidebar-not-kept = Kon de status van de zijbalk niet opslaan. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Beschikbaar
app-agent-logged-out = Niet ingelogd
app-agent-unknown = Controleren is niet gelukt
app-agy-missing = Kan agy niet vinden (zet het in het PATH of laat GASHO_AGY_BIN ernaar verwijzen)
app-agy-hub-outdated = Werk de Gasho-server bij naar { $version } of later om dit te gebruiken

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Open
app-ref-draft = Concept
app-ref-done = Voltooid
app-ref-not-planned = Niet gepland
app-ref-merged = Gemerged
app-ref-closed = Gesloten
app-ref-issue-opened = heeft dit geopend op { $date }
app-ref-pr-opened = heeft dit geopend op { $date }
app-ref-pr-merged = · gesloten op { $date }
app-ref-files = { $count ->
    [one] { $count } bestand
   *[other] { $count } bestanden
}
app-ref-no-changes = Geen wijzigingen
app-ref-sub-issues = Sub-issues { $done }/{ $total }
app-ref-no-sub-issues = Geen sub-issues
app-ref-comments = { $count ->
    [one] { $count } opmerking
   *[other] { $count } opmerkingen
}
app-ref-closed-on = Gesloten op { $date }
app-ref-missing = Kan #{ $number } niet vinden
app-ref-failed = Kon het niet van GitHub laden
app-ref-gh-logged-out = gh is niet ingelogd op deze machine. Voer gh auth login uit in een terminal om het te zien.
app-ref-rate-limit = De limiet van de API is bereikt. Probeer het over een tijdje opnieuw.
app-ref-gh-missing = gh is niet geïnstalleerd op deze machine.

## Small parts

app-resize-tip = Sleep om de breedte te wijzigen (dubbelklik om te herstellen)
app-undo = Ongedaan maken
app-badge = { $count ->
    [one] { $count } sessie wacht op jou
   *[other] { $count } sessies wachten op jou
}
app-desktop-comment = De native app van { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Kan niet bepalen waar het instellingenbestand komt (stel { $variable } in)
app-config-failed = Kan het instellingenbestand niet lezen of schrijven: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = De registratie van dit apparaat is niet meer geldig. Registreer het opnieuw.
app-hub-too-old = Deze gasho-hub is te oud. Het protocol ervan is { $protocol }, en deze app werkt met { $from }–{ $to }.
app-hub-too-new = Deze GPUI-app is te oud. Het protocol van gasho-hub is { $protocol }, en deze app werkt met { $from }–{ $to }.
app-hub-url = De URL moet beginnen met http:// of https://: { $url }
app-hub-not-there = { $url } antwoordt niet als gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, waar { $url } naar verwijst, antwoordt niet als gasho-hub ({ $why })
app-hub-no-answer = Kan geen verbinding maken: { $error }
app-hub-unreachable = Kan geen verbinding maken met gasho-hub: { $error }
app-hub-status = { $what } gaf { $status } terug
app-hub-status-why = gasho-hub gaf { $status } terug: { $why }
app-hub-odd-answer = Het antwoord van { $path } heeft niet de vorm van gasho-hub
app-hub-not-ok = { $path } gaf ok: false terug
app-hub-path-unread = Kan { $path } niet lezen: { $error }
app-hub-not-json = Het antwoord van { $path } is geen JSON met { "{" }"hub"{ "}" }
app-hub-not-url = De hub in { $path } is geen URL: { $value }
app-hub-no-cookie = Het antwoord van gasho-hub bevat geen gasho_device-cookie
app-hub-answer-unread = Kan het antwoord niet lezen: { $error }
app-hub-file-unread = Kon het bestand niet lezen ({ $status })
app-hub-file-unread-why = Kon het bestand niet lezen ({ $status }): { $why }
app-hub-file-cut = Kon het bestand niet volledig lezen: { $error }
app-hub-file-too-large = Het bestand is te groot (limiet: { $limit } MiB)
app-hub-image-failed = Kon de afbeelding niet lezen: { $error }
app-hub-image-unread = Kon de afbeelding niet lezen ({ $status })
app-hub-download-failed = Kon het bestand niet downloaden ({ $status })
app-hub-download-failed-why = Kon het bestand niet downloaden ({ $status }): { $why }
app-hub-save-cut = Kon het bestand niet volledig opslaan: { $error }
app-hub-save-not-placed = Kon het bestand niet op de opslaglocatie zetten: { $error }
app-hub-no-temporary = Kon geen tijdelijk bestand maken
app-hub-no-temporary-why = Kon geen tijdelijk bestand maken: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Kan geen verbinding maken met { $url }: { $error }
app-ws-cookie = Kan het opgeslagen token niet in een cookie zetten
app-ws-no-wait = Kan het wachten op de WebSocket niet instellen: { $error }
app-ws-no-thread = Kan de thread van de WebSocket niet starten: { $error }
app-ws-over = De verbinding met gasho-hub is gesloten
app-ws-handshake = Er is een time-out opgetreden bij de handshake
app-ws-ping = gasho-hub antwoordt niet op pings
app-ws-closed = gasho-hub heeft de verbinding gesloten
app-ws-closed-code = gasho-hub heeft de verbinding gesloten ({ $code })
app-ws-closed-why = gasho-hub heeft de verbinding gesloten ({ $code }: { $reason })
app-ws-kind = Kan niet wachten op dit soort verbinding
app-ws-address = Kan geen adres vinden voor { $host }
