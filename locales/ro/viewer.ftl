# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Deschide în vizualizator
viewer-close = Închide (Esc)
viewer-open-elsewhere = Deschide în altă aplicație
viewer-open-elsewhere-tip = Salvează pe acest dispozitiv doar pentru citire și deschide în aplicația implicită a sistemului
viewer-opening = Se deschide…
viewer-opened = Fișierul a fost trimis altei aplicații. Dacă nu se deschide, deschideți direct fișierul salvat: { $file }
viewer-not-opened = Nu s-a putut deschide fișierul în altă aplicație: { $error }
viewer-folder-not-made = Nu s-a putut crea un folder pentru salvare: { $error }
viewer-save = Salvează
viewer-save-tip = Salvează pe acest dispozitiv
viewer-save-tip-busy = Se salvează alt fișier. Îl puteți salva pe acesta după ce se termină.
viewer-saving = Se salvează…
viewer-kind = Fișier { $extension }
viewer-kind-unknown = Fișier
viewer-loading = Se încarcă…
viewer-empty = Acest fișier este gol.
viewer-offline = Serverul de lucru este offline, deci fișierul nu poate fi citit. Deschideți-l din nou după ce serverul se conectează.
viewer-too-large = Acest fișier depășește 50 MB, deci conținutul nu este afișat. Apăsați „Salvează” pentru a-l salva pe acest dispozitiv.
viewer-text-too-large = Acest fișier este prea mare, deci conținutul nu este afișat. Textele pot avea cel mult 1 MB.
viewer-not-shown = Conținutul fișierelor în acest format nu poate fi afișat.
viewer-not-shown-large = Conținutul fișierelor în acest format nu poate fi afișat. (Fișierele text pot avea cel mult 1 MB.)
viewer-not-text = Conținutul nu poate fi afișat, pentru că nu poate fi citit ca text UTF-8. Fișierul are altă codificare sau nu este text.
viewer-reader-stopped = Nu s-a putut deschide fișierul. Procesul care citește conținutul s-a oprit pe parcurs.
viewer-timed-out = Nu s-a putut deschide fișierul. Conținutul nu a fost citit nici după 30 de secunde, așa că citirea a fost oprită.
viewer-given-up = Citirea fișierului a fost oprită.

## A 3D model

