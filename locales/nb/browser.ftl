# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Åpne IntegratedBrowser
browser-close = Lukk IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Ny fane
browser-close-tab = Lukk fanen
browser-widen = Utvid over samtalen
browser-put-beside = Sett tilbake ved siden av samtalen
browser-go-forward = Frem
browser-stop-loading = Stopp
browser-more-actions = Mer
browser-address-hint = URL eller portnummer

## The menu

browser-page-width = Sidebredde
browser-width-of-panel = Panelets bredde
browser-width-of-tablet = Nettbrett
browser-width-of-phone = Telefon
browser-open-in-default = Åpne i standardnettleseren
browser-clear-site-data = Slett informasjonskapsler og lagrede data

## The pages offered

browser-ports = Porter i bruk
browser-ports-of = Porter i bruk på { $server }
browser-recent-pages = Siste sider

## Why there is no page

browser-starting = Åpner nettleseren …
browser-not-opened = Kunne ikke åpne nettleseren
browser-no-chromium = Chromium er ikke installert
browser-needs-chromium = For å bruke nettleseren må Chromium lastes ned til { $server }.
browser-fetch-chromium = Last ned Chromium
browser-fetching-chromium = Laster ned Chromium
browser-unreachable = Kan ikke koble til { $place }
browser-port-unused = Ingen programmer på { $server } lytter på denne porten.
browser-open-place = Åpne { $place }
browser-reconnecting = Kobler til Gasho-serveren på nytt …
browser-server-unknown = Det finnes ingen opplysninger om denne arbeidsserveren.
browser-old-daemon = gasho-daemon på denne arbeidsserveren er for gammel til å åpne en nettleser. Oppdater gasho-daemon.
browser-session-gone = Denne økten finnes ikke på arbeidsserveren.

## Errors

browser-only-web = Bare http- og https-adresser kan åpnes.
browser-address-unreadable = Kan ikke lese adressen.
browser-address-too-long = Adressen er for lang.
browser-not-copied = Kunne ikke kopiere. { $error }
browser-copied-in-part = Den valgte teksten er lang, så bare de første 100{ "\u00A0" }000 tegnene ble kopiert.
browser-paste-too-long = Teksten som skal limes inn, er for lang (høyst 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Viser bare det første alternativet
   *[other] Viser bare de første { $count } alternativene
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Legg til kommentar
browser-comment-end = Avslutt (Esc)
browser-comment-hint = Skriv en kommentar
browser-comment-post-now = Publiser med en gang
browser-comment-post = Publiser
browser-comment-put = Legg til
browser-comment-delete = Slett
browser-comment-maybe-sent = Er kanskje ikke sendt
browser-comments-show = Vis kommentarstabel
browser-comments-hide = Lukk kommentarstabel
browser-comments-post-all = Publiser alle kommentarer
browser-comments-post-all-now = Publiser alle
browser-comments-count = { $count ->
    [one] { $count } kommentar
   *[other] { $count } kommentarer
}
browser-comments-none = Det er ingen kommentarer.
browser-comments-not-sent = Kunne ikke sende kommentarene
browser-comments-not-sent-why = Kunne ikke sende kommentarene. { $why }
browser-session-takes-none = Kan ikke sende noe til denne økten nå.
browser-comments-answer-first = Svar på spørsmålet eller forespørselen om tillatelse først, og publiser etterpå.
browser-comments-too-long = Du kan sende opptil { $max } tegn om gangen. Fjern noen kommentarer eller gjør dem kortere.
browser-comment-post-now-not-kept = Kunne ikke lagre innstillingen «Publiser med en gang». { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Legg ved et skjermbilde i samtalen
browser-console-attach = Legg ved i samtalen
browser-console-errors = Konsoll ({ $count } feil)
browser-console-empty = Ingenting her ennå.

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Vil du slette informasjonskapsler og lagrede data?
browser-data-note = Du blir logget ut av nettstedene som er åpnet i nettleseren til «{ $session }».
browser-data-clear-now = Slett
browser-data-clearing = Sletter …
browser-data-not-open = Nettleseren er ikke åpen.
