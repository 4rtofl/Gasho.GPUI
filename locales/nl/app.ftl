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
app-notice-done = Klaar met antwoorden
app-notice-permission = Wacht op jou
app-notice-idle = Klaar voor invoer
app-notice-error = Gestopt met een fout
app-notification-open = Openen

## Before the connection (src/ui/auth.rs)

app-connecting = Verbinden met de Gasho-server…
app-connect-failed = Kan geen verbinding maken met de Gasho-server
app-connect-failed-note = Gasho probeert het automatisch opnieuw. Klik op “Opnieuw verbinden” als je de URL hebt gewijzigd.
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
app-list-unread-newer = Kon de nieuwe lijst van de Gasho-server (gasho-hub) niet lezen. Je ziet nu de vorige lijst, dus een deel ervan is verouderd.
app-list-unread-first = Kon de lijst van de Gasho-server (gasho-hub) niet lezen, dus werkservers en sessies kunnen niet worden getoond.
app-list-unread-update = { $told } Werk de GPUI-app en de Gasho-server bij naar de nieuwste versie.
app-list-unread = Kon de lijst niet lezen.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } is beschikbaar. Werk de app bij op dezelfde manier als waarop je die hebt geïnstalleerd.
app-update-by-package = { $version } is beschikbaar. Werk de app bij met deze opdracht.
app-update-move-app = { $version } is beschikbaar. Verplaats { $app }.app naar de map Apps en start de app opnieuw om hier te kunnen bijwerken.
app-update-downloading = { $version } downloaden ({ $percent }%)
app-update-checking = { $version } controleren…
app-update-ready = { $version } staat klaar. Als je de app opnieuw start, gaat niet-verstuurde tekst verloren.
app-update-ready-unsaved = { $version } staat klaar. Als je de app opnieuw start, gaan niet-verstuurde tekst en niet-opgeslagen wijzigingen in bestanden verloren.
app-update-leave = Opnieuw starten
app-update-leaving = Opnieuw starten met { $version }…
app-update-failed = Bijwerken naar { $version } is niet gelukt. { $why }.
app-update-again = Opnieuw proberen
app-update-open-release = Release openen
app-update-did-not-start = { $version } startte niet, dus { $this } is teruggezet.
app-update-not-put = Kon de app niet vervangen door { $version }, dus de app is opnieuw gestart met { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Home
app-worktree-not-listed = Deze worktree staat niet in de zijbalk.
app-worktree-empty = Deze worktree heeft geen sessies. Start er een met de + rechts van de tabbladen, of heropen links een eerder gesprek uit de geschiedenis.
app-worktree-empty-without-tabs = Deze worktree heeft geen sessies. Start een nieuwe of heropen een eerder gesprek uit de geschiedenis links in de rij hierboven.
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
app-palette-next-session = Naar de volgende sessie
app-palette-no-next-session = Dit is de laatste sessie in de zijbalk.
app-palette-previous-session = Naar de vorige sessie
app-palette-no-previous-session = Dit is de eerste sessie in de zijbalk.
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
app-folder-missing = Voer een map in.
app-launched = Gestart
app-launched-warning = Gestart ({ $warning })
app-not-launched = Starten is niet gelukt.
app-not-launched-in = Nieuwe sessie in “{ $worktree }”: { $why }
app-unknown-reason = onbekende reden
app-register-folder-in-panel = Je kunt deze map toevoegen via “Repository toevoegen” in de zijbalk.
app-register-folder-in-menu = Je kunt deze map toevoegen via “Repository’s beheren…” in het filtermenu.

## The open session (src/ui/mod.rs)

app-send-failed = Versturen is niet gelukt
app-not-sent = Versturen is niet gelukt.
app-task-not-stopped = Stoppen is niet gelukt.
app-not-answered = Kon het antwoord niet versturen.
app-cancel-failed = Annuleren is niet gelukt.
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

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Uitloggen mislukt: { $error }
app-worktree-not-moved = Kon { $worktrees } niet verplaatsen ({ $reason }).
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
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
app-settings-not-kept = Kon de instellingen niet opslaan. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Dit apparaat is niet geregistreerd.
app-hub-shuts-out = De Gasho-server staat geen verbindingen toe vanaf het netwerk van dit apparaat. Controleer de instellingen van de server (GASHO_ALLOW_NETS) of gebruik een https://-URL.
app-hub-too-old = Deze gasho-hub is te oud. Het protocol ervan is { $protocol }, en deze app werkt met { $from }–{ $to }.
app-hub-too-new = Deze GPUI-app is te oud. Het protocol van gasho-hub is { $protocol }, en deze app werkt met { $from }–{ $to }.
app-hub-url = De URL moet beginnen met http:// of https://: { $url }
app-hub-not-there = { $url } antwoordt niet als Gasho-server ({ $why }). { $then }
app-hub-not-where-told = { $hub }, waar { $url } naar verwijst, antwoordt niet als Gasho-server ({ $why })
app-hub-unreachable = Kan geen verbinding maken met de Gasho-server.
app-hub-status = { $path } gaf { $status } terug
app-hub-status-alone = De Gasho-server gaf { $status } terug
app-hub-status-why = De Gasho-server gaf { $status } terug: { $why }
app-hub-odd-answer = Het antwoord van { $path } heeft niet het formaat van een Gasho-server
app-hub-not-ok = { $path } gaf ok: false terug
app-hub-not-json = Het antwoord van { $path } is geen JSON met { "{" }"hub"{ "}" }
app-hub-not-url = De hub in { $path } is geen URL: { $value }
app-hub-redirect-not-followed = Deze app schakelt niet automatisch over naar het adres waarnaar { $path } doorstuurt. Heb je de server verplaatst, registreer dit apparaat dan opnieuw met de nieuwe URL.
app-hub-not-followed = Deze app schakelt niet automatisch over naar { $hub }, waar { $path } naar verwijst. Heb je de server verplaatst, registreer dit apparaat dan opnieuw met de nieuwe URL.
app-hub-no-cookie = Het antwoord van de Gasho-server bevat geen gasho_device-cookie
app-hub-refused-too-often = Te veel pogingen. Wacht een paar minuten en voer de code dan opnieuw in.
app-hub-refused-code = De code is onjuist, al gebruikt of verlopen.
app-hub-refused = Fout ({ $status }): { $why }
app-hub-answer-unread = Kan het antwoord niet lezen: { $error }
app-hub-file-unread = Kon het bestand niet lezen ({ $status })
app-hub-file-unread-why = Kon het bestand niet lezen ({ $status }): { $why }
app-hub-file-cut = Kon het bestand niet volledig lezen: { $error }
app-hub-file-cut-or-changed = De verbinding is onderweg verbroken of het bestand is tijdens het lezen gewijzigd
app-hub-file-size-unknown = Kon niet bepalen hoe groot het bestand is
app-hub-file-refused = De werkserver kon dit bestand niet lezen (403)
app-hub-file-gone = Het bestand bestaat niet (verwijderd of verplaatst)
app-hub-file-offline = Kon het bestand niet lezen omdat de werkserver offline is (503)
app-hub-file-no-answer = De werkserver heeft niet geantwoord (504)
app-hub-file-too-large = Het bestand is te groot (limiet: { $limit } MiB)
app-hub-image-failed = Kon de afbeelding niet lezen: { $error }
app-hub-image-unread = Kon de afbeelding niet lezen ({ $status })
app-hub-download-failed = Kon het bestand niet downloaden ({ $status })
app-hub-download-failed-why = Kon het bestand niet downloaden ({ $status }): { $why }
app-hub-save-cut = Kon het bestand niet volledig opslaan: { $error }
app-hub-save-not-placed = Kon het bestand niet op de opslaglocatie zetten: { $error }
app-hub-no-temporary = Kon geen tijdelijk bestand maken
app-hub-no-temporary-why = Kon geen tijdelijk bestand maken: { $error }
app-hub-no-connection = Kan geen verbinding maken met gasho-hub: { $error }
app-hub-component-refused = Kon de component niet downloaden ({ $status })
app-hub-component-refused-why = Kon de component niet downloaden ({ $status }): { $why }
app-hub-component-failed = Kon de component niet downloaden: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Er is al een andere update bezig. Wacht tot die is voltooid.
app-update-unreachable = Kan geen verbinding maken met de downloadsite: { $error }
app-update-status = De downloadsite gaf { $status } terug
app-update-answer-unread = Kan het antwoord van de downloadsite niet lezen: { $error }
app-update-cut = De download is afgebroken: { $error }
app-update-no-folder = Kan geen map maken voor de update: { $error }
app-update-no-lock = Kan geen vergrendeling krijgen voor de update: { $error }
app-update-not-written = Kan de download niet opslaan: { $error }
app-update-wrong-size = { $file } is { $came } B, maar volgens de downloadsite moet het { $told } B zijn
app-update-wrong-sha256 = De SHA-256 van { $file } komt niet overeen met die van de downloadsite
app-update-not-unpacked = Kan { $file } niet uitpakken: { $error }
app-update-bad-path = Het archief bevat een link of een pad dat buiten het archief uitkomt: { $path }
app-update-without-app = { $file } bevat deze app niet
app-update-no-program = Het archief bevat geen uitvoerbaar programma
app-update-not-run = Kan de nieuwe versie niet uitvoeren: { $error }
app-update-run-failed = Kan de nieuwe versie niet uitvoeren ({ $status })
app-update-says-nothing = De nieuwe versie geeft niet aan welke app het is
app-update-says-unread = Kan het antwoord van de nieuwe versie niet lezen
app-update-other-app = Het archief bevat { $found }, niet { $told }
app-update-not-started = Kan het updateproces niet starten: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Kan geen verbinding maken met { $url }: { $error }
app-ws-cookie = Kan het opgeslagen token niet in een cookie zetten
app-ws-no-wait = Kan het wachten op de WebSocket niet instellen: { $error }
app-ws-no-thread = Kan de thread van de WebSocket niet starten: { $error }
app-ws-handshake = Er is een time-out opgetreden bij de handshake
app-ws-ping = gasho-hub antwoordt niet op pings
app-ws-closed = gasho-hub heeft de verbinding gesloten
app-ws-closed-code = gasho-hub heeft de verbinding gesloten ({ $code })
app-ws-closed-why = gasho-hub heeft de verbinding gesloten ({ $code }: { $reason })
app-ws-cut = De verbinding met gasho-hub is verbroken
app-ws-kind = Kan niet wachten op dit soort verbinding
app-ws-address = Kan geen adres vinden voor { $host }
app-ws-full = Kon het niet versturen, omdat gasho-hub geen berichten aanneemt
app-ws-too-large = Kon het bericht niet versturen, omdat het te groot is

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = De pagina heeft geen gashoHost
app-page-version = De versies van gashoHost komen niet overeen (pagina: { $page }, deze app: { $app })
app-page-stopped = De app is gestopt: { $error }
app-page-no-reason = De pagina gaf geen reden op
app-page-no-answer = De pagina gaf geen antwoord
app-direct-registers-both = gasho-daemon op deze machine wordt ook geregistreerd; je koppen en instellingen blijven behouden.
app-direct-back = Zonder registratie gebruiken
app-direct-moved = gasho-daemon op deze machine is geregistreerd bij een Gasho-server. Registreer ook dit apparaat om verder te gaan waar je was.
app-direct-not-registered = Registreren van gasho-daemon op deze machine mislukt: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = De Android-app gaf geen host op