viewer-model-broken = Nu s-a putut deschide fișierul, pentru că este deteriorat.
viewer-model-empty = Nu se poate afișa, pentru că fișierul nu conține suprafețe 3D.
viewer-model-too-fine = Nu se poate afișa, pentru că modelul este prea detaliat.
viewer-model-too-complex = Nu se poate afișa, pentru că modelul este prea complex.
viewer-model-version = Fișierele glTF { $version } nu pot fi afișate. Este acceptată doar versiunea 2.
viewer-model-needs = Nu se poate afișa, pentru că fișierul folosește { $name }, care nu este acceptat.
viewer-model-elsewhere = Nu se poate afișa, pentru că o parte din conținut se află în alt fișier.
viewer-model-size = Adâncime { $depth } × lățime { $width } × înălțime { $height }
viewer-model-size-meters = Adâncime { $depth } × lățime { $width } × înălțime { $height } m
viewer-model-size-tip = Fișierul nu precizează unitatea lungimilor și nici care parte este în sus. Majoritatea programelor de imprimare 3D le citesc în mm. Modelul este afișat cu { $up } în sus.
viewer-model-size-meters-tip = Lungimile sunt citite în metri, așa cum prevede glTF. Unele programe le exportă în mm fără să le convertească.
viewer-model-triangles = Triunghiuri: { $count }
viewer-model-pictures-missing = Texturile care nu pot fi citite sunt afișate în culori simple.
viewer-model-front = Față
viewer-model-front-tip = Vedere din față, cu tot modelul vizibil
viewer-model-top = Sus
viewer-model-top-tip = Vedere de sus, cu tot modelul vizibil
viewer-model-side = Lateral
viewer-model-side-tip = Vedere din dreapta, cu tot modelul vizibil
viewer-model-flat-tip = Modelul este plat și nu se vede din această parte

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Nume nespecificat
viewer-font-weight = Grosime
viewer-font-weights = { $min }–{ $max } (afișat cu { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Creat de
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licență
viewer-font-not-said = Nespecificat
viewer-font-field = Scrieți un text de probă
viewer-font-absent = Nu există în acest font: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = litere latine
viewer-font-digits = cifre
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ marchează un caracter care lipsește din acest font.
viewer-font-colored = Caracterele desenate în culori sau ca imagini nu pot fi afișate corect.
viewer-font-broken = Nu s-a putut deschide fișierul. Este deteriorat sau nu este un fișier de font.
viewer-font-only-images = Fonturile ale căror caractere sunt imagini nu pot fi afișate.
viewer-font-too-detailed = Fontul nu poate fi afișat, pentru că are caractere prea detaliate.
viewer-font-text-too-long = Un text atât de lung nu poate fi afișat, pentru că fontul are caractere detaliate. Încercați un text mai scurt.

viewer-book-broken = Nu s-a putut deschide fișierul. Este deteriorat sau nu este un fișier EPUB.
viewer-book-drm = Această carte electronică nu se poate deschide, pentru că este protejată prin DRM, care împiedică copierea.
viewer-book-no-chapter = Textul nu poate fi afișat, pentru că fișierul acestui capitol nu poate fi citit.
viewer-book-empty-chapter = Acest capitol nu are text de afișat.
viewer-book-broken-chapter = Fișierul acestui capitol este deteriorat, așa că este afișată doar partea care a putut fi citită.
viewer-book-long-chapter = Acest capitol este lung, așa că este afișată doar prima parte.
viewer-book-many-pictures = Unele imagini nu sunt afișate, pentru că acest capitol are multe sau desenarea lor durează prea mult.
viewer-book-no-picture = Imaginea nu poate fi afișată
viewer-book-no-picture-named = Imaginea nu poate fi afișată: { $name }
viewer-book-chapter = Capitolul { $number }
viewer-book-contents = Cuprins
viewer-book-text = Text
viewer-book-previous = Capitolul anterior
viewer-book-next = Capitolul următor
viewer-book-smaller = Micșorează textul
viewer-book-larger = Mărește textul

viewer-json-search = Caută în nume și valori
viewer-json-not-found = Nu s-a găsit
viewer-json-previous = Anterior
viewer-json-next = Următor
viewer-json-copy-path = Copiază calea
viewer-json-copy-value = Copiază valoarea
viewer-json-copied = Copiat
viewer-json-line-broken = Nu poate fi citit ca JSON
viewer-json-broken = Sintaxa JSON e greșită la linia { $line }. Fișierul este afișat ca text.
viewer-json-broken-large = Sintaxa JSON e greșită la linia { $line }. Doar fișierele de până la 1 MB pot fi afișate ca text.
viewer-json-too-many = Fișierul are peste 600.000 de elemente, așa că nu i se afișează conținutul.
viewer-json-too-large = Fișierul este prea mare, așa că nu i se afișează conținutul. Un JSON poate avea cel mult 10 MB.
viewer-diagram-name = Diagramă Mermaid
viewer-diagram-reading = Se desenează diagrama…
viewer-diagram-scale = Zoom
viewer-diagram-fit = Încadrează
viewer-diagram-fit-tip = Revine la dimensiunea la care încape întreaga diagramă
viewer-diagram-large = Mărește
viewer-diagram-large-tip = Afișează în toată fereastra
viewer-diagram-save = Salvează ca imagine
viewer-diagram-save-tip = Salvează diagrama pe acest dispozitiv ca imagine PNG
viewer-diagram-saved = Salvat: { $file }
viewer-diagram-not-saved = Nu s-a putut salva: { $error }
viewer-diagram-no-picture = Nu s-a putut face o imagine din ea
viewer-diagram-no-dialog = Nu s-a putut deschide dialogul de salvare: { $error }
viewer-diagram-not-painted = Nu s-a putut desena diagrama.
viewer-diagram-too-large = Diagrama este prea mare pentru a fi desenată. Este afișată ca text.
viewer-diagram-too-long = Desenarea diagramei a durat prea mult, așa că a fost oprită. Diagrama este afișată ca text.
viewer-diagram-failed = Nu s-a putut desena diagrama. Este afișată ca text.
viewer-mermaid-no-kind = Diagrama nu poate fi desenată, pentru că nu începe cu tipul ei, de exemplu flowchart. Este afișată ca text.
viewer-mermaid-other-kind = Se pot desena doar organigrame și diagrame de secvență. Această diagramă ({ $kind }) este afișată ca text.
viewer-mermaid-not-yet = Diagrama nu poate fi desenată, pentru că folosește o sintaxă care nu este încă acceptată. Este afișată ca text.
viewer-mermaid-broken = Sintaxa Mermaid e greșită. Diagrama este afișată ca text.
viewer-mermaid-broken-at = Sintaxa Mermaid e greșită la linia { $line }. Diagrama este afișată ca text.
viewer-mermaid-too-large = Fișierul este prea mare, așa că nu i se afișează conținutul. O diagramă Mermaid poate avea cel mult 1 MB.
viewer-notebook-not-one = Acesta nu este un Jupyter Notebook valid. Fișierul este afișat ca text.
viewer-notebook-not-one-large = Acesta nu este un Jupyter Notebook valid. Doar fișierele de până la 1 MB pot fi afișate ca text.
viewer-notebook-old = Acest Jupyter Notebook este într-un format vechi (nbformat 3 sau anterior), deci nu poate fi afișat pe celule. Fișierul este afișat ca text.
viewer-notebook-old-large = Acest Jupyter Notebook este într-un format vechi (nbformat 3 sau anterior), deci nu poate fi afișat pe celule. Doar fișierele de până la 1 MB pot fi afișate ca text.
viewer-notebook-empty = Acest notebook nu are celule.
viewer-notebook-more-cells = { $count ->
    [one] Notebookul este mare, așa că încă { $count } celulă nu este afișată.
    [few] Notebookul este mare, așa că încă { $count } celule nu sunt afișate.
   *[other] Notebookul este mare, așa că încă { $count } de celule nu sunt afișate.
}
viewer-notebook-large-cell = Această celulă este prea mare, deci nu este afișată.
viewer-notebook-more-results = { $count ->
    [one] Sunt prea multe rezultate, așa că încă { $count } rezultat nu este afișat.
    [few] Sunt prea multe rezultate, așa că încă { $count } rezultate nu sunt afișate.
   *[other] Sunt prea multe rezultate, așa că încă { $count } de rezultate nu sunt afișate.
}
viewer-notebook-more-lines = { $count ->
    [one] Textul este prea lung, așa că încă { $count } linie nu este afișată.
    [few] Textul este prea lung, așa că încă { $count } linii nu sunt afișate.
   *[other] Textul este prea lung, așa că încă { $count } de linii nu sunt afișate.
}
viewer-notebook-html-cell = Această celulă este HTML, deci conținutul nu poate fi afișat aici.
viewer-notebook-html-cell-pictures = Această celulă este HTML, așa că aici sunt afișate doar imaginile.
viewer-notebook-html-attachment = Acest atașament este HTML, deci conținutul nu poate fi afișat aici.
viewer-notebook-html-attachment-pictures = Acest atașament este HTML, așa că aici sunt afișate doar imaginile.
viewer-notebook-html-result = Acest rezultat este HTML, deci conținutul nu poate fi afișat aici.
viewer-notebook-html-result-pictures = Acest rezultat este HTML, așa că aici sunt afișate doar imaginile.
viewer-notebook-attachment-not-shown = Acest atașament ({ $type }) nu poate fi afișat aici.
viewer-notebook-result-not-shown = Acest rezultat ({ $type }) nu poate fi afișat aici.
viewer-notebook-picture-too-large = Imaginea este prea mare pentru a fi afișată.
viewer-notebook-picture-not-read = Nu s-a putut afișa imaginea.
viewer-frames-play = Redă
viewer-frames-stop = Oprește
viewer-frame-previous = Cadrul anterior
viewer-frame-next = Cadrul următor

viewer-play = Redă
viewer-pause = Pune pe pauză
viewer-sound-not-played = Sunetul nu poate fi redat. { $why }
viewer-sound-broken = Acest sunet nu poate fi redat. Fișierul este deteriorat sau formatul nu este acceptat.
viewer-sound-timed-out = Sunetul nu a fost citit nici după 30 de secunde, așa că citirea a fost oprită.
viewer-sound-reader-stopped = Procesul care citește sunetul s-a oprit la jumătate.
viewer-sound-no-device = Nu s-a găsit niciun dispozitiv de ieșire audio.
viewer-sound-device-busy = Altă aplicație folosește dispozitivul de ieșire audio.
viewer-sound-device-failed = Dispozitivul de ieșire audio nu a putut fi folosit ({ $error }).
viewer-sound-no-library = Pe acest dispozitiv lipsește biblioteca pentru redarea sunetului (libasound.so.2).
viewer-archive-facts = Fișiere: { $count } · { $size } după dezarhivare
viewer-archive-cut = Sunt prea multe fișiere, așa că sunt afișate doar rândurile 1–{ $count }.
viewer-archive-empty = Această arhivă nu conține fișiere.
viewer-archive-password = Nu se poate deschide, pentru că este protejat cu parolă.
viewer-archive-unsupported = Nu se poate deschide, pentru că este comprimat cu o metodă neacceptată.
viewer-archive-too-much-memory = Nu se poate deschide, pentru că ar folosi prea multă memorie.
viewer-archive-split = Nu se poate deschide, pentru că este doar o parte dintr-o arhivă împărțită.
viewer-archive-broken = Nu s-a putut deschide fișierul. Nu poate fi citit ca arhivă și poate fi deteriorat.
viewer-archive-broken-file = Fișierul nu a putut fi extras din arhivă. Poate fi deteriorat.
viewer-archive-no-file = Nu se poate deschide, pentru că este un link sau altceva fără conținut propriu.
viewer-mail-facts = Atașamente: { $count }
viewer-mail-no-subject = (Fără subiect)
viewer-mail-from = De la
viewer-mail-to = Către
viewer-mail-cc = Cc
viewer-mail-date = Data
viewer-mail-unnamed = Atașament { $number }{ $extension }
viewer-mail-no-body = Acest e-mail nu conține text.
viewer-mail-only-rtf = Textul nu poate fi afișat, pentru că este într-un format neacceptat (RTF).
viewer-mail-sealed = Textul nu poate fi afișat, pentru că este criptat sau semnat digital (S/MIME sau PGP).
viewer-mail-cut = Textul este lung, așa că este afișat doar primul 1 MB.
viewer-mail-broken = Nu s-a putut deschide fișierul. Nu poate fi citit ca e-mail și poate fi deteriorat.
viewer-mail-broken-file = Fișierul nu a putut fi extras din e-mail. Poate fi deteriorat.
viewer-mail-no-contents = Conținutul acestui fișier nu este în e-mail.
viewer-mail-embedded = Nu se poate extrage, pentru că este o figură sau un tabel încorporat în text.
viewer-image-broken = Imaginea nu a putut fi afișată. Poate fi deteriorată.
viewer-image-too-large = Imaginea este prea mare, așa că nu este afișată.
viewer-inner-save-timed-out = Salvarea nu s-a terminat nici după 10 minute, așa că a fost oprită.
viewer-inner-save-stopped = Procesul care extrage fișierul s-a oprit pe parcurs.
viewer-video-press = { $name } (apăsați pentru redare)
viewer-full-screen = Ecran complet
viewer-full-screen-leave = Ieși din ecranul complet
viewer-video-broken = Acest videoclip nu poate fi redat. Fișierul este deteriorat sau formatul nu este acceptat.
viewer-video-no-picture = Acest fișier nu conține imagini video.
viewer-video-codec = Acest videoclip nu poate fi redat. Formatul video { $what } nu este acceptat.
viewer-video-codec-in-webm = Acest videoclip nu poate fi redat. Formatul video { $what } într-un fișier webm nu este acceptat.
viewer-video-h264-not-here = Acest videoclip nu poate fi redat. Pe acest sistem de operare nu se poate reda video H.264. Este posibil ca altă aplicație să îl poată deschide.
viewer-video-h264-no-media-foundation = Acest videoclip nu poate fi redat. Acestui Windows îi lipsește funcția care redă video H.264 (Media Foundation).
viewer-video-h264-refused = Acest videoclip nu poate fi redat. macOS nu poate reda imaginile video H.264 din fișier ({ $what }).
viewer-video-timed-out = Videoclipul nu a fost citit nici după 30 de secunde, așa că citirea a fost oprită.
viewer-video-reader-stopped = Procesul care citește videoclipul s-a oprit la jumătate.
viewer-video-silent = Sunetul nu poate fi redat. { $why }
viewer-video-sound-codec = Fără sunet. Sunetul { $what } nu este acceptat.
viewer-video-sound-unknown = Fără sunet. Sunetul în acest format nu este acceptat.
viewer-video-sound-aac = Fără sunet. Acest tip de sunet AAC nu este acceptat.
viewer-video-sound-aac-channels = Fără sunet. Sunetul AAC cu 3 sau mai multe canale nu este acceptat.
viewer-video-sound-not-aac = Fără sunet. Este acceptat doar sunetul AAC.
viewer-video-sound-opus = Fără sunet. Acest sunet Opus nu este acceptat.
viewer-video-sound-opus-channels = Fără sunet. Sunetul Opus cu 3 sau mai multe canale nu este acceptat.
viewer-video-sound-vorbis = Fără sunet. Acest sunet Vorbis nu este acceptat.
viewer-video-sound-in-webm = Fără sunet. Este acceptat doar sunetul Opus și Vorbis.
viewer-part-whole = Serverul Gasho nu a permis citirea fișierului de la mijloc
viewer-part-changed = Fișierul s-a schimbat în timpul citirii
viewer-pdf-broken = Nu s-a putut deschide fișierul. Nu poate fi citit ca PDF și poate fi deteriorat.
viewer-pdf-locked = Nu se poate deschide, pentru că este protejat cu parolă.
viewer-pdf-unknown-lock = Acest PDF nu se poate deschide, pentru că modul lui de criptare nu este acceptat.
viewer-page-not-shown = Această pagină nu poate fi afișată. { $why }
viewer-page-not-shown-zoomed = Această pagină nu poate fi afișată la acest nivel de zoom. { $why }
viewer-page-timed-out = Pagina nu a fost desenată nici după 30 de secunde, așa că desenarea a fost oprită.
viewer-page-stopped = Procesul care desenează pagina s-a oprit pe parcurs.
viewer-page-drawing = Se desenează pagina…
viewer-page-not-shown-short = Nu se poate desena
viewer-page-drawing-short = Se desenează…
viewer-word-broken = Nu s-a putut deschide fișierul. Nu poate fi citit ca fișier Word și poate fi deteriorat sau în alt format.
viewer-word-no-text = Nu s-a putut deschide fișierul. Nu se poate citi niciun text din el. Poate fi deteriorat sau poate conține doar imagini.
viewer-word-95 = Nu s-a putut deschide fișierul. Nu se poate citi textul fișierelor create în Word 95 în japoneză și în alte câteva limbi.
viewer-word-doc-note = Fișierul este într-un format Word vechi, așa că sunt afișate doar textul și tabelele. Originalul arată altfel.
viewer-powerpoint-broken = Nu s-a putut deschide fișierul. Nu poate fi citit ca fișier PowerPoint și poate fi deteriorat sau în alt format.
viewer-powerpoint-empty = Fișierul nu are niciun diapozitiv.
viewer-powerpoint-ppt-note = Fișierul este într-un format PowerPoint vechi, așa că este afișat doar textul diapozitivelor. Originalul arată altfel.
viewer-chart-not-shown = Acest grafic nu poate fi afișat.
viewer-chart-title = Titlu diagramă
viewer-chart-axis-title = Titlu axă
viewer-chart-series = Serie { $number }
viewer-chart-hundreds = Sute
viewer-chart-thousands = Mii
viewer-chart-ten-thousands = Zeci de mii
viewer-chart-hundred-thousands = Sute de mii
viewer-chart-millions = Milioane
viewer-chart-ten-millions = Zeci de milioane
viewer-chart-hundred-millions = Sute de milioane
viewer-chart-billions = Miliarde
viewer-chart-trillions = Trilioane
viewer-zoom = Nivel de zoom
viewer-zoom-in = Mărește
viewer-zoom-out = Micșorează
viewer-zoom-width = Potrivește pe lățime
viewer-zoom-width-tip = Potrivește lățimea paginilor la cea a cadrului
viewer-zoom-whole = Potrivește diapozitivul
viewer-zoom-whole-tip = Potrivește întregul diapozitiv în cadru
viewer-slide-previous = Diapozitivul anterior
viewer-slide-next = Diapozitivul următor
viewer-excel-locked = Nu se poate deschide, pentru că este protejat, de exemplu cu parolă.
viewer-excel-broken = Nu s-a putut deschide fișierul. Este deteriorat sau nu este un fișier Excel.
viewer-excel-too-wide = Nu se poate afișa, pentru că celulele ocupă un interval prea mare. Apăsați „Deschide în altă aplicație” pentru a-l deschide în Excel sau într-o aplicație similară.
viewer-sheet-empty = Această foaie nu are celule de afișat.
viewer-sheet-not-read = Această foaie nu a putut fi citită. Apăsați „Deschide în altă aplicație” pentru a o vedea.
viewer-sheet-timed-out = Această foaie nu a fost citită nici după 30 de secunde, așa că citirea a fost oprită. Apăsați „Deschide în altă aplicație” pentru a o vedea.
viewer-table-cut = Tabelul este mare, așa că sunt afișate doar rândurile 1–{ $count }.
viewer-table-cut-in-row = Tabelul este mare, așa că sunt afișate doar rândurile 1–{ $count }, ultimul parțial.
viewer-table-cell = Rândul { $row } · { $column }

viewer-database-not-sqlite = Fișierul nu a putut fi deschis. Este criptat sau nu este o bază de date SQLite.
viewer-database-broken = Fișierul nu a putut fi deschis. Este deteriorat și nu poate fi citit.
viewer-database-no-tables = Această bază de date nu are tabele.
viewer-database-table-unread = Rândurile acestui tabel nu au putut fi citite.
viewer-database-wal = Această bază de date este în modul WAL. Rândurile abia scrise pot să nu apară încă.
viewer-database-rows = { $count ->
    [one] { $count } rând
    [few] { $count } rânduri
   *[other] { $count } de rânduri
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ rând
    [few] { $count }+ rânduri
   *[other] { $count }+ de rânduri
}
viewer-database-rows-cut = Unele rânduri nu sunt afișate, deoarece au valori mari.
viewer-database-rows-unread = Unele rânduri nu au putut fi citite.
viewer-database-cell-unread = Nu se poate citi
viewer-database-cell-text = Text, { $size }
viewer-database-cell-binary = Binar, { $size }
