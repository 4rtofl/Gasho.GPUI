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
app-notice-done = Klar
app-notice-permission = Väntar på dig
app-notice-idle = Redo för ny prompt
app-notice-error = Stoppades av ett fel
app-notification-open = Öppna

## Before the connection (src/ui/auth.rs)

app-connecting = Ansluter till Gasho-servern…
app-connect-failed = Kan inte ansluta till Gasho-servern
app-connect-failed-note = Nya försök görs automatiskt. Om du har ändrat URL:en trycker du på ”Återanslut”.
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
app-list-unread-newer = Kunde inte läsa den nya listan från Gasho-servern (gasho-hub). Den föregående listan visas, så vissa uppgifter är inaktuella.
app-list-unread-first = Kunde inte läsa listan från Gasho-servern (gasho-hub), så arbetsservrar och sessioner kan inte visas.
app-list-unread-update = { $told } Uppdatera GPUI-appen och Gasho-servern till de senaste versionerna.
app-list-unread = Kunde inte läsa listan.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } är tillgänglig. Uppdatera appen på samma sätt som du installerade den.
app-update-by-package = { $version } är tillgänglig. Uppdatera appen med det här kommandot.
app-update-move-app = { $version } är tillgänglig. Om du vill uppdatera härifrån flyttar du { $app }.app till mappen Appar och öppnar appen igen.
app-update-downloading = Laddar ned { $version } ({ $percent }{ "\u00A0" }%)
app-update-checking = Kontrollerar { $version }…
app-update-ready = { $version } är redo. Om du öppnar appen igen försvinner text som du inte har skickat.
app-update-ready-unsaved = { $version } är redo. Om du öppnar appen igen försvinner text som du inte har skickat och filändringar som du inte har sparat.
app-update-leave = Öppna igen
app-update-leaving = Öppnar igen med { $version }…
app-update-failed = Kunde inte uppdatera till { $version }. { $why }.
app-update-again = Försök igen
app-update-open-release = Öppna releasen
app-update-did-not-start = { $version } startade inte, så appen återgick till { $this }.
app-update-not-put = Kunde inte byta till { $version }, så appen öppnades igen med { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = Hem
app-worktree-not-listed = Den här worktreen finns inte i sidofältet.
app-worktree-empty = Den här worktreen har inga sessioner. Starta en med + till höger om flikarna, eller öppna en tidigare konversation igen från historiken till vänster.
app-worktree-empty-without-tabs = Den här worktreen har inga sessioner. Starta en, eller öppna en tidigare konversation igen från historiken till vänster på raden ovanför.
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
app-palette-next-session = Gå till nästa session
app-palette-no-next-session = Det här är den sista sessionen i sidofältet.
app-palette-previous-session = Gå till föregående session
app-palette-no-previous-session = Det här är den första sessionen i sidofältet.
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
app-folder-missing = Ange en mapp.
app-launched = Sessionen har startats
app-launched-warning = Sessionen har startats ({ $warning })
app-not-launched = Kunde inte starta sessionen.
app-not-launched-in = Ny session i ”{ $worktree }”: { $why }
app-unknown-reason = okänd orsak
app-register-folder-in-panel = Du kan lägga till mappen via ”Lägg till repo” i sidofältet.
app-register-folder-in-menu = Du kan lägga till mappen via ”Lägg till eller ta bort repon…” i filtermenyn.

## The open session (src/ui/mod.rs)

app-send-failed = Kunde inte skicka
app-not-sent = Kunde inte skicka.
app-task-not-stopped = Kunde inte stoppa uppgiften.
app-not-answered = Kunde inte skicka svaret.
app-cancel-failed = Kunde inte avbryta sändningen.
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

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Kunde inte logga ut: { $error }
app-worktree-not-moved = Kunde inte flytta { $worktrees } ({ $reason }).
app-worktree-not-moved-first = ”{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, ”{ $worktree }”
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
app-settings-not-kept = Kunde inte spara inställningarna. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = Den här enheten är inte registrerad.
app-hub-shuts-out = Gasho-servern tillåter inte anslutningar från den här enhetens nätverk. Kontrollera serverns inställningar (GASHO_ALLOW_NETS) eller använd en URL som börjar med https:// i stället.
app-hub-too-old = Den här versionen av gasho-hub är för gammal. Den använder protokoll { $protocol }, och appen fungerar med { $from }–{ $to }.
app-hub-too-new = Den här GPUI-appen är för gammal. gasho-hub använder protokoll { $protocol }, och appen fungerar med { $from }–{ $to }.
app-hub-url = URL:en måste börja med http:// eller https://: { $url }
app-hub-not-there = { $url } svarar inte som en Gasho-server ({ $why }). { $then }
app-hub-not-where-told = { $hub }, som { $url } hänvisar till, svarar inte som en Gasho-server ({ $why })
app-hub-unreachable = Kan inte ansluta till Gasho-servern.
app-hub-status = { $path } returnerade { $status }
app-hub-status-alone = Gasho-servern returnerade { $status }
app-hub-status-why = Gasho-servern returnerade { $status }: { $why }
app-hub-odd-answer = Svaret från { $path } har inte Gasho-serverns format
app-hub-not-ok = { $path } returnerade ok: false
app-hub-not-json = Svaret från { $path } är inte JSON med { "{" }"hub"{ "}" }
app-hub-not-url = hub i { $path } är inte en URL: { $value }
app-hub-redirect-not-followed = Appen byter inte automatiskt till adressen som { $path } omdirigerar till. Om du har flyttat servern registrerar du enheten igen med den nya URL:en.
app-hub-not-followed = Appen byter inte automatiskt till { $hub }, som { $path } hänvisar till. Om du har flyttat servern registrerar du enheten igen med den nya URL:en.
app-hub-no-cookie = Svaret från Gasho-servern saknar cookien gasho_device
app-hub-refused-too-often = För många försök. Vänta några minuter och ange sedan koden igen.
app-hub-refused-code = Koden är felaktig, har redan använts eller har gått ut.
app-hub-refused = Fel ({ $status }): { $why }
app-hub-answer-unread = Kan inte läsa svaret: { $error }
app-hub-file-unread = Kunde inte läsa filen ({ $status })
app-hub-file-unread-why = Kunde inte läsa filen ({ $status }): { $why }
app-hub-file-cut = Kunde inte läsa hela filen: { $error }
app-hub-file-cut-or-changed = Anslutningen bröts, eller så ändrades filen medan den lästes
app-hub-file-size-unknown = Kunde inte ta reda på hur stor filen är
app-hub-file-refused = Arbetsservern kunde inte läsa den här filen (403)
app-hub-file-gone = Filen finns inte (den har tagits bort eller flyttats)
app-hub-file-offline = Kunde inte läsa filen eftersom arbetsservern är offline (503)
app-hub-file-no-answer = Arbetsservern svarade inte (504)
app-hub-file-too-large = Filen är för stor (gräns: { $limit } MiB)
app-hub-image-failed = Kunde inte läsa bilden: { $error }
app-hub-image-unread = Kunde inte läsa bilden ({ $status })
app-hub-download-failed = Kunde inte ladda ned filen ({ $status })
app-hub-download-failed-why = Kunde inte ladda ned filen ({ $status }): { $why }
app-hub-save-cut = Kunde inte spara hela filen: { $error }
app-hub-save-not-placed = Kunde inte lägga filen där den skulle sparas: { $error }
app-hub-no-temporary = Kunde inte skapa en tillfällig fil
app-hub-no-temporary-why = Kunde inte skapa en tillfällig fil: { $error }
app-hub-no-connection = Kan inte ansluta till gasho-hub: { $error }
app-hub-component-refused = Kunde inte ladda ned komponenten ({ $status })
app-hub-component-refused-why = Kunde inte ladda ned komponenten ({ $status }): { $why }
app-hub-component-failed = Kunde inte ladda ned komponenten: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = En annan uppdatering pågår. Vänta tills den är klar.
app-update-unreachable = Kan inte ansluta till nedladdningskällan: { $error }
app-update-status = Nedladdningskällan returnerade { $status }
app-update-answer-unread = Kan inte läsa svaret från nedladdningskällan: { $error }
app-update-cut = Nedladdningen avbröts: { $error }
app-update-no-folder = Kan inte skapa en mapp för uppdateringen: { $error }
app-update-no-lock = Kan inte få låset för uppdateringen: { $error }
app-update-not-written = Kan inte spara nedladdningen: { $error }
app-update-wrong-size = { $file } är { $came } B, men enligt nedladdningskällan ska storleken vara { $told } B
app-update-wrong-sha256 = SHA-256 för { $file } stämmer inte med den som nedladdningskällan anger
app-update-not-unpacked = Kan inte packa upp { $file }: { $error }
app-update-bad-path = Arkivet innehåller en länk, eller en sökväg som leder utanför arkivet: { $path }
app-update-without-app = { $file } innehåller inte den här appen
app-update-no-program = Arkivet innehåller ingen körbar fil
app-update-not-run = Kan inte köra den nya versionen: { $error }
app-update-run-failed = Kan inte köra den nya versionen ({ $status })
app-update-says-nothing = Den nya versionen anger inte vilken app den är
app-update-says-unread = Kan inte läsa svaret från den nya versionen
app-update-other-app = Arkivet innehåller { $found }, inte { $told }
app-update-not-started = Kan inte starta uppdateringsprocessen: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Kan inte ansluta till { $url }: { $error }
app-ws-cookie = Kan inte skapa en cookie av sparad token
app-ws-no-wait = Kan inte förbereda väntan på WebSocket: { $error }
app-ws-no-thread = Kan inte starta WebSocket-tråden: { $error }
app-ws-handshake = Tidsgränsen för handskakningen överskreds
app-ws-ping = gasho-hub svarar inte på ping
app-ws-closed = gasho-hub stängde anslutningen
app-ws-closed-code = gasho-hub stängde anslutningen ({ $code })
app-ws-closed-why = gasho-hub stängde anslutningen ({ $code }: { $reason })
app-ws-cut = Anslutningen till gasho-hub bröts
app-ws-kind = Kan inte vänta på den här typen av anslutning
app-ws-address = Hittar ingen adress för { $host }
app-ws-full = Kunde inte skicka, eftersom gasho-hub inte tar emot meddelanden
app-ws-too-large = Kunde inte skicka meddelandet, eftersom det är för stort

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = Sidan saknar gashoHost
app-page-version = Versionerna av gashoHost stämmer inte överens (sidan: { $page }, den här appen: { $app })
app-page-stopped = Appen stoppades: { $error }
app-page-no-reason = Sidan angav ingen orsak
app-page-no-answer = Sidan svarade inte
app-direct-registers-both = gasho-daemon på den här datorn registreras också, och rubrikerna och inställningarna behålls.
app-direct-back = Använd utan att registrera
app-direct-moved = gasho-daemon på den här datorn har registrerats på en Gasho-server. Registrera även den här enheten för att fortsätta där du var.
app-direct-not-registered = Kunde inte registrera gasho-daemon på den här datorn: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Android-appen angav ingen host
