# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = File
files-new = Nuovo file
files-new-tip = Crea un nuovo file in questa cartella
files-edit = Modifica
files-edit-tip = Modifica questo file
files-edit-read-only = Non si può scrivere in questo file (sola lettura)
files-stop-editing = Annulla
files-save-tip = Salva (Ctrl+S, ⌘S)

## A new file

files-new-name = Nome del nuovo file (verrà creato in questa cartella)
files-create = Crea
files-creating = Creazione in corso…
files-not-created = Impossibile creare il file.
files-name-missing = Inserisci un nome per il file.
files-name-spaces = Il nome di un file non può iniziare o finire con uno spazio.
files-name-not-allowed = Questo nome non si può usare.
files-name-slash = Un nome non può contenere /. Per creare il file in un’altra cartella, apri prima quella cartella.
files-name-control = Il nome di un file non può contenere ritorni a capo o caratteri di controllo.
files-name-long = Il nome del file è troppo lungo.

## The files of a folder

files-empty-folder = Questa cartella è vuota.
files-truncated = Elementi mostrati: i primi { $count } in ordine di nome.
files-read-at = Caricato alle ore { $time }
files-outside = Fuori dalla cartella
files-outside-tip = Non si possono aprire i link che portano fuori dalla cartella della sessione.
files-broken-link = Link interrotto
files-cannot-open = Non apribile
files-unsaved = Non salvato

## A file

files-changed = Modificato { $time }
files-lines = { $count ->
    [one] { $count } riga
   *[other] { $count } righe
}
files-crlf = I ritorni a capo di questo file sono CRLF. Restano CRLF anche al salvataggio.
files-read-only = Sola lettura
files-unsaved-changes = Modifiche non salvate
files-saved = Salvato (ore { $time })
files-view = Anteprima
files-source = Testo
files-wrap = A capo automatico
files-wrap-tip = Manda a capo le righe lunghe
files-too-large = Questo file è troppo grande per essere mostrato ({ $size }). Il limite è di 1 MB per i testi e di 5 MB per le immagini.
files-not-text = Questo file non viene mostrato perché non è un file di testo (è binario o la sua codifica non è UTF-8).
files-empty-file = Questo file è vuoto.
files-encoding-auto = Automatica
files-view-only = Sola lettura
files-view-only-tip = Si possono modificare e salvare solo i file leggibili correttamente come UTF-8
files-crlf-view-only = Questo file ha fine riga CRLF.
files-loading = Caricamento…
files-line-too-long = Una riga è troppo lunga, quindi il testo non viene mostrato. Se la codifica è sbagliata, scegline un’altra nel campo in alto.
files-not-text-in-encoding = Il file non è leggibile come testo, quindi non viene mostrato. Prova a scegliere un’altra codifica nel campo in alto.

## Saving a file

files-not-saved = Impossibile salvare il file.
files-conflict = Questo file è cambiato da quando hai iniziato a modificarlo (potrebbe essere stato Claude). Se lo sovrascrivi, quelle modifiche andranno perse.
files-conflict-refused = Il file non è stato salvato. È cambiato da quando hai iniziato a modificarlo (potrebbe essere stato Claude). Se lo sovrascrivi, quelle modifiche andranno perse.
files-overwrite = Sovrascrivi
files-discard-and-reload = Scarta le modifiche e ricarica
files-discard-and-reload-question = Scartare le tue modifiche e caricare il file com’è ora?
files-discard-question = Scartare le modifiche non salvate e uscire dalla modifica?
files-leave-title = Uscire dal sito?
files-leave-detail = Le modifiche apportate potrebbero non essere salvate.
files-leave = Esci
files-view-not-kept = Impossibile salvare la modalità di visualizzazione dei file. { $error }

## A picture

files-image-loading = Caricamento dell’immagine…
files-image-format = Impossibile mostrare le immagini in questo formato ({ $type }).
files-image-unreadable = Impossibile leggere i dati dell’immagine.
files-image-not-decoded = Impossibile decodificare l’immagine. { $error }
files-image-not-read = Il file non viene mostrato perché non è leggibile come immagine.
files-image-too-large = Questa immagine è troppo grande per essere mostrata ({ $size }). Il limite per le immagini è di 5 MB.
files-image-previous = Immagine precedente (←)
files-image-next = Immagine successiva (→)
files-image-scale = Zoom
files-image-fit = Adatta
files-image-fit-tip = Torna alla dimensione in cui si vede l’intera immagine

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Torna alla sessione
files-panel-width-not-kept = Impossibile salvare la larghezza del pannello. { $error }
files-session-not-found = Impossibile trovare questa sessione. È terminata, oppure gasho-daemon su { $name } non è connesso.
files-session-not-found-unnamed = Impossibile trovare questa sessione. È terminata, oppure gasho-daemon su questo server di lavoro non è connesso.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminale
files-terminal-end = Termina shell
files-terminal-opening = Apertura in corso…
files-terminal-reopen = Riapri
files-terminal-reconnecting = Riconnessione al server Gasho in corso…
files-terminal-exited = La shell è terminata.
files-terminal-exited-code = La shell è terminata (codice di uscita { $code }).
files-terminal-exited-error = Il terminale si è chiuso: { $error }
files-terminal-not-opened = Impossibile aprire il terminale.
files-terminal-hub-old = Questa versione di gasho-hub non supporta i terminali. Aggiorna gasho-hub.
files-terminal-not-permitted = { $plugin } non ha l’autorizzazione per aprire un terminale (permissions in gasho-plugin.json).
files-terminal-server-unknown = Questo server di lavoro è sconosciuto.
files-terminal-daemon-old = La versione di gasho-daemon su questo server di lavoro è troppo vecchia per aprire un terminale. Aggiorna gasho-daemon.
files-terminal-no-session = Questa sessione non è sul server di lavoro.
