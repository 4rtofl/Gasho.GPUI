# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Apri nel visualizzatore
viewer-close = Chiudi (Esc)
viewer-open-elsewhere = Apri in un’altra app
viewer-open-elsewhere-tip = Salvalo su questo dispositivo in sola lettura e aprilo nell’app predefinita del sistema
viewer-opening = Apertura in corso…
viewer-opened = Il file è stato passato a un’altra app. Se non si apre, apri tu il file salvato: { $file }
viewer-not-opened = Impossibile aprire il file in un’altra app: { $error }
viewer-folder-not-made = Impossibile creare una cartella in cui salvarlo: { $error }
viewer-save = Salva
viewer-save-tip = Salva su questo dispositivo
viewer-save-tip-busy = È in corso il salvataggio di un altro file. Al termine potrai salvare questo.
viewer-saving = Salvataggio…
viewer-kind = File { $extension }
viewer-kind-unknown = File
viewer-loading = Caricamento…
viewer-empty = Questo file è vuoto.
viewer-offline = Il server di lavoro è offline, quindi non si può leggere il file. Riaprilo quando il server sarà connesso.
viewer-too-large = Questo file supera i 50 MB, quindi il contenuto non viene mostrato. Premi “Salva” per salvarlo su questo dispositivo.
viewer-text-too-large = Questo file è troppo grande, quindi il contenuto non viene mostrato. Il limite per i testi è di 1 MB.
viewer-not-shown = Impossibile mostrare il contenuto dei file in questo formato.
viewer-not-shown-large = Impossibile mostrare il contenuto dei file in questo formato. (Il limite per i file di testo è di 1 MB.)
viewer-not-text = Impossibile mostrare il contenuto perché non è leggibile come testo UTF-8. Il file ha un’altra codifica o non è un testo.
viewer-reader-stopped = Impossibile aprire il file. Il processo che ne legge il contenuto si è interrotto a metà.
viewer-timed-out = Impossibile aprire il file. Dopo 30 secondi il contenuto non era ancora stato letto, quindi la lettura è stata interrotta.
viewer-given-up = La lettura del file è stata interrotta.

## A 3D model

viewer-model-broken = Impossibile aprire il file perché è danneggiato.
viewer-model-empty = Impossibile mostrarlo perché il file non contiene superfici 3D.
viewer-model-too-fine = Impossibile mostrarlo perché il modello è troppo dettagliato.
viewer-model-too-complex = Impossibile mostrarlo perché il modello è troppo complesso.
viewer-model-version = Impossibile mostrare i file glTF { $version }. È supportata solo la versione 2.
viewer-model-needs = Impossibile mostrarlo perché il file usa { $name }, che non è supportato.
viewer-model-elsewhere = Impossibile mostrarlo perché parte del contenuto si trova in un altro file.
viewer-model-size = Profondità { $depth } × larghezza { $width } × altezza { $height }
viewer-model-size-meters = Profondità { $depth } × larghezza { $width } × altezza { $height } m
viewer-model-size-tip = Il file non indica l’unità delle lunghezze né quale sia l’alto. La maggior parte dei programmi di stampa 3D le legge in mm. Il modello è mostrato con { $up } verso l’alto.
viewer-model-size-meters-tip = Le lunghezze sono lette in metri, come prevede glTF. Alcuni programmi le esportano in mm senza convertirle.
viewer-model-triangles = Triangoli: { $count }
viewer-model-pictures-missing = Le texture che non si possono leggere sono mostrate come colori uniformi.
viewer-model-front = Fronte
viewer-model-front-tip = Vedi di fronte, con l’intero modello visibile
viewer-model-top = Alto
viewer-model-top-tip = Vedi dall’alto, con l’intero modello visibile
viewer-model-side = Lato
viewer-model-side-tip = Vedi da destra, con l’intero modello visibile
viewer-model-flat-tip = Il modello è piatto e da questo lato non si vede

