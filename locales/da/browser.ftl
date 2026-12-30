# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Åbn IntegratedBrowser
browser-close = Luk IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Ny fane
browser-close-tab = Luk fane
browser-widen = Udvid over samtalen
browser-put-beside = Sæt tilbage ved siden af samtalen
browser-go-forward = Frem
browser-stop-loading = Stop
browser-more-actions = Mere
browser-address-hint = URL eller portnummer

## The menu

browser-page-width = Sidens bredde
browser-width-of-panel = Panelets bredde
browser-width-of-tablet = Tablet
browser-width-of-phone = Telefon
browser-open-in-default = Åbn i standardbrowseren
browser-clear-site-data = Ryd cookies og gemte data

## The pages offered

browser-ports = Porte i brug
browser-ports-of = Porte i brug på { $server }
browser-recent-pages = Seneste sider

## Why there is no page

browser-starting = Åbner browseren…
browser-not-opened = Kunne ikke åbne browseren
browser-no-chromium = Chromium er ikke installeret
browser-needs-chromium = For at bruge browseren skal Chromium hentes til { $server }.
browser-fetch-chromium = Hent Chromium
browser-fetching-chromium = Henter Chromium
browser-unreachable = Kan ikke oprette forbindelse til { $place }
browser-port-unused = Intet program på { $server } lytter på denne port.
browser-open-place = Åbn { $place }
browser-reconnecting = Opretter forbindelse til Gasho-serveren igen…
browser-server-unknown = Der er ingen oplysninger om denne arbejdsserver.
browser-old-daemon = gasho-daemon på denne arbejdsserver er for gammel til at åbne en browser. Opdater gasho-daemon.
browser-session-gone = Denne session findes ikke på arbejdsserveren.

## Errors

browser-only-web = Kun http- og https-adresser kan åbnes.
browser-address-unreadable = Kan ikke læse adressen.
browser-address-too-long = Adressen er for lang.
browser-not-copied = Kunne ikke kopiere. { $error }
browser-copied-in-part = Den valgte tekst er lang, så kun de første 100.000 tegn blev kopieret.
browser-paste-too-long = Teksten, der skal indsættes, er for lang (højst 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Viser kun den første mulighed
   *[other] Viser kun de første { $count } muligheder
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Tilføj kommentar
browser-comment-end = Afslut (Esc)
browser-comment-hint = Skriv en kommentar
browser-comment-post-now = Send med det samme
browser-comment-post = Send
browser-comment-put = Tilføj
browser-comment-delete = Slet
browser-comment-maybe-sent = Er måske ikke sendt
browser-comments-show = Vis kommentarstak
browser-comments-hide = Luk kommentarstak
browser-comments-post-all = Send alle kommentarer
browser-comments-post-all-now = Send alle
browser-comments-count = { $count ->
    [one] { $count } kommentar
   *[other] { $count } kommentarer
}
browser-comments-none = Der er ingen kommentarer.
browser-comments-not-sent = Kunne ikke sende kommentarerne
browser-comments-not-sent-why = Kunne ikke sende kommentarerne. { $why }
browser-session-takes-none = Der kan ikke sendes noget til denne session lige nu.
browser-comments-answer-first = Besvar først spørgsmålet eller anmodningen om tilladelse, og send derefter.
browser-comments-too-long = Der kan højst sendes { $max } tegn ad gangen. Fjern nogle kommentarer, eller gør dem kortere.
browser-comment-post-now-not-kept = Kunne ikke gemme indstillingen “Send med det samme”. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Vedhæft et skærmbillede til samtalen
browser-console-attach = Vedhæft til samtalen
browser-console-errors = Konsol ({ $count } fejl)
browser-console-empty = Her er ikke noget endnu.

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Vil du rydde cookies og gemte data?
browser-data-note = Du bliver logget ud af de websteder, der er åbnet i browseren for “{ $session }”.
browser-data-clear-now = Ryd
browser-data-clearing = Rydder…
browser-data-not-open = Browseren er ikke åben.
