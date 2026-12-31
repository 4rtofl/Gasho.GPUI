# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Åpne i visningsprogrammet
viewer-close = Lukk (Esc)
viewer-open-elsewhere = Åpne i en annen app
viewer-open-elsewhere-tip = Lagre den skrivebeskyttet på denne enheten, og åpne den i standardappen i operativsystemet
viewer-opening = Åpner …
viewer-opened = Filen er sendt til en annen app. Hvis den ikke åpnes, kan du åpne den lagrede filen selv: { $file }
viewer-not-opened = Kunne ikke åpne filen i en annen app: { $error }
viewer-folder-not-made = Kunne ikke opprette en mappe å lagre i: { $error }
viewer-save = Lagre
viewer-save-tip = Lagre på denne enheten
viewer-save-tip-busy = En annen fil lagres. Du kan lagre denne når det er ferdig.
viewer-saving = Lagrer …
viewer-kind = { $extension }-fil
viewer-kind-unknown = Fil
viewer-loading = Laster inn …
viewer-empty = Denne filen er tom.
viewer-offline = Arbeidsserveren er frakoblet, så filen kan ikke leses. Åpne den på nytt når serveren er tilkoblet.
viewer-too-large = Denne filen er større enn 50 MB, så innholdet vises ikke. Trykk på «Lagre» for å lagre den på denne enheten.
viewer-text-too-large = Denne filen er for stor, så innholdet vises ikke. Tekst kan være på opptil 1 MB.
viewer-not-shown = Kan ikke vise innholdet i filer i dette formatet.
viewer-not-shown-large = Kan ikke vise innholdet i filer i dette formatet. (Tekstfiler kan være på opptil 1 MB.)
viewer-not-text = Kan ikke vise innholdet fordi det ikke kan leses som UTF-8-tekst. Filen har en annen tegnkoding eller er ikke tekst.
viewer-reader-stopped = Kunne ikke åpne filen. Prosessen som leser innholdet, stoppet underveis.
viewer-timed-out = Kunne ikke åpne filen. Innholdet var ikke lest etter 30 sekunder, så lesingen ble stoppet.
viewer-given-up = Lesingen av filen ble stoppet.

## A 3D model