viewer-book-broken = Impossibile aprire il file. È danneggiato o non è un file EPUB.
viewer-book-drm = Impossibile aprire questo e-book perché è protetto da DRM, che ne impedisce la copia.
viewer-book-no-chapter = Impossibile mostrare il testo perché il file di questo capitolo non è leggibile.
viewer-book-empty-chapter = Questo capitolo non ha testo da mostrare.
viewer-book-broken-chapter = Il file di questo capitolo è danneggiato, quindi è mostrata solo la parte leggibile.
viewer-book-long-chapter = Questo capitolo è lungo, quindi è mostrata solo la prima parte.
viewer-book-many-pictures = Alcune immagini non sono mostrate perché questo capitolo ne ha molte o richiedono troppo tempo per essere disegnate.
viewer-book-no-picture = Impossibile mostrare l’immagine
viewer-book-no-picture-named = Impossibile mostrare l’immagine: { $name }
viewer-book-chapter = Capitolo { $number }
viewer-book-contents = Indice
viewer-book-text = Testo
viewer-book-previous = Capitolo precedente
viewer-book-next = Capitolo successivo
viewer-book-smaller = Riduci il testo
viewer-book-larger = Ingrandisci il testo

viewer-json-search = Cerca nomi e valori
viewer-json-not-found = Nessun risultato
viewer-json-previous = Precedente
viewer-json-next = Successivo
viewer-json-copy-path = Copia percorso
viewer-json-copy-value = Copia valore
viewer-json-copied = Copiato
viewer-json-line-broken = Impossibile leggerlo come JSON
viewer-json-broken = La sintassi JSON è errata alla riga { $line }. Il file è mostrato come testo.
viewer-json-broken-large = La sintassi JSON è errata alla riga { $line }. Come testo si possono mostrare solo file fino a 1 MB.
viewer-json-too-many = Il file ha più di 600.000 elementi, quindi il contenuto non viene mostrato.
viewer-json-too-large = Il file è troppo grande, quindi il contenuto non viene mostrato. Un JSON può arrivare a 10 MB.
viewer-frames-play = Riproduci
viewer-frames-stop = Ferma
viewer-frame-previous = Fotogramma precedente
viewer-frame-next = Fotogramma successivo

