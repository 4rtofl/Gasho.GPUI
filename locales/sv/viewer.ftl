# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Öppna i visaren
viewer-close = Stäng (Esc)
viewer-open-elsewhere = Öppna i en annan app
viewer-open-elsewhere-tip = Spara den skrivskyddad på den här enheten och öppna den i operativsystemets standardapp
viewer-opening = Öppnar…
viewer-opened = Filen har skickats till en annan app. Om den inte öppnas kan du öppna den sparade filen själv: { $file }
viewer-not-opened = Kunde inte öppna filen i en annan app: { $error }
viewer-folder-not-made = Kunde inte skapa en mapp att spara i: { $error }
viewer-save = Spara
viewer-save-tip = Spara på den här enheten
viewer-save-tip-busy = En annan fil sparas. Du kan spara den här när det är klart.
viewer-saving = Sparar…
viewer-kind = { $extension }-fil
viewer-kind-unknown = Fil
viewer-loading = Laddar…
viewer-empty = Filen är tom.
viewer-offline = Arbetsservern är offline, så filen kan inte läsas. Öppna den igen när servern är ansluten.
viewer-too-large = Filen är större än 50 MB, så innehållet visas inte. Tryck på ”Spara” för att spara den på den här enheten.
viewer-text-too-large = Filen är för stor, så innehållet visas inte. Text får vara högst 1 MB.
viewer-not-shown = Det går inte att visa innehållet i filer i det här formatet.
viewer-not-shown-large = Det går inte att visa innehållet i filer i det här formatet. (Textfiler får vara högst 1 MB.)
viewer-not-text = Det går inte att visa innehållet eftersom det inte kan läsas som UTF-8-text. Filen har en annan teckenkodning eller är inte text.
viewer-reader-stopped = Kunde inte öppna filen. Processen som läser innehållet stannade i förtid.
viewer-timed-out = Kunde inte öppna filen. Innehållet var inte läst efter 30 sekunder, så läsningen avbröts.
viewer-given-up = Läsningen av filen avbröts.

## A 3D model