viewer-model-broken = Kunne ikke åpne filen fordi den er skadet.
viewer-model-empty = Kan ikke vises fordi filen ikke inneholder 3D-flater.
viewer-model-too-fine = Kan ikke vises fordi modellen er for detaljert.
viewer-model-too-complex = Kan ikke vises fordi modellen er for kompleks.
viewer-model-version = Kan ikke vise glTF { $version }-filer. Bare versjon 2 støttes.
viewer-model-needs = Kan ikke vises fordi filen bruker { $name }, som ikke støttes.
viewer-model-elsewhere = Kan ikke vises fordi en del av innholdet ligger i en annen fil.
viewer-model-size = Dybde { $depth } × bredde { $width } × høyde { $height }
viewer-model-size-meters = Dybde { $depth } × bredde { $width } × høyde { $height } m
viewer-model-size-tip = Filen oppgir verken lengdeenheten eller hva som er opp. De fleste 3D-utskriftsprogrammer leser lengdene som mm. Modellen vises med { $up } opp.
viewer-model-size-meters-tip = Lengder leses som meter, slik glTF angir. Noen programmer eksporterer dem i mm uten å regne om.
viewer-model-triangles = Trekanter: { $count }
viewer-model-pictures-missing = Teksturer som ikke kan leses, vises som ensfargede flater.
viewer-model-front = Forfra
viewer-model-front-tip = Se forfra med hele modellen synlig
viewer-model-top = Ovenfra
viewer-model-top-tip = Se ovenfra med hele modellen synlig
viewer-model-side = Fra siden
viewer-model-side-tip = Se fra høyre med hele modellen synlig
viewer-model-flat-tip = Modellen er flat og kan ikke ses fra denne siden

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Navn ikke oppgitt
viewer-font-weight = Vekt
viewer-font-weights = { $min }–{ $max } (vist med { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Laget av
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Lisens
viewer-font-not-said = Ikke oppgitt
viewer-font-field = Skriv inn en prøvetekst
viewer-font-absent = Finnes ikke i denne skrifttypen: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = latinske bokstaver
viewer-font-digits = sifre
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ står for et tegn som skrifttypen ikke har.
viewer-font-colored = Tegn som er tegnet i farger eller som bilder, kan ikke vises riktig.
viewer-font-broken = Kunne ikke åpne filen. Den er skadet eller er ikke en skrifttypefil.
viewer-font-only-images = Kan ikke vise skrifttyper der tegnene er bilder.
viewer-font-too-detailed = Kan ikke vise skrifttypen fordi tegnene er for detaljerte.
viewer-font-text-too-long = Kan ikke vise så lang tekst fordi tegnene i skrifttypen er detaljerte. Prøv en kortere tekst.

viewer-book-broken = Kunne ikke åpne filen. Den er skadet eller er ikke en EPUB-fil.
viewer-book-drm = E-boken kan ikke åpnes fordi den er beskyttet med DRM, som hindrer kopiering.
viewer-book-no-chapter = Kan ikke vise teksten fordi filen til kapittelet ikke kan leses.
viewer-book-empty-chapter = Dette kapittelet har ingen tekst å vise.
viewer-book-broken-chapter = Filen til kapittelet er skadet, så bare den delen som kunne leses, vises.
viewer-book-long-chapter = Kapittelet er langt, så bare den første delen vises.
viewer-book-many-pictures = Noen bilder vises ikke fordi kapittelet har mange, eller fordi de tar for lang tid å tegne.
viewer-book-no-picture = Bildet kan ikke vises
viewer-book-no-picture-named = Bildet kan ikke vises: { $name }
viewer-book-chapter = Kapittel { $number }
viewer-book-contents = Innhold
viewer-book-text = Tekst
viewer-book-previous = Forrige kapittel
viewer-book-next = Neste kapittel
viewer-book-smaller = Gjør teksten mindre
viewer-book-larger = Gjør teksten større

viewer-json-search = Søk i navn og verdier
viewer-json-not-found = Ikke funnet
viewer-json-previous = Forrige
viewer-json-next = Neste
viewer-json-copy-path = Kopier sti
viewer-json-copy-value = Kopier verdi
viewer-json-copied = Kopiert
viewer-json-line-broken = Kan ikke leses som JSON
viewer-json-broken = JSON-syntaksen er feil på linje { $line }. Filen vises som tekst.
viewer-json-broken-large = JSON-syntaksen er feil på linje { $line }. Bare filer på opptil 1 MB kan vises som tekst.
viewer-json-too-many = Filen har mer enn 600 000 elementer, så innholdet vises ikke.
viewer-json-too-large = Filen er for stor, så innholdet vises ikke. JSON kan være opptil 10 MB.
viewer-notebook-not-one = Dette er ikke en gyldig Jupyter Notebook. Filen vises som tekst.
viewer-notebook-not-one-large = Dette er ikke en gyldig Jupyter Notebook. Bare filer på opptil 1 MB kan vises som tekst.
viewer-notebook-old = Denne Jupyter Notebook-filen er i et gammelt format (nbformat 3 eller eldre), så den kan ikke vises som celler. Filen vises som tekst.
viewer-notebook-old-large = Denne Jupyter Notebook-filen er i et gammelt format (nbformat 3 eller eldre), så den kan ikke vises som celler. Bare filer på opptil 1 MB kan vises som tekst.
viewer-notebook-empty = Denne notatboken har ingen celler.
viewer-notebook-more-cells = { $count ->
    [one] Notatboken er stor, så { $count } celle til vises ikke.
   *[other] Notatboken er stor, så { $count } celler til vises ikke.
}
viewer-notebook-large-cell = Denne cellen er for stor, så den vises ikke.
viewer-notebook-more-results = { $count ->
    [one] Det er for mange resultater, så { $count } resultat til vises ikke.
   *[other] Det er for mange resultater, så { $count } resultater til vises ikke.
}
viewer-notebook-more-lines = { $count ->
    [one] Teksten er for lang, så { $count } linje til vises ikke.
   *[other] Teksten er for lang, så { $count } linjer til vises ikke.
}
viewer-notebook-html-cell = Denne cellen er HTML og kan ikke vises her.
viewer-notebook-html-cell-pictures = Denne cellen er HTML, så bare bildene vises her.
viewer-notebook-html-attachment = Dette vedlegget er HTML og kan ikke vises her.
viewer-notebook-html-attachment-pictures = Dette vedlegget er HTML, så bare bildene vises her.
viewer-notebook-html-result = Dette resultatet er HTML og kan ikke vises her.
viewer-notebook-html-result-pictures = Dette resultatet er HTML, så bare bildene vises her.
viewer-notebook-attachment-not-shown = Dette vedlegget ({ $type }) kan ikke vises her.
viewer-notebook-result-not-shown = Dette resultatet ({ $type }) kan ikke vises her.
viewer-notebook-picture-too-large = Bildet er for stort til å vises.
viewer-notebook-picture-not-read = Kunne ikke vise bildet.
viewer-frames-play = Spill av
viewer-frames-stop = Stopp
viewer-frame-previous = Forrige bilde
viewer-frame-next = Neste bilde

viewer-play = Spill av
viewer-pause = Pause
viewer-sound-not-played = Kan ikke spille av lyden. { $why }
viewer-sound-broken = Denne lyden kan ikke spilles av. Filen er skadet, eller formatet støttes ikke.
viewer-sound-timed-out = Lyden var ikke lest etter 30 sekunder, så lesingen ble stoppet.
viewer-sound-reader-stopped = Prosessen som leser lyden, stoppet underveis.
viewer-sound-no-device = Fant ingen lydenhet.
viewer-sound-device-busy = En annen app bruker lydenheten.
viewer-sound-device-failed = Kunne ikke bruke lydenheten ({ $error }).
viewer-sound-no-library = Denne enheten mangler biblioteket for å spille av lyd (libasound.so.2).
viewer-archive-facts = Filer: { $count } · { $size } utpakket
viewer-archive-cut = Det er for mange filer, så bare rad 1–{ $count } vises.
viewer-archive-empty = Det er ingen filer i arkivet.
viewer-archive-password = Kan ikke åpnes fordi filen er beskyttet med passord.
viewer-archive-unsupported = Kan ikke åpnes fordi filen er komprimert med en metode som ikke støttes.
viewer-archive-too-much-memory = Kan ikke åpnes fordi det ville brukt for mye minne.
viewer-archive-split = Kan ikke åpnes fordi filen er én del av et oppdelt arkiv.
viewer-archive-broken = Kunne ikke åpne filen. Den kan ikke leses som et arkiv og kan være skadet.
viewer-archive-broken-file = Kunne ikke pakke ut filen fra arkivet. Den kan være skadet.
viewer-archive-no-file = Kan ikke åpnes fordi det er en lenke eller noe annet uten eget innhold.
viewer-mail-facts = Vedlegg: { $count }
viewer-mail-no-subject = (Uten emne)
viewer-mail-from = Fra
viewer-mail-to = Til
viewer-mail-cc = Cc
viewer-mail-date = Dato
viewer-mail-unnamed = Vedlegg { $number }{ $extension }
viewer-mail-no-body = Det er ingen tekst i denne e-posten.
viewer-mail-only-rtf = Kan ikke vise teksten fordi den er i et format som ikke støttes (RTF).
viewer-mail-sealed = Kan ikke vise teksten fordi den er kryptert eller digitalt signert (S/MIME eller PGP).
viewer-mail-cut = Teksten er lang, så bare den første 1 MB vises.
viewer-mail-broken = Kunne ikke åpne filen. Den kan ikke leses som en e-post og kan være skadet.
viewer-mail-broken-file = Kunne ikke hente filen ut av e-posten. Den kan være skadet.
viewer-mail-no-contents = Innholdet i denne filen er ikke i e-posten.
viewer-mail-embedded = Kan ikke hentes ut fordi det er en figur eller tabell som er innebygd i teksten.
viewer-image-broken = Kunne ikke vise bildet. Det kan være skadet.
viewer-image-too-large = Bildet er for stort, så det vises ikke.
viewer-inner-save-timed-out = Lagringen var ikke ferdig etter 10 minutter, så den ble stoppet.
viewer-inner-save-stopped = Prosessen som pakker ut filen, stoppet underveis.
viewer-video-press = { $name } (trykk for å spille av)
viewer-full-screen = Fullskjerm
viewer-full-screen-leave = Avslutt fullskjerm
viewer-video-broken = Denne videoen kan ikke spilles av. Filen er skadet, eller formatet støttes ikke.
viewer-video-no-picture = Det er ingen video i denne filen.
viewer-video-codec = Denne videoen kan ikke spilles av. { $what }-video støttes ikke.
viewer-video-codec-in-webm = Denne videoen kan ikke spilles av. { $what }-video i en webm-fil støttes ikke.
viewer-video-h264-not-here = Denne videoen kan ikke spilles av. H.264-video kan ikke spilles av på dette operativsystemet. En annen app kan kanskje åpne den.
viewer-video-h264-no-media-foundation = Denne videoen kan ikke spilles av. Denne Windows-versjonen mangler funksjonen som spiller av H.264-video (Media Foundation).
viewer-video-h264-refused = Denne videoen kan ikke spilles av. macOS kan ikke spille av H.264-videoen i filen ({ $what }).
viewer-video-timed-out = Videoen var ikke lest etter 30 sekunder, så lesingen ble stoppet.
viewer-video-reader-stopped = Prosessen som leser videoen, stoppet underveis.
viewer-video-silent = Kan ikke spille av lyden. { $why }
viewer-video-sound-codec = Ingen lyd. { $what }-lyd støttes ikke.
viewer-video-sound-unknown = Ingen lyd. Lyd i dette formatet støttes ikke.
viewer-video-sound-aac = Ingen lyd. Denne typen AAC-lyd støttes ikke.
viewer-video-sound-aac-channels = Ingen lyd. AAC-lyd med 3 eller flere kanaler støttes ikke.
viewer-video-sound-not-aac = Ingen lyd. Annen lyd enn AAC støttes ikke.
viewer-video-sound-opus = Ingen lyd. Denne Opus-lyden støttes ikke.
viewer-video-sound-opus-channels = Ingen lyd. Opus-lyd med 3 eller flere kanaler støttes ikke.
viewer-video-sound-vorbis = Ingen lyd. Denne Vorbis-lyden støttes ikke.
viewer-video-sound-in-webm = Ingen lyd. Annen lyd enn Opus og Vorbis støttes ikke.
viewer-part-whole = Gasho-serveren tillot ikke at filen ble lest fra midten
viewer-part-changed = Filen ble endret under lesingen
viewer-pdf-broken = Kunne ikke åpne filen. Den kan ikke leses som PDF og kan være skadet.
viewer-pdf-locked = Kan ikke åpnes fordi filen er beskyttet med passord.
viewer-pdf-unknown-lock = Denne PDF-en kan ikke åpnes fordi krypteringen ikke støttes.
viewer-page-not-shown = Kan ikke vise denne siden. { $why }
viewer-page-not-shown-zoomed = Kan ikke vise denne siden på dette zoomnivået. { $why }
viewer-page-timed-out = Siden var ikke tegnet etter 30 sekunder, så tegningen ble stoppet.
viewer-page-stopped = Prosessen som tegner siden, stoppet underveis.
viewer-page-drawing = Tegner siden …
viewer-page-not-shown-short = Kan ikke tegnes
viewer-page-drawing-short = Tegner …
viewer-word-broken = Kunne ikke åpne filen. Den kan ikke leses som en Word-fil og kan være skadet eller i et annet format.
viewer-word-no-text = Kunne ikke åpne filen. Ingen tekst kan leses fra den. Den kan være skadet eller inneholde bare bilder.
viewer-word-95 = Kunne ikke åpne filen. Tekst kan ikke leses fra filer laget i Word 95 på japansk og enkelte andre språk.
viewer-word-doc-note = Filen er i et gammelt Word-format, så bare tekst og tabeller vises. Originalen ser annerledes ut.
viewer-powerpoint-broken = Kunne ikke åpne filen. Den kan ikke leses som en PowerPoint-fil og kan være skadet eller i et annet format.
viewer-powerpoint-empty = Filen har ingen lysbilder.
viewer-powerpoint-ppt-note = Filen er i et gammelt PowerPoint-format, så bare teksten på lysbildene vises. Originalen ser annerledes ut.
viewer-chart-not-shown = Dette diagrammet kan ikke vises.
viewer-chart-title = Diagramtittel
viewer-chart-axis-title = Aksetittel
viewer-chart-series = Serie { $number }
viewer-chart-hundreds = Hundrer
viewer-chart-thousands = Tusener
viewer-chart-ten-thousands = Titusener
viewer-chart-hundred-thousands = Hundretusener
viewer-chart-millions = Millioner
viewer-chart-ten-millions = Timillioner
viewer-chart-hundred-millions = Hundremillioner
viewer-chart-billions = Milliarder
viewer-chart-trillions = Billioner
viewer-zoom = Zoomnivå
viewer-zoom-in = Zoom inn
viewer-zoom-out = Zoom ut
viewer-zoom-width = Tilpass bredden
viewer-zoom-width-tip = Tilpass bredden på sidene til rammen
viewer-zoom-whole = Tilpass lysbildet
viewer-zoom-whole-tip = Tilpass hele lysbildet til rammen
viewer-slide-previous = Forrige lysbilde
viewer-slide-next = Neste lysbilde
viewer-excel-locked = Kan ikke åpnes fordi filen er beskyttet, for eksempel med passord.
viewer-excel-broken = Kunne ikke åpne filen. Den er skadet eller er ikke en Excel-fil.
viewer-excel-too-wide = Kan ikke vises fordi cellene dekker et for stort område. Trykk på «Åpne i en annen app» for å åpne den i Excel eller en lignende app.
viewer-sheet-empty = Dette arket har ingen celler å vise.
viewer-sheet-not-read = Kunne ikke lese dette arket. Trykk på «Åpne i en annen app» for å se det.
viewer-sheet-timed-out = Dette arket var ikke lest etter 30 sekunder, så lesingen ble stoppet. Trykk på «Åpne i en annen app» for å se det.
viewer-table-cut = Tabellen er stor, så bare rad 1–{ $count } vises.
viewer-table-cut-in-row = Tabellen er stor, så bare rad 1–{ $count } vises, den siste bare delvis.
viewer-table-cell = Rad { $row } · { $column }

viewer-database-not-sqlite = Kunne ikke åpne filen. Den er kryptert, eller er ikke en SQLite-database.
viewer-database-broken = Kunne ikke åpne filen. Den er skadet og kan ikke leses.
viewer-database-no-tables = Denne databasen har ingen tabeller.
viewer-database-table-unread = Kunne ikke lese radene i denne tabellen.
viewer-database-wal = Denne databasen er i WAL-modus. Rader som nettopp er skrevet, vises kanskje ikke ennå.
viewer-database-rows = { $count ->
    [one] { $count } rad
   *[other] { $count } rader
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ rad
   *[other] { $count }+ rader
}
viewer-database-rows-cut = Noen rader vises ikke fordi de har store verdier.
viewer-database-rows-unread = Noen rader kunne ikke leses.
viewer-database-cell-unread = Kan ikke leses
viewer-database-cell-text = Tekst, { $size }
viewer-database-cell-binary = Binær, { $size }
