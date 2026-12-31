# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Åbn i fremviser
viewer-close = Luk (Esc)
viewer-open-elsewhere = Åbn i en anden app
viewer-open-elsewhere-tip = Gem den på denne enhed som skrivebeskyttet, og åbn den i styresystemets standardapp
viewer-opening = Åbner…
viewer-opened = Filen er sendt til en anden app. Hvis den ikke åbnes, kan du selv åbne den gemte fil: { $file }
viewer-not-opened = Kunne ikke åbne filen i en anden app: { $error }
viewer-folder-not-made = Kunne ikke oprette en mappe at gemme i: { $error }
viewer-save = Gem
viewer-save-tip = Gem på denne enhed
viewer-save-tip-busy = En anden fil er ved at blive gemt. Du kan gemme denne, når det er færdigt.
viewer-saving = Gemmer…
viewer-kind = { $extension }-fil
viewer-kind-unknown = Fil
viewer-loading = Indlæser…
viewer-empty = Filen er tom.
viewer-offline = Arbejdsserveren er offline, så filen kan ikke læses. Åbn den igen, når serveren er forbundet.
viewer-too-large = Filen er større end 50 MB, så indholdet vises ikke. Tryk på “Gem” for at gemme den på denne enhed.
viewer-text-too-large = Filen er for stor, så indholdet vises ikke. Tekst kan højst fylde 1 MB.
viewer-not-shown = Kan ikke vise indholdet af filer i dette format.
viewer-not-shown-large = Kan ikke vise indholdet af filer i dette format. (Tekstfiler kan højst fylde 1 MB.)
viewer-not-text = Kan ikke vise indholdet, fordi det ikke kan læses som UTF-8-tekst. Filen har en anden tegnkodning eller er ikke tekst.
viewer-reader-stopped = Kunne ikke åbne filen. Processen, der læser indholdet, stoppede undervejs.
viewer-timed-out = Kunne ikke åbne filen. Indholdet var ikke læst efter 30 sekunder, så læsningen blev stoppet.
viewer-given-up = Læsningen af filen blev stoppet.

## A 3D model