viewer-play = Riproduci
viewer-pause = Metti in pausa
viewer-sound-not-played = Impossibile riprodurre l’audio. { $why }
viewer-sound-broken = Impossibile riprodurre questo audio. Il file è danneggiato o il formato non è supportato.
viewer-sound-timed-out = Dopo 30 secondi l’audio non era ancora stato letto, quindi la lettura è stata interrotta.
viewer-sound-reader-stopped = Il processo che legge l’audio si è interrotto a metà.
viewer-sound-no-device = Nessun dispositivo di uscita audio trovato.
viewer-sound-device-busy = Un’altra app sta usando il dispositivo di uscita audio.
viewer-sound-device-failed = Impossibile usare il dispositivo di uscita audio ({ $error }).
viewer-sound-no-library = Su questo dispositivo manca la libreria per riprodurre l’audio (libasound.so.2).
viewer-archive-facts = File: { $count } · { $size } dopo l’estrazione
viewer-archive-cut = I file sono troppi, quindi vengono mostrate solo le righe 1–{ $count }.
viewer-archive-empty = In questo archivio non ci sono file.
viewer-archive-password = Impossibile aprirlo perché è protetto da password.
viewer-archive-unsupported = Impossibile aprirlo perché è compresso con un metodo non supportato.
viewer-archive-too-much-memory = Impossibile aprirlo perché richiederebbe troppa memoria.
viewer-archive-split = Impossibile aprirlo perché è solo una parte di un archivio diviso.
viewer-archive-broken = Impossibile aprire il file. Non è leggibile come archivio e potrebbe essere danneggiato.
viewer-archive-broken-file = Impossibile estrarre il file dall’archivio. Potrebbe essere danneggiato.
viewer-archive-no-file = Impossibile aprirlo perché è un link o un altro elemento senza contenuto proprio.
viewer-mail-facts = Allegati: { $count }
viewer-mail-no-subject = (Nessun oggetto)
viewer-mail-from = Da
viewer-mail-to = A
viewer-mail-cc = Cc
viewer-mail-date = Data
viewer-mail-unnamed = Allegato { $number }{ $extension }
viewer-mail-no-body = In questa email non c’è testo.
viewer-mail-only-rtf = Impossibile mostrare il testo perché è in un formato non supportato (RTF).
viewer-mail-sealed = Impossibile mostrare il testo perché è cifrato o firmato digitalmente (S/MIME o PGP).
viewer-mail-cut = Il testo è lungo, quindi viene mostrato solo il primo 1 MB.
viewer-mail-broken = Impossibile aprire il file. Non è leggibile come email e potrebbe essere danneggiato.
viewer-mail-broken-file = Impossibile estrarre il file dall’email. Potrebbe essere danneggiato.
viewer-mail-no-contents = Il contenuto di questo file non è nell’email.
viewer-mail-embedded = Impossibile estrarlo perché è una figura o una tabella incorporata nel testo.
viewer-image-broken = Impossibile mostrare l’immagine. Potrebbe essere danneggiata.
viewer-image-too-large = L’immagine è troppo grande, quindi non viene mostrata.
viewer-inner-save-timed-out = Dopo 10 minuti il salvataggio non era ancora finito, quindi è stato interrotto.
viewer-inner-save-stopped = Il processo che estrae il file si è fermato a metà.
viewer-pdf-broken = Impossibile aprire il file. Non è leggibile come PDF e potrebbe essere danneggiato.
viewer-pdf-locked = Impossibile aprirlo perché è protetto da password.
viewer-pdf-unknown-lock = Impossibile aprire questo PDF perché il suo tipo di crittografia non è supportato.
viewer-page-not-shown = Impossibile mostrare questa pagina. { $why }
viewer-page-not-shown-zoomed = Impossibile mostrare questa pagina con questo zoom. { $why }
viewer-page-timed-out = Dopo 30 secondi la pagina non era ancora disegnata, quindi il disegno è stato interrotto.
viewer-page-stopped = Il processo che disegna la pagina si è fermato a metà.
viewer-page-drawing = Disegno della pagina…
viewer-page-not-shown-short = Non disegnabile
viewer-page-drawing-short = Disegno…
viewer-word-broken = Impossibile aprire il file. Non è leggibile come file di Word e potrebbe essere danneggiato o in un altro formato.
viewer-word-no-text = Impossibile aprire il file. Non si riesce a leggere alcun testo. Potrebbe essere danneggiato o contenere solo immagini.
viewer-word-95 = Impossibile aprire il file. Il testo dei file creati con Word 95 in giapponese e in alcune altre lingue non è leggibile.
viewer-word-doc-note = Questo file è in un vecchio formato di Word, quindi vengono mostrati solo il testo e le tabelle. L’originale ha un aspetto diverso.
viewer-zoom = Zoom
viewer-zoom-in = Ingrandisci
viewer-zoom-out = Riduci
viewer-zoom-width = Adatta alla larghezza
viewer-zoom-width-tip = Adatta la larghezza delle pagine al riquadro
viewer-excel-locked = Impossibile aprirlo perché è protetto, ad esempio da una password.
viewer-excel-broken = Impossibile aprire il file. È danneggiato o non è un file Excel.
viewer-excel-too-wide = Impossibile mostrarlo perché le celle occupano un intervallo troppo grande. Premi “Apri in un’altra app” per aprirlo in Excel o in un’app simile.
viewer-sheet-empty = Questo foglio non ha celle da mostrare.
viewer-sheet-not-read = Impossibile leggere questo foglio. Premi “Apri in un’altra app” per vederlo.
viewer-sheet-timed-out = Dopo 30 secondi questo foglio non era ancora stato letto, quindi la lettura è stata interrotta. Premi “Apri in un’altra app” per vederlo.
viewer-table-cut = La tabella è grande, quindi vengono mostrate solo le righe 1–{ $count }.
viewer-table-cut-in-row = La tabella è grande, quindi vengono mostrate solo le righe 1–{ $count }, l’ultima solo in parte.
viewer-table-cell = Riga { $row } · { $column }

viewer-database-not-sqlite = Impossibile aprire il file. È crittografato o non è un database SQLite.
viewer-database-broken = Impossibile aprire il file. È danneggiato e non può essere letto.
viewer-database-no-tables = Questo database non ha tabelle.
viewer-database-table-unread = Impossibile leggere le righe di questa tabella.
viewer-database-wal = Questo database è in modalità WAL. Le righe appena scritte potrebbero non comparire ancora.
viewer-database-rows = { $count ->
    [one] { $count } riga
   *[other] { $count } righe
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ riga
   *[other] { $count }+ righe
}
viewer-database-rows-cut = Alcune righe non sono mostrate perché contengono valori grandi.
viewer-database-rows-unread = Impossibile leggere alcune righe.
viewer-database-cell-unread = Illeggibile
viewer-database-cell-text = Testo, { $size }
viewer-database-cell-binary = Binario, { $size }
