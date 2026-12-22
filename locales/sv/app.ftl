# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } är klar
app-notification-error = { $session } stoppades av ett fel
app-notification-question = { $session } har en fråga till dig
app-notification-plan = { $session } väntar på att du ska godkänna planen
app-notification-permission = { $session } väntar på din tillåtelse
app-notification-idle = { $session } är redo för en ny prompt
app-notification-open = Öppna

## Before the connection (src/ui/auth.rs)

app-connecting = Ansluter till gasho-hub…
app-connect-failed = Kan inte ansluta till gasho-hub
app-connect-failed-note = Kontrollera serverns URL och anslut sedan igen.
app-server-url = Serverns URL
app-reconnect = Återanslut
app-register-again = Registrera igen
app-register-title = Registrera den här enheten
app-register-note = Registrera enheten med en registreringskod för att använda Gasho.
app-registration-code = Registreringskod
app-device-name = Enhetens namn
app-code-how = Du kan få en registreringskod på två sätt. Koden kan användas en gång, inom 10 minuter.
app-code-by-command = Kör { $command } på Gasho-servern
app-code-by-device = Öppna sidan Enheter i Gasho på en registrerad enhet
app-connects-to = Server: { $url }
app-change-server = Ändra

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho-servern (gasho-hub) är äldre än den här appen, så vissa saker fungerar inte som de ska. Uppdatera Gasho-servern på sidan Enheter.
app-outdated = GPUI-appen (gasho-gpui) är äldre än Gasho-servern, så vissa saker fungerar inte som de ska. Uppdatera GPUI-appen.
app-open-devices = Öppna Enheter
app-open-releases = Öppna GPUI-appens releaser

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Hem
app-worktree-not-listed = Den här worktreen finns inte i sidofältet.
app-worktree-empty = Den här worktreen har inga sessioner. Starta en med + till höger om flikarna, eller öppna en tidigare konversation igen från historiken till vänster.
app-worktree-of-registered = Det här är en worktree i ett repo som du har lagt till, så den ligger kvar i sidofältet så länge den finns i Gits lista.
app-worktree-of-registered-named = Det här är en worktree i ett repo som du har lagt till ({ $repo }), så den ligger kvar i sidofältet så länge den finns i Gits lista.
app-worktree-forget = Ta bort från sidofältet
app-session-starting = Startar sessionen. Den visas strax.
app-session-not-gasho = Sessionen visas inte eftersom den inte startades från Gasho.
app-session-missing = Sessionen hittades inte. Den har avslutats, eller så är gasho-daemon på den här arbetsservern inte ansluten.
app-session-missing-on = Sessionen hittades inte. Den har avslutats, eller så är gasho-daemon på { $server } inte ansluten.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Sök worktrees, sessioner och åtgärder
app-palette-none = Inget matchar ”{ $query }”
app-palette-move = Navigera
app-palette-run = Kör
app-palette-toggle = Öppna eller stäng
app-palette-actions = Åtgärder
app-palette-pages = Sidor
app-palette-worktrees = Worktrees
app-palette-sessions = Sessioner
app-palette-open-sidebar = Öppna sidofältet
app-palette-fold-sidebar = Fäll ihop sidofältet
app-palette-next = Gå till nästa worktree
app-palette-no-next = Det här är den sista worktreen i sidofältet.
app-palette-previous = Gå till föregående worktree
app-palette-no-previous = Det här är den första worktreen i sidofältet.
app-palette-delete-session = Radera den öppna sessionen…
app-palette-no-session = Tillgängligt när en session är öppen.
app-palette-new-session = Ny session…
app-palette-repos = Lägg till eller ta bort repon…
app-palette-clone = Klona ett repo…
app-palette-settings = Inställningar
app-palette-accounts = Konton
app-palette-branch = Branch { $branch }
app-palette-folder = Mapp { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = Nytt namn
app-new-heading-name = Den nya rubrikens namn
app-heading-name = Rubrikens namn
app-filter-conversations = Filtrera på prompt eller första raden
app-search-settings = Sök i inställningar
app-login-code = Kod
app-api-name = Exempel: Företagets inferensserver
app-reaction-name = Exempel: epic-review
app-folder-name = Exempel: my-workspace
app-clone-repo = owner/name eller en GitHub-URL
app-clone-folder = Repots namn om fältet är tomt
app-other-answer = Annat (svara med egna ord)
app-plan-feedback = Skriv vad som ska ändras, så gör Claude en ny plan
app-screen-feedback = Berätta för { $agent } varför, eller vad som ska göras i stället (valfritt)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = Ange en modell och en API-nyckel i ~/.qwen/ på { $server } för att använda agenten.
app-agent-needs-login = Kör { $command } på { $server } för att använda agenten.
app-agent-not-checked = Kan inte kontrollera { $agent } på { $server }.
app-launch-tip = { $action }: { $agent } (högerklicka eller håll ned för att välja agent)
app-no-server-launches = Ingen arbetsserver kan starta en session.
app-folder-missing = Ange en mapp.
app-launched = Sessionen har startats
app-launched-warning = Sessionen har startats ({ $warning })
app-launch-failed = Kunde inte starta sessionen
app-launch-failed-why = Kunde inte starta sessionen: { $error }
app-not-launched = Kunde inte starta sessionen.
app-not-launched-in = Ny session i ”{ $worktree }”: { $why }
app-unknown-reason = okänd orsak
app-register-folder-in-panel = Du kan lägga till mappen via ”Lägg till repo” i sidofältet.
app-register-folder-in-menu = Du kan lägga till mappen via ”Lägg till eller ta bort repon…” i filtermenyn.

## The open session (src/ui/mod.rs)

app-result-lost = Anslutningen bröts innan resultatet kom tillbaka. Skicka igen om det inte gick fram.
app-refused = gasho-hub godtog det inte: { $error }
app-send-failed = Kunde inte skicka
app-send-failed-why = Kunde inte skicka: { $error }
app-not-sent = Kunde inte skicka.
app-sent-unknown = Anslutningen till Gasho-servern bröts, så det är osäkert om din prompt skickades. En prompt som kommer fram medan Claude arbetar visas i konversationen när arbetet är klart. Om den inte visas lägger du tillbaka den i meddelandefältet och skickar den igen.
app-sent-unknown-unread = Anslutningen till Gasho-servern bröts, så det är osäkert om din prompt skickades. En prompt som kommer fram medan Claude arbetar visas i konversationen när arbetet är klart. Bläddra uppåt för att ladda det som hände medan du var frånkopplad. Om den inte finns där heller lägger du tillbaka den i meddelandefältet och skickar den igen.
app-hub-connection-lost = Anslutningen till gasho-hub bröts.
app-resume-unknown = Anslutningen bröts, så det är osäkert om sessionen återupptogs.
app-stopped = Avbrutet
app-stop-failed = Kunde inte avbryta arbetet
app-task-not-stopped = Kunde inte stoppa uppgiften.
app-task-stop-failed = Kunde inte stoppa uppgiften
app-not-answered = Kunde inte skicka svaret.
app-cancel-failed = Kunde inte avbryta sändningen
app-background-not-kept = Kunde inte spara om bakgrundslistan är öppen eller stängd. { $error }
app-skills-outdated = gasho-daemon på den här arbetsservern är för gammal för att föreslå färdigheter. Uppdatera gasho-daemon.
app-skills-failed = Kunde inte ladda färdigheterna: { $error }
app-skills-not-loaded = okänd orsak
app-skills-loading = Laddar färdigheter…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Det går inte att bifoga filer i den här sessionen.
app-attach-remove = Det går inte att bifoga filer i den här sessionen. Ta bort bilagorna.
app-attach-pick = Välj filer att bifoga
app-attach-pick-failed = Kunde inte öppna filväljaren: { $error }
app-save-where-failed = Kunde inte öppna dialogrutan för att spara: { $error }
app-file-saved = Sparad: { $path }
app-file-not-saved = Kunde inte spara filen: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Kunde inte ladda de tidigare konversationerna.
app-history-not-reopened = Kunde inte öppna konversationen igen.
app-history-read-failed = Kunde inte ladda historiken. { $error }
app-history-resume-failed = Kunde inte återuppta konversationen. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Kunde inte logga ut: { $error }
app-not-marked-read = Kunde inte markera som läst: { $error }
app-worktree-not-moved = Kunde inte flytta ”{ $worktree }” ({ $reason }).
app-sidebar-not-kept = Kunde inte spara sidofältets läge. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Tillgänglig
app-agent-logged-out = Inte inloggad
app-agent-unknown = Kunde inte kontrollera statusen
app-agy-missing = Hittar inte agy (lägg det i PATH eller peka ut det med GASHO_AGY_BIN)
app-agy-hub-outdated = Uppdatera Gasho-servern till { $version } eller senare för att använda agenten

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = Öppen
app-ref-draft = Utkast
app-ref-done = Klart
app-ref-not-planned = Inte planerat
app-ref-merged = Mergad
app-ref-closed = Stängd
app-ref-issue-opened = öppnade detta den { $date }
app-ref-pr-opened = öppnade detta den { $date }
app-ref-pr-merged = · stängdes den { $date }
app-ref-files = { $count ->
    [one] { $count } fil
   *[other] { $count } filer
}
app-ref-no-changes = Inga ändringar
app-ref-sub-issues = Underärenden { $done }/{ $total }
app-ref-no-sub-issues = Inga underärenden
app-ref-comments = { $count ->
    [one] { $count } kommentar
   *[other] { $count } kommentarer
}
app-ref-closed-on = Stängdes den { $date }
app-ref-missing = Hittar inte #{ $number }
app-ref-failed = Kunde inte ladda från GitHub
app-ref-gh-logged-out = gh är inte inloggat på den här maskinen. Kör gh auth login i en terminal för att visa innehållet.
app-ref-rate-limit = API-gränsen har nåtts. Försök igen om en stund.
app-ref-gh-missing = gh är inte installerat på den här maskinen.

## Small parts

app-resize-tip = Dra för att ändra bredden (dubbelklicka för att återställa)
app-undo = Ångra
app-badge = { $count ->
    [one] { $count } session väntar på dig
   *[other] { $count } sessioner väntar på dig
}
app-desktop-comment = { $name } som skrivbordsapp

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Kan inte avgöra var inställningsfilen ska ligga (ange { $variable })
app-config-failed = Kan inte läsa eller skriva till inställningsfilen: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Enhetens registrering gäller inte längre. Registrera den igen.
app-hub-too-old = Den här versionen av gasho-hub är för gammal. Den använder protokoll { $protocol }, och appen fungerar med { $from }–{ $to }.
app-hub-too-new = Den här GPUI-appen är för gammal. gasho-hub använder protokoll { $protocol }, och appen fungerar med { $from }–{ $to }.
app-hub-url = URL:en måste börja med http:// eller https://: { $url }
app-hub-not-there = { $url } svarar inte som gasho-hub ({ $why }). { $then }
app-hub-not-where-told = { $hub }, som { $url } hänvisar till, svarar inte som gasho-hub ({ $why })
app-hub-no-answer = Kan inte ansluta: { $error }
app-hub-unreachable = Kan inte ansluta till gasho-hub: { $error }
app-hub-status = { $what } returnerade { $status }
app-hub-status-why = gasho-hub returnerade { $status }: { $why }
app-hub-odd-answer = Svaret från { $path } har inte gasho-hubs format
app-hub-not-ok = { $path } returnerade ok: false
app-hub-path-unread = Kan inte läsa { $path }: { $error }
app-hub-not-json = Svaret från { $path } är inte JSON med { "{" }"hub"{ "}" }
app-hub-not-url = hub i { $path } är inte en URL: { $value }
app-hub-no-cookie = Svaret från gasho-hub saknar cookien gasho_device
app-hub-answer-unread = Kan inte läsa svaret: { $error }
app-hub-file-unread = Kunde inte läsa filen ({ $status })
app-hub-file-unread-why = Kunde inte läsa filen ({ $status }): { $why }
app-hub-file-cut = Kunde inte läsa hela filen: { $error }
app-hub-file-too-large = Filen är för stor (gräns: { $limit } MiB)
app-hub-image-failed = Kunde inte läsa bilden: { $error }
app-hub-image-unread = Kunde inte läsa bilden ({ $status })
app-hub-download-failed = Kunde inte ladda ned filen ({ $status })
app-hub-download-failed-why = Kunde inte ladda ned filen ({ $status }): { $why }
app-hub-save-cut = Kunde inte spara hela filen: { $error }
app-hub-save-not-placed = Kunde inte lägga filen där den skulle sparas: { $error }
app-hub-no-temporary = Kunde inte skapa en tillfällig fil
app-hub-no-temporary-why = Kunde inte skapa en tillfällig fil: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = Kan inte ansluta till { $url }: { $error }
app-ws-cookie = Kan inte skapa en cookie av sparad token
app-ws-no-wait = Kan inte förbereda väntan på WebSocket: { $error }
app-ws-no-thread = Kan inte starta WebSocket-tråden: { $error }
app-ws-over = Anslutningen till gasho-hub är stängd
app-ws-handshake = Tidsgränsen för handskakningen överskreds
app-ws-ping = gasho-hub svarar inte på ping
app-ws-closed = gasho-hub stängde anslutningen
app-ws-closed-code = gasho-hub stängde anslutningen ({ $code })
app-ws-closed-why = gasho-hub stängde anslutningen ({ $code }: { $reason })
app-ws-kind = Kan inte vänta på den här typen av anslutning
app-ws-address = Hittar ingen adress för { $host }