viewer-model-broken = Kunne ikke åbne filen, fordi den er beskadiget.
viewer-model-empty = Kan ikke vises, fordi filen ikke indeholder 3D-flader.
viewer-model-too-fine = Kan ikke vises, fordi modellen er for detaljeret.
viewer-model-too-complex = Kan ikke vises, fordi modellen er for kompleks.
viewer-model-version = Kan ikke vise glTF { $version }-filer. Kun version 2 understøttes.
viewer-model-needs = Kan ikke vises, fordi filen bruger { $name }, som ikke understøttes.
viewer-model-elsewhere = Kan ikke vises, fordi en del af indholdet ligger i en anden fil.
viewer-model-size = Dybde { $depth } × bredde { $width } × højde { $height }
viewer-model-size-meters = Dybde { $depth } × bredde { $width } × højde { $height } m
viewer-model-size-tip = Filen angiver hverken længdernes enhed, eller hvad der er op. De fleste 3D-printprogrammer læser dem som mm. Modellen vises med { $up } opad.
viewer-model-size-meters-tip = Længder læses som meter, som glTF foreskriver. Nogle programmer eksporterer dem i mm uden at omregne.
viewer-model-triangles = Trekanter: { $count }
viewer-model-pictures-missing = Teksturer, der ikke kan læses, vises som ensfarvede flader.
viewer-model-front = Forfra
viewer-model-front-tip = Se forfra med hele modellen synlig
viewer-model-top = Oppefra
viewer-model-top-tip = Se oppefra med hele modellen synlig
viewer-model-side = Fra siden
viewer-model-side-tip = Se fra højre med hele modellen synlig
viewer-model-flat-tip = Modellen er flad og kan ikke ses fra denne side

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Intet navn angivet
viewer-font-weight = Vægt
viewer-font-weights = { $min }–{ $max } (vist med { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Lavet af
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licens
viewer-font-not-said = Ikke angivet
viewer-font-field = Skriv en prøvetekst
viewer-font-absent = Findes ikke i denne skrifttype: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = latinske bogstaver
viewer-font-digits = tal
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ står for et tegn, som skrifttypen ikke har.
viewer-font-colored = Tegn, der er tegnet i farver eller som billeder, kan ikke vises korrekt.
viewer-font-broken = Kunne ikke åbne filen. Den er beskadiget eller er ikke en skrifttypefil.
viewer-font-only-images = Kan ikke vise skrifttyper, hvis tegn er billeder.
viewer-font-too-detailed = Kan ikke vise skrifttypen, fordi dens tegn er for detaljerede.
viewer-font-text-too-long = Kan ikke vise så lang en tekst, fordi skrifttypens tegn er detaljerede. Prøv en kortere tekst.

viewer-book-broken = Kunne ikke åbne filen. Den er beskadiget eller er ikke en EPUB-fil.
viewer-book-drm = E-bogen kan ikke åbnes, fordi den er beskyttet med DRM, som forhindrer kopiering.
viewer-book-no-chapter = Kan ikke vise teksten, fordi kapitlets fil ikke kan læses.
viewer-book-empty-chapter = Dette kapitel har ingen tekst at vise.
viewer-book-broken-chapter = Kapitlets fil er beskadiget, så kun den del, der kunne læses, vises.
viewer-book-long-chapter = Kapitlet er langt, så kun den første del vises.
viewer-book-many-pictures = Nogle billeder vises ikke, fordi kapitlet har mange, eller fordi de tager for lang tid at tegne.
viewer-book-no-picture = Billedet kan ikke vises
viewer-book-no-picture-named = Billedet kan ikke vises: { $name }
viewer-book-chapter = Kapitel { $number }
viewer-book-contents = Indhold
viewer-book-text = Tekst
viewer-book-previous = Forrige kapitel
viewer-book-next = Næste kapitel
viewer-book-smaller = Gør teksten mindre
viewer-book-larger = Gør teksten større

viewer-json-search = Søg i navne og værdier
viewer-json-not-found = Ikke fundet
viewer-json-previous = Forrige
viewer-json-next = Næste
viewer-json-copy-path = Kopiér sti
viewer-json-copy-value = Kopiér værdi
viewer-json-copied = Kopieret
viewer-json-line-broken = Kan ikke læses som JSON
viewer-json-broken = JSON-syntaksen er forkert på linje { $line }. Filen vises som tekst.
viewer-json-broken-large = JSON-syntaksen er forkert på linje { $line }. Kun filer på op til 1 MB kan vises som tekst.
viewer-json-too-many = Filen har mere end 600.000 elementer, så indholdet vises ikke.
viewer-json-too-large = Filen er for stor, så indholdet vises ikke. JSON må højst fylde 10 MB.
viewer-notebook-not-one = Dette er ikke en gyldig Jupyter Notebook. Filen vises som tekst.
viewer-notebook-not-one-large = Dette er ikke en gyldig Jupyter Notebook. Kun filer på op til 1 MB kan vises som tekst.
viewer-notebook-old = Denne Jupyter Notebook er i et gammelt format (nbformat 3 eller ældre), så den kan ikke vises som celler. Filen vises som tekst.
viewer-notebook-old-large = Denne Jupyter Notebook er i et gammelt format (nbformat 3 eller ældre), så den kan ikke vises som celler. Kun filer på op til 1 MB kan vises som tekst.
viewer-notebook-empty = Denne notebook har ingen celler.
viewer-notebook-more-cells = { $count ->
    [one] Notebooken er stor, så { $count } celle mere vises ikke.
   *[other] Notebooken er stor, så { $count } celler mere vises ikke.
}
viewer-notebook-large-cell = Denne celle er for stor, så den vises ikke.
viewer-notebook-more-results = { $count ->
    [one] Der er for mange resultater, så { $count } resultat mere vises ikke.
   *[other] Der er for mange resultater, så { $count } resultater mere vises ikke.
}
viewer-notebook-more-lines = { $count ->
    [one] Teksten er for lang, så { $count } linje mere vises ikke.
   *[other] Teksten er for lang, så { $count } linjer mere vises ikke.
}
viewer-notebook-html-cell = Denne celle er HTML og kan ikke vises her.
viewer-notebook-html-cell-pictures = Denne celle er HTML, så kun billederne vises her.
viewer-notebook-html-attachment = Denne vedhæftede fil er HTML og kan ikke vises her.
viewer-notebook-html-attachment-pictures = Denne vedhæftede fil er HTML, så kun billederne vises her.
viewer-notebook-html-result = Dette resultat er HTML og kan ikke vises her.
viewer-notebook-html-result-pictures = Dette resultat er HTML, så kun billederne vises her.
viewer-notebook-attachment-not-shown = Denne vedhæftede fil ({ $type }) kan ikke vises her.
viewer-notebook-result-not-shown = Dette resultat ({ $type }) kan ikke vises her.
viewer-notebook-picture-too-large = Billedet er for stort til at blive vist.
viewer-notebook-picture-not-read = Kunne ikke vise billedet.
viewer-frames-play = Afspil
viewer-frames-stop = Stop
viewer-frame-previous = Forrige billede
viewer-frame-next = Næste billede

viewer-play = Afspil
viewer-pause = Pause
viewer-sound-not-played = Kan ikke afspille lyden. { $why }
viewer-sound-broken = Lyden kan ikke afspilles. Filen er beskadiget, eller formatet understøttes ikke.
viewer-sound-timed-out = Lyden var ikke læst efter 30 sekunder, så læsningen blev stoppet.
viewer-sound-reader-stopped = Processen, der læser lyden, stoppede undervejs.
viewer-sound-no-device = Der blev ikke fundet nogen lydenhed.
viewer-sound-device-busy = En anden app bruger lydenheden.
viewer-sound-device-failed = Kunne ikke bruge lydenheden ({ $error }).
viewer-sound-no-library = Denne enhed mangler biblioteket til at afspille lyd (libasound.so.2).
viewer-archive-facts = Filer: { $count } · { $size } udpakket
viewer-archive-cut = Der er for mange filer, så kun række 1–{ $count } vises.
viewer-archive-empty = Der er ingen filer i arkivet.
viewer-archive-password = Kan ikke åbnes, fordi filen er beskyttet med en adgangskode.
viewer-archive-unsupported = Kan ikke åbnes, fordi filen er komprimeret med en metode, der ikke understøttes.
viewer-archive-too-much-memory = Kan ikke åbnes, fordi det ville bruge for meget hukommelse.
viewer-archive-split = Kan ikke åbnes, fordi filen er en del af et opdelt arkiv.
viewer-archive-broken = Kunne ikke åbne filen. Den kan ikke læses som et arkiv og er måske beskadiget.
viewer-archive-broken-file = Kunne ikke pakke filen ud af arkivet. Den er måske beskadiget.
viewer-archive-no-file = Kan ikke åbnes, fordi det er et link eller noget andet uden eget indhold.
viewer-mail-facts = Vedhæftede filer: { $count }
viewer-mail-no-subject = (Intet emne)
viewer-mail-from = Fra
viewer-mail-to = Til
viewer-mail-cc = Cc
viewer-mail-date = Dato
viewer-mail-unnamed = Vedhæftet fil { $number }{ $extension }
viewer-mail-no-body = Der er ingen tekst i denne mail.
viewer-mail-only-rtf = Kan ikke vise teksten, fordi den er i et format, der ikke understøttes (RTF).
viewer-mail-sealed = Kan ikke vise teksten, fordi den er krypteret eller digitalt signeret (S/MIME eller PGP).
viewer-mail-cut = Teksten er lang, så kun den første 1 MB vises.
viewer-mail-broken = Kunne ikke åbne filen. Den kan ikke læses som en mail og er måske beskadiget.
viewer-mail-broken-file = Kunne ikke hente filen ud af mailen. Den er måske beskadiget.
viewer-mail-no-contents = Filens indhold er ikke i mailen.
viewer-mail-embedded = Kan ikke hentes ud, fordi det er en figur eller tabel, der er indlejret i teksten.
viewer-image-broken = Kunne ikke vise billedet. Det er måske beskadiget.
viewer-image-too-large = Billedet er for stort, så det vises ikke.
viewer-inner-save-timed-out = Filen var ikke gemt efter 10 minutter, så det blev stoppet.
viewer-inner-save-stopped = Processen, der pakker filen ud, stoppede undervejs.
viewer-video-press = { $name } (tryk for at afspille)
viewer-full-screen = Fuld skærm
viewer-full-screen-leave = Afslut fuld skærm
viewer-video-broken = Videoen kan ikke afspilles. Filen er beskadiget, eller formatet understøttes ikke.
viewer-video-no-picture = Der er ingen video i filen.
viewer-video-codec = Videoen kan ikke afspilles. { $what }-video understøttes ikke.
viewer-video-codec-in-webm = Videoen kan ikke afspilles. { $what }-video i en webm-fil understøttes ikke.
viewer-video-h264-not-here = Videoen kan ikke afspilles. H.264-video kan ikke afspilles på dette OS. En anden app kan måske åbne den.
viewer-video-h264-no-media-foundation = Videoen kan ikke afspilles. Denne Windows mangler funktionen, der afspiller H.264-video (Media Foundation).
viewer-video-h264-refused = Videoen kan ikke afspilles. macOS kan ikke afspille dens H.264-video ({ $what }).
viewer-video-timed-out = Videoen var ikke læst efter 30 sekunder, så læsningen blev stoppet.
viewer-video-reader-stopped = Processen, der læser videoen, stoppede undervejs.
viewer-video-silent = Kan ikke afspille lyden. { $why }
viewer-video-sound-codec = Der er ingen lyd. { $what }-lyd understøttes ikke.
viewer-video-sound-unknown = Der er ingen lyd. Lyd i dette format understøttes ikke.
viewer-video-sound-aac = Der er ingen lyd. Denne type AAC-lyd understøttes ikke.
viewer-video-sound-aac-channels = Der er ingen lyd. AAC-lyd med 3 eller flere kanaler understøttes ikke.
viewer-video-sound-not-aac = Der er ingen lyd. Anden lyd end AAC understøttes ikke.
viewer-video-sound-opus = Der er ingen lyd. Denne Opus-lyd understøttes ikke.
viewer-video-sound-opus-channels = Der er ingen lyd. Opus-lyd med 3 eller flere kanaler understøttes ikke.
viewer-video-sound-vorbis = Der er ingen lyd. Denne Vorbis-lyd understøttes ikke.
viewer-video-sound-in-webm = Der er ingen lyd. Anden lyd end Opus og Vorbis understøttes ikke.
viewer-part-whole = Gasho-serveren tillod ikke at læse filen fra midten
viewer-part-changed = Filen blev ændret under læsningen
viewer-pdf-broken = Kunne ikke åbne filen. Den kan ikke læses som PDF og er måske beskadiget.
viewer-pdf-locked = Kan ikke åbnes, fordi filen er beskyttet med en adgangskode.
viewer-pdf-unknown-lock = Denne PDF kan ikke åbnes, fordi dens kryptering ikke understøttes.
viewer-page-not-shown = Kan ikke vise denne side. { $why }
viewer-page-not-shown-zoomed = Kan ikke vise denne side ved dette zoomniveau. { $why }
viewer-page-timed-out = Siden var ikke tegnet efter 30 sekunder, så det blev stoppet.
viewer-page-stopped = Processen, der tegner siden, stoppede undervejs.
viewer-page-drawing = Tegner siden…
viewer-page-not-shown-short = Kan ikke tegnes
viewer-page-drawing-short = Tegner…
viewer-word-broken = Kunne ikke åbne filen. Den kan ikke læses som en Word-fil og er måske beskadiget eller i et andet format.
viewer-word-no-text = Kunne ikke åbne filen. Der kan ikke læses nogen tekst i den. Den er måske beskadiget eller indeholder kun billeder.
viewer-word-95 = Kunne ikke åbne filen. Teksten kan ikke læses i filer, der er lavet i Word 95 på japansk og visse andre sprog.
viewer-word-doc-note = Filen er i et gammelt Word-format, så kun tekst og tabeller vises. Originalen ser anderledes ud.
viewer-powerpoint-broken = Kunne ikke åbne filen. Den kan ikke læses som en PowerPoint-fil og er måske beskadiget eller i et andet format.
viewer-powerpoint-empty = Filen har ingen slides.
viewer-powerpoint-ppt-note = Filen er i et gammelt PowerPoint-format, så kun teksten på slidene vises. Originalen ser anderledes ud.
viewer-chart-not-shown = Diagrammet kan ikke vises.
viewer-chart-title = Diagramtitel
viewer-chart-axis-title = Aksetitel
viewer-chart-series = Serie { $number }
viewer-chart-hundreds = Hundreder
viewer-chart-thousands = Tusinder
viewer-chart-ten-thousands = Titusinder
viewer-chart-hundred-thousands = Hundredtusinder
viewer-chart-millions = Millioner
viewer-chart-ten-millions = Timillioner
viewer-chart-hundred-millions = Hundredmillioner
viewer-chart-billions = Milliarder
viewer-chart-trillions = Billioner
viewer-zoom = Zoomniveau
viewer-zoom-in = Zoom ind
viewer-zoom-out = Zoom ud
viewer-zoom-width = Tilpas bredde
viewer-zoom-width-tip = Tilpas sidernes bredde til rammen
viewer-zoom-whole = Tilpas slide
viewer-zoom-whole-tip = Tilpas hele sliden til rammen
viewer-slide-previous = Forrige slide
viewer-slide-next = Næste slide
viewer-excel-locked = Kan ikke åbnes, fordi filen er beskyttet, f.eks. med en adgangskode.
viewer-excel-broken = Kunne ikke åbne filen. Den er beskadiget eller er ikke en Excel-fil.
viewer-excel-too-wide = Kan ikke vises, fordi cellerne dækker et for stort område. Tryk på “Åbn i en anden app” for at åbne den i Excel eller en lignende app.
viewer-sheet-empty = Dette ark har ingen celler at vise.
viewer-sheet-not-read = Kunne ikke læse dette ark. Tryk på “Åbn i en anden app” for at se det.
viewer-sheet-timed-out = Dette ark var ikke læst efter 30 sekunder, så læsningen blev stoppet. Tryk på “Åbn i en anden app” for at se det.
viewer-table-cut = Tabellen er stor, så kun række 1–{ $count } vises.
viewer-table-cut-in-row = Tabellen er stor, så kun række 1–{ $count } vises, den sidste kun delvist.
viewer-table-cell = Række { $row } · { $column }

viewer-database-not-sqlite = Filen kunne ikke åbnes. Den er krypteret eller er ikke en SQLite-database.
viewer-database-broken = Filen kunne ikke åbnes. Den er beskadiget og kan derfor ikke læses.
viewer-database-no-tables = Denne database har ingen tabeller.
viewer-database-table-unread = Rækkerne i denne tabel kunne ikke læses.
viewer-database-wal = Denne database er i WAL-tilstand. Nyligt skrevne rækker vises måske ikke endnu.
viewer-database-rows = { $count ->
    [one] { $count } række
   *[other] { $count } rækker
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ række
   *[other] { $count }+ rækker
}
viewer-database-rows-cut = Nogle rækker vises ikke, fordi de har store værdier.
viewer-database-rows-unread = Nogle rækker kunne ikke læses.
viewer-database-cell-unread = Kan ikke læses
viewer-database-cell-text = Tekst, { $size }
viewer-database-cell-binary = Binær, { $size }
