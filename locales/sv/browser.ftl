# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Öppna IntegratedBrowser
browser-close = Stäng IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Öppna IntegratedBrowser ({ $agent } styr)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Ny flik
browser-close-tab = Stäng fliken
browser-widen = Utöka över konversationen
browser-put-beside = Placera bredvid konversationen igen
browser-go-forward = Framåt
browser-stop-loading = Stoppa
browser-more-actions = Mer
browser-address-hint = URL eller portnummer

## The menu

browser-page-width = Sidans bredd
browser-width-of-panel = Panelens bredd
browser-width-of-tablet = Surfplatta
browser-width-of-phone = Telefon
browser-open-in-default = Öppna i standardwebbläsaren
browser-clear-site-data = Rensa cookies och sparade data

## The pages offered

browser-ports = Portar som används
browser-ports-of = Portar som används på { $server }
browser-recent-pages = Senaste sidor

## Why there is no page

browser-starting = Öppnar webbläsaren…
browser-not-opened = Kunde inte öppna webbläsaren
browser-no-chromium = Chromium är inte installerat
browser-needs-chromium = För att använda webbläsaren måste Chromium laddas ned till { $server }.
browser-fetch-chromium = Ladda ned Chromium
browser-fetching-chromium = Laddar ned Chromium
browser-unreachable = Kan inte ansluta till { $place }
browser-port-unused = Inget program på { $server } lyssnar på den här porten.
browser-open-place = Öppna { $place }
browser-reconnecting = Ansluter till Gasho-servern igen…
browser-server-unknown = Det finns ingen information om den här arbetsservern.
browser-old-daemon = gasho-daemon på den här arbetsservern är för gammal för att öppna en webbläsare. Uppdatera gasho-daemon.
browser-session-gone = Den här sessionen finns inte på arbetsservern.

## Errors

browser-only-web = Det går bara att öppna http- och https-adresser.
browser-address-unreadable = Kan inte läsa adressen.
browser-address-too-long = Adressen är för lång.
browser-not-copied = Kunde inte kopiera. { $error }
browser-copied-in-part = Den markerade texten är lång, så bara de första 100{ "\u00A0" }000 tecknen kopierades.
browser-paste-too-long = Texten som ska klistras in är för lång (högst 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Bara det första alternativet visas
   *[other] Bara de första { $count } alternativen visas
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Lägg till kommentar
browser-comment-end = Avsluta (Esc)
browser-comment-hint = Skriv en kommentar
browser-comment-post-now = Publicera direkt
browser-comment-post = Publicera
browser-comment-put = Lägg till
browser-comment-delete = Radera
browser-comment-maybe-sent = Kanske inte skickad
browser-comments-show = Visa kommentarsstapel
browser-comments-hide = Stäng kommentarsstapel
browser-comments-post-all = Publicera alla kommentarer
browser-comments-post-all-now = Publicera alla
browser-comments-count = { $count ->
    [one] { $count } kommentar
   *[other] { $count } kommentarer
}
browser-comments-none = Det finns inga kommentarer.
browser-comments-not-sent = Kunde inte skicka kommentarerna
browser-comments-not-sent-why = Kunde inte skicka kommentarerna. { $why }
browser-session-takes-none = Det går inte att skicka något till den här sessionen just nu.
browser-comments-answer-first = Svara på frågan eller behörighetsbegäran först och publicera sedan.
browser-comments-too-long = Det går att skicka högst { $max } tecken åt gången. Ta bort några kommentarer eller korta ner dem.
browser-comment-post-now-not-kept = Kunde inte spara inställningen ”Publicera direkt”. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Bifoga en skärmbild i konversationen
browser-console-attach = Bifoga i konversationen
browser-console-errors = Konsol ({ $count } fel)
browser-console-empty = Inget här än.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } styr
browser-agent-held = Du styr. { $agent } väntar
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Ta över
# The button beside browser-agent-held.
browser-agent-give = Lämna tillbaka till { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Peka på ”{ $name }”
browser-cursor-click-of = Klicka på ”{ $name }”
browser-cursor-click = Klicka
browser-cursor-type-of = Skriva i ”{ $name }”
browser-cursor-type = Skriva
browser-cursor-key-of = Trycka på en tangent i ”{ $name }”
browser-cursor-key = Trycka på en tangent
browser-cursor-scroll-of = Rulla i ”{ $name }”
browser-cursor-scroll = Rulla
browser-cursor-navigate-of = Öppna ”{ $name }”
browser-cursor-navigate = Öppna en sida
browser-cursor-read-of = Läsa ”{ $name }”
browser-cursor-read = Läsa sidan
browser-cursor-console-of = Läsa konsolen för ”{ $name }”
browser-cursor-console = Läsa konsolen
browser-cursor-screenshot-of = Ta en skärmbild av ”{ $name }”
browser-cursor-screenshot = Ta en skärmbild

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Behörighet till webbläsaren
browser-ask = Styra { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Öppna och styra { $site } i webbläsaren under resten av sessionen

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Rensa cookies och sparade data?
browser-data-note = Du loggas ut från de webbplatser som har öppnats i webbläsaren för ”{ $session }”.
browser-data-clear-now = Rensa
browser-data-clearing = Rensar…
browser-data-not-open = Webbläsaren är inte öppen.
