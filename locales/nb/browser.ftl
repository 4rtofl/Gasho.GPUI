# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Åpne IntegratedBrowser
browser-close = Lukk IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Åpne IntegratedBrowser ({ $agent } styrer)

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

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } styrer
browser-agent-held = Du styrer. { $agent } venter
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Ta over
# The button beside browser-agent-held.
browser-agent-give = Gi tilbake til { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Peke på «{ $name }»
browser-cursor-click-of = Klikke på «{ $name }»
browser-cursor-click = Klikke
browser-cursor-type-of = Skrive i «{ $name }»
browser-cursor-type = Skrive
browser-cursor-key-of = Trykke på en tast i «{ $name }»
browser-cursor-key = Trykke på en tast
browser-cursor-scroll-of = Rulle i «{ $name }»
browser-cursor-scroll = Rulle
browser-cursor-navigate-of = Åpne «{ $name }»
browser-cursor-navigate = Åpne en side
browser-cursor-read-of = Lese «{ $name }»
browser-cursor-read = Lese siden
browser-cursor-console-of = Lese konsollen for «{ $name }»
browser-cursor-console = Lese konsollen
browser-cursor-screenshot-of = Ta skjermbilde av «{ $name }»
browser-cursor-screenshot = Ta skjermbilde

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Nettlesertilgang
browser-ask = Styre { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Åpne og styre { $site } i nettleseren i resten av denne økten

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Vil du slette informasjonskapsler og lagrede data?
browser-data-note = Du blir logget ut av nettstedene som er åpnet i nettleseren til «{ $session }».
browser-data-clear-now = Slett
browser-data-clearing = Sletter …
browser-data-not-open = Nettleseren er ikke åpen.
