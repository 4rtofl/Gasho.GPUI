# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Apri IntegratedBrowser
browser-close = Chiudi IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Apri IntegratedBrowser ({ $agent } ha il controllo)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Nuova scheda
browser-close-tab = Chiudi scheda
browser-widen = Espandi sopra la conversazione
browser-put-beside = Riporta accanto alla conversazione
browser-go-forward = Avanti
browser-stop-loading = Interrompi
browser-more-actions = Altro
browser-address-hint = URL o numero di porta

## The menu

browser-page-width = Larghezza della pagina
browser-width-of-panel = Larghezza del pannello
browser-width-of-tablet = Tablet
browser-width-of-phone = Telefono
browser-open-in-default = Apri nel browser predefinito
browser-clear-site-data = Cancella cookie e dati salvati

## The pages offered

browser-ports = Porte in uso
browser-ports-of = Porte in uso su { $server }
browser-recent-pages = Pagine recenti

## Why there is no page

browser-starting = Apertura del browser in corso…
browser-not-opened = Impossibile aprire il browser
browser-no-chromium = Chromium non è installato
browser-needs-chromium = Per usare il browser bisogna scaricare Chromium su { $server }.
browser-fetch-chromium = Scarica Chromium
browser-fetching-chromium = Download di Chromium in corso
browser-unreachable = Impossibile connettersi a { $place }
browser-port-unused = Nessun programma su { $server } è in ascolto su questa porta.
browser-open-place = Apri { $place }
browser-reconnecting = Riconnessione al server Gasho in corso…
browser-server-unknown = Non si sa nulla di questo server di lavoro.
browser-old-daemon = Su questo server di lavoro gasho-daemon è troppo vecchio per aprire un browser. Aggiorna gasho-daemon.
browser-session-gone = Questa sessione non è sul server di lavoro.

## Errors

browser-only-web = Si possono aprire solo indirizzi http e https.
browser-address-unreadable = Impossibile leggere questo indirizzo.
browser-address-too-long = Questo indirizzo è troppo lungo.
browser-not-copied = Copia non riuscita. { $error }
browser-copied-in-part = Il testo selezionato è lungo, quindi sono stati copiati solo i primi 100.000 caratteri.
browser-paste-too-long = Il testo da incollare è troppo lungo (al massimo 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] È mostrata solo la prima opzione
   *[other] Sono mostrate solo le prime { $count } opzioni
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Aggiungi commento
browser-comment-end = Termina (Esc)
browser-comment-hint = Scrivi un commento
browser-comment-post-now = Pubblica subito
browser-comment-post = Pubblica
browser-comment-put = Aggiungi
browser-comment-delete = Elimina
browser-comment-maybe-sent = Forse non inviato
browser-comments-show = Mostra la pila dei commenti
browser-comments-hide = Chiudi la pila dei commenti
browser-comments-post-all = Pubblica tutti i commenti
browser-comments-post-all-now = Pubblica tutti
browser-comments-count = { $count ->
    [one] { $count } commento
   *[other] { $count } commenti
}
browser-comments-none = Non ci sono commenti.
browser-comments-not-sent = Impossibile inviare i commenti
browser-comments-not-sent-why = Impossibile inviare i commenti. { $why }
browser-session-takes-none = Al momento non si può inviare nulla a questa sessione.
browser-comments-answer-first = Rispondi prima alla domanda o alla richiesta di autorizzazione, poi pubblica.
browser-comments-too-long = Si possono inviare al massimo { $max } caratteri alla volta. Togli qualche commento o accorciali.
browser-comment-post-now-not-kept = Impossibile salvare l’impostazione “Pubblica subito”. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Allega uno screenshot alla conversazione
browser-console-attach = Allega alla conversazione
browser-console-errors = { $count ->
    [one] Console ({ $count } errore)
   *[other] Console ({ $count } errori)
}
browser-console-empty = Ancora niente qui.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } ha il controllo
browser-agent-held = Hai il controllo. { $agent } è in attesa
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Prendi il controllo
# The button beside browser-agent-held.
browser-agent-give = Restituisci a { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Indicare “{ $name }”
browser-cursor-click-of = Fare clic su “{ $name }”
browser-cursor-click = Fare clic
browser-cursor-type-of = Scrivere in “{ $name }”
browser-cursor-type = Scrivere
browser-cursor-key-of = Premere un tasto in “{ $name }”
browser-cursor-key = Premere un tasto
browser-cursor-scroll-of = Scorrere “{ $name }”
browser-cursor-scroll = Scorrere
browser-cursor-navigate-of = Aprire “{ $name }”
browser-cursor-navigate = Aprire una pagina
browser-cursor-read-of = Leggere “{ $name }”
browser-cursor-read = Leggere la pagina
browser-cursor-console-of = Leggere la console di “{ $name }”
browser-cursor-console = Leggere la console
browser-cursor-screenshot-of = Acquisire “{ $name }”
browser-cursor-screenshot = Acquisire uno screenshot

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Autorizzazione per il browser
browser-ask = Controllare { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Apri e controlla { $site } nel browser fino al termine di questa sessione

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Cancellare cookie e dati salvati?
browser-data-note = Verrà eseguito il logout dai siti aperti nel browser di “{ $session }”.
browser-data-clear-now = Cancella
browser-data-clearing = Cancellazione in corso…
browser-data-not-open = Il browser non è aperto.
