# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Apri IntegratedBrowser
browser-close = Chiudi IntegratedBrowser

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

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Cancellare cookie e dati salvati?
browser-data-note = Verrà eseguito il logout dai siti aperti nel browser di “{ $session }”.
browser-data-clear-now = Cancella
browser-data-clearing = Cancellazione in corso…
browser-data-not-open = Il browser non è aperto.