viewer-model-broken = Kunde inte öppna filen eftersom den är skadad.
viewer-model-empty = Kan inte visas eftersom filen inte innehåller några 3D-ytor.
viewer-model-too-fine = Kan inte visas eftersom modellen är för detaljerad.
viewer-model-too-complex = Kan inte visas eftersom modellen är för komplex.
viewer-model-version = Kan inte visa glTF { $version }-filer. Endast version 2 stöds.
viewer-model-needs = Kan inte visas eftersom filen använder { $name }, som inte stöds.
viewer-model-elsewhere = Kan inte visas eftersom en del av innehållet finns i en annan fil.
viewer-model-size = Djup { $depth } × bredd { $width } × höjd { $height }
viewer-model-size-meters = Djup { $depth } × bredd { $width } × höjd { $height } m
viewer-model-size-tip = Filen anger varken längdernas enhet eller vad som är uppåt. De flesta 3D-utskriftsprogram läser dem som mm. Modellen visas med { $up } uppåt.
viewer-model-size-meters-tip = Längder läses som meter, enligt glTF. Vissa program exporterar dem i mm utan att räkna om.
viewer-model-triangles = Trianglar: { $count }
viewer-model-pictures-missing = Texturer som inte kan läsas visas som enfärgade ytor.
viewer-model-front = Framifrån
viewer-model-front-tip = Visa framifrån med hela modellen synlig
viewer-model-top = Uppifrån
viewer-model-top-tip = Visa uppifrån med hela modellen synlig
viewer-model-side = Från sidan
viewer-model-side-tip = Visa från höger med hela modellen synlig
viewer-model-flat-tip = Modellen är platt och syns inte från det här hållet

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Inget namn angivet
viewer-font-weight = Vikt
viewer-font-weights = { $min }–{ $max } (visas med { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Skapat av
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licens
viewer-font-not-said = Inte angivet
viewer-font-field = Skriv en exempeltext
viewer-font-absent = Finns inte i typsnittet: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = latinska bokstäver
viewer-font-digits = siffror
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ står för ett tecken som typsnittet saknar.
viewer-font-colored = Tecken som är ritade i färg eller som bilder kan inte visas korrekt.
viewer-font-broken = Kunde inte öppna filen. Den är skadad eller är inte en typsnittsfil.
viewer-font-only-images = Kan inte visa typsnitt vars tecken är bilder.
viewer-font-too-detailed = Kan inte visa typsnittet eftersom dess tecken är för detaljerade.
viewer-font-text-too-long = Kan inte visa en så lång text eftersom typsnittets tecken är detaljerade. Prova en kortare text.

viewer-book-broken = Kunde inte öppna filen. Den är skadad eller är inte en EPUB-fil.
viewer-book-drm = E-boken kan inte öppnas eftersom den är skyddad med DRM, som förhindrar kopiering.
viewer-book-no-chapter = Kan inte visa texten eftersom kapitlets fil inte går att läsa.
viewer-book-empty-chapter = Det finns ingen text att visa i det här kapitlet.
viewer-book-broken-chapter = Kapitlets fil är skadad, så bara den del som gick att läsa visas.
viewer-book-long-chapter = Kapitlet är långt, så bara den första delen visas.
viewer-book-many-pictures = Vissa bilder visas inte eftersom kapitlet har många eller för att de tar för lång tid att rita.
viewer-book-no-picture = Bilden kan inte visas
viewer-book-no-picture-named = Bilden kan inte visas: { $name }
viewer-book-chapter = Kapitel { $number }
viewer-book-contents = Innehåll
viewer-book-text = Text
viewer-book-previous = Föregående kapitel
viewer-book-next = Nästa kapitel
viewer-book-smaller = Gör texten mindre
viewer-book-larger = Gör texten större

viewer-json-search = Sök bland namn och värden
viewer-json-not-found = Hittades inte
viewer-json-previous = Föregående
viewer-json-next = Nästa
viewer-json-copy-path = Kopiera sökväg
viewer-json-copy-value = Kopiera värde
viewer-json-copied = Kopierat
viewer-json-line-broken = Kan inte läsas som JSON
viewer-json-broken = JSON-syntaxen är fel på rad { $line }. Filen visas som text.
viewer-json-broken-large = JSON-syntaxen är fel på rad { $line }. Endast filer på upp till 1 MB kan visas som text.
viewer-json-too-many = Filen har fler än 600 000 objekt, så innehållet visas inte.
viewer-json-too-large = Filen är för stor, så innehållet visas inte. JSON får vara högst 10 MB.
viewer-notebook-not-one = Det här är inte en giltig Jupyter Notebook. Filen visas som text.
viewer-notebook-not-one-large = Det här är inte en giltig Jupyter Notebook. Endast filer på upp till 1 MB kan visas som text.
viewer-notebook-old = Den här Jupyter Notebook-filen är i ett gammalt format (nbformat 3 eller äldre), så den kan inte visas som celler. Filen visas som text.
viewer-notebook-old-large = Den här Jupyter Notebook-filen är i ett gammalt format (nbformat 3 eller äldre), så den kan inte visas som celler. Endast filer på upp till 1 MB kan visas som text.
viewer-notebook-empty = Den här anteckningsboken har inga celler.
viewer-notebook-more-cells = { $count ->
    [one] Anteckningsboken är stor, så { $count } cell till visas inte.
   *[other] Anteckningsboken är stor, så { $count } celler till visas inte.
}
viewer-notebook-large-cell = Den här cellen är för stor, så den visas inte.
viewer-notebook-more-results = { $count ->
    [one] Det finns för många resultat, så { $count } till visas inte.
   *[other] Det finns för många resultat, så { $count } till visas inte.
}
viewer-notebook-more-lines = { $count ->
    [one] Texten är för lång, så { $count } rad till visas inte.
   *[other] Texten är för lång, så { $count } rader till visas inte.
}
viewer-notebook-html-cell = Den här cellen är HTML och kan inte visas här.
viewer-notebook-html-cell-pictures = Den här cellen är HTML, så bara bilderna visas här.
viewer-notebook-html-attachment = Den här bilagan är HTML och kan inte visas här.
viewer-notebook-html-attachment-pictures = Den här bilagan är HTML, så bara bilderna visas här.
viewer-notebook-html-result = Det här resultatet är HTML och kan inte visas här.
viewer-notebook-html-result-pictures = Det här resultatet är HTML, så bara bilderna visas här.
viewer-notebook-attachment-not-shown = Den här bilagan ({ $type }) kan inte visas här.
viewer-notebook-result-not-shown = Det här resultatet ({ $type }) kan inte visas här.
viewer-notebook-picture-too-large = Bilden är för stor för att visas.
viewer-notebook-picture-not-read = Kunde inte visa bilden.
viewer-frames-play = Spela upp
viewer-frames-stop = Stoppa
viewer-frame-previous = Föregående bildruta
viewer-frame-next = Nästa bildruta

viewer-play = Spela upp
viewer-pause = Pausa
viewer-sound-not-played = Det går inte att spela upp ljudet. { $why }
viewer-sound-broken = Det går inte att spela upp det här ljudet. Filen är skadad, eller så stöds inte formatet.
viewer-sound-timed-out = Ljudet var inte läst efter 30 sekunder, så läsningen avbröts.
viewer-sound-reader-stopped = Processen som läser ljudet stannade halvvägs.
viewer-sound-no-device = Ingen ljudenhet hittades.
viewer-sound-device-busy = En annan app använder ljudenheten.
viewer-sound-device-failed = Kunde inte använda ljudenheten ({ $error }).
viewer-sound-no-library = Den här enheten saknar biblioteket för att spela upp ljud (libasound.so.2).
viewer-archive-facts = Filer: { $count } · { $size } uppackat
viewer-archive-cut = Det är för många filer, så bara rad 1–{ $count } visas.
viewer-archive-empty = Det finns inga filer i arkivet.
viewer-archive-password = Kan inte öppnas eftersom filen är lösenordsskyddad.
viewer-archive-unsupported = Kan inte öppnas eftersom filen är komprimerad med en metod som inte stöds.
viewer-archive-too-much-memory = Kan inte öppnas eftersom det skulle kräva för mycket minne.
viewer-archive-split = Kan inte öppnas eftersom filen är en del av ett delat arkiv.
viewer-archive-broken = Kunde inte öppna filen. Den kan inte läsas som ett arkiv och kan vara skadad.
viewer-archive-broken-file = Kunde inte packa upp filen ur arkivet. Den kan vara skadad.
viewer-archive-no-file = Kan inte öppnas eftersom det är en länk eller något annat utan eget innehåll.
viewer-mail-facts = Bilagor: { $count }
viewer-mail-no-subject = (Inget ämne)
viewer-mail-from = Från
viewer-mail-to = Till
viewer-mail-cc = Cc
viewer-mail-date = Datum
viewer-mail-unnamed = Bilaga { $number }{ $extension }
viewer-mail-no-body = Det finns ingen text i det här mejlet.
viewer-mail-only-rtf = Det går inte att visa texten eftersom den är i ett format som inte stöds (RTF).
viewer-mail-sealed = Det går inte att visa texten eftersom den är krypterad eller digitalt signerad (S/MIME eller PGP).
viewer-mail-cut = Texten är lång, så bara den första 1 MB visas.
viewer-mail-broken = Kunde inte öppna filen. Den kan inte läsas som ett mejl och kan vara skadad.
viewer-mail-broken-file = Kunde inte hämta ut filen ur mejlet. Den kan vara skadad.
viewer-mail-no-contents = Filens innehåll finns inte i mejlet.
viewer-mail-embedded = Kan inte hämtas ut eftersom det är en figur eller tabell som är inbäddad i texten.
viewer-image-broken = Kunde inte visa bilden. Den kan vara skadad.
viewer-image-too-large = Bilden är för stor, så den visas inte.
viewer-inner-save-timed-out = Filen var inte sparad efter 10 minuter, så det avbröts.
viewer-inner-save-stopped = Processen som packar upp filen stannade halvvägs.
viewer-video-press = { $name } (tryck för att spela upp)
viewer-full-screen = Helskärm
viewer-full-screen-leave = Avsluta helskärm
viewer-video-broken = Det går inte att spela upp den här videon. Filen är skadad, eller så stöds inte formatet.
viewer-video-no-picture = Det finns ingen video i filen.
viewer-video-codec = Det går inte att spela upp den här videon. { $what }-video stöds inte.
viewer-video-codec-in-webm = Det går inte att spela upp den här videon. { $what }-video i en webm-fil stöds inte.
viewer-video-h264-not-here = Det går inte att spela upp den här videon. H.264-video kan inte spelas upp i det här operativsystemet. En annan app kan kanske öppna den.
viewer-video-h264-no-media-foundation = Det går inte att spela upp den här videon. Den här Windows-versionen saknar funktionen som spelar upp H.264-video (Media Foundation).
viewer-video-h264-refused = Det går inte att spela upp den här videon. macOS kan inte spela upp filens H.264-video ({ $what }).
viewer-video-timed-out = Videon var inte läst efter 30 sekunder, så läsningen avbröts.
viewer-video-reader-stopped = Processen som läser videon stannade halvvägs.
viewer-video-silent = Det går inte att spela upp ljudet. { $why }
viewer-video-sound-codec = Inget ljud. { $what }-ljud stöds inte.
viewer-video-sound-unknown = Inget ljud. Ljud i det här formatet stöds inte.
viewer-video-sound-aac = Inget ljud. Den här typen av AAC-ljud stöds inte.
viewer-video-sound-aac-channels = Inget ljud. AAC-ljud med 3 eller fler kanaler stöds inte.
viewer-video-sound-not-aac = Inget ljud. Annat ljud än AAC stöds inte.
viewer-video-sound-opus = Inget ljud. Det här Opus-ljudet stöds inte.
viewer-video-sound-opus-channels = Inget ljud. Opus-ljud med 3 eller fler kanaler stöds inte.
viewer-video-sound-vorbis = Inget ljud. Det här Vorbis-ljudet stöds inte.
viewer-video-sound-in-webm = Inget ljud. Annat ljud än Opus och Vorbis stöds inte.
viewer-part-whole = Gasho-servern tillät inte att filen lästes från mitten
viewer-part-changed = Filen ändrades medan den lästes
viewer-pdf-broken = Kunde inte öppna filen. Den kan inte läsas som PDF och kan vara skadad.
viewer-pdf-locked = Kan inte öppnas eftersom filen är lösenordsskyddad.
viewer-pdf-unknown-lock = Den här PDF-filen kan inte öppnas eftersom dess kryptering inte stöds.
viewer-page-not-shown = Det går inte att visa den här sidan. { $why }
viewer-page-not-shown-zoomed = Det går inte att visa den här sidan i den här zoomnivån. { $why }
viewer-page-timed-out = Sidan var inte ritad efter 30 sekunder, så ritningen avbröts.
viewer-page-stopped = Processen som ritar sidan stannade halvvägs.
viewer-page-drawing = Ritar sidan…
viewer-page-not-shown-short = Kan inte ritas
viewer-page-drawing-short = Ritar…
viewer-word-broken = Kunde inte öppna filen. Den kan inte läsas som en Word-fil och kan vara skadad eller i ett annat format.
viewer-word-no-text = Kunde inte öppna filen. Ingen text kan läsas från den. Den kan vara skadad eller bara innehålla bilder.
viewer-word-95 = Kunde inte öppna filen. Text kan inte läsas från filer som gjorts i Word 95 på japanska och vissa andra språk.
viewer-word-doc-note = Filen är i ett gammalt Word-format, så bara text och tabeller visas. Originalet ser annorlunda ut.
viewer-powerpoint-broken = Kunde inte öppna filen. Den kan inte läsas som en PowerPoint-fil och kan vara skadad eller i ett annat format.
viewer-powerpoint-empty = Filen har inga bilder.
viewer-powerpoint-ppt-note = Filen är i ett gammalt PowerPoint-format, så bara texten på bilderna visas. Originalet ser annorlunda ut.
viewer-chart-not-shown = Det här diagrammet kan inte visas.
viewer-chart-title = Diagramrubrik
viewer-chart-axis-title = Axelrubrik
viewer-chart-series = Serie { $number }
viewer-chart-hundreds = Hundratal
viewer-chart-thousands = Tusental
viewer-chart-ten-thousands = Tiotusental
viewer-chart-hundred-thousands = Hundratusental
viewer-chart-millions = Miljoner
viewer-chart-ten-millions = Tiotals miljoner
viewer-chart-hundred-millions = Hundratals miljoner
viewer-chart-billions = Miljarder
viewer-chart-trillions = Biljoner
viewer-zoom = Zoomnivå
viewer-zoom-in = Zooma in
viewer-zoom-out = Zooma ut
viewer-zoom-width = Anpassa till bredd
viewer-zoom-width-tip = Anpassa sidornas bredd till ramen
viewer-zoom-whole = Anpassa bilden
viewer-zoom-whole-tip = Anpassa hela bilden till ramen
viewer-slide-previous = Föregående bild
viewer-slide-next = Nästa bild
viewer-excel-locked = Kan inte öppnas eftersom filen är skyddad, till exempel med lösenord.
viewer-excel-broken = Kunde inte öppna filen. Den är skadad eller är inte en Excel-fil.
viewer-excel-too-wide = Kan inte visas eftersom cellerna täcker ett för stort område. Tryck på ”Öppna i en annan app” för att öppna den i Excel eller en liknande app.
viewer-sheet-empty = Det finns inga celler att visa på det här bladet.
viewer-sheet-not-read = Kunde inte läsa det här bladet. Tryck på ”Öppna i en annan app” för att se det.
viewer-sheet-timed-out = Bladet var inte läst efter 30 sekunder, så läsningen avbröts. Tryck på ”Öppna i en annan app” för att se det.
viewer-table-cut = Tabellen är stor, så bara rad 1–{ $count } visas.
viewer-table-cut-in-row = Tabellen är stor, så bara rad 1–{ $count } visas, den sista bara delvis.
viewer-table-cell = Rad { $row } · { $column }

viewer-database-not-sqlite = Det gick inte att öppna filen. Den är krypterad eller är inte en SQLite-databas.
viewer-database-broken = Det gick inte att öppna filen. Den är skadad och kan inte läsas.
viewer-database-no-tables = Den här databasen har inga tabeller.
viewer-database-table-unread = Det gick inte att läsa raderna i den här tabellen.
viewer-database-wal = Den här databasen är i WAL-läge. Nyss skrivna rader kanske inte visas än.
viewer-database-rows = { $count ->
    [one] { $count } rad
   *[other] { $count } rader
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ rad
   *[other] { $count }+ rader
}
viewer-database-rows-cut = Vissa rader visas inte eftersom de har stora värden.
viewer-database-rows-unread = Vissa rader kunde inte läsas.
viewer-database-cell-unread = Kan inte läsas
viewer-database-cell-text = Text, { $size }
viewer-database-cell-binary = Binär, { $size }
