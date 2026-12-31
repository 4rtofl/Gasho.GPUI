# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Megnyitás a megjelenítőben
viewer-close = Bezárás (Esc)
viewer-open-elsewhere = Megnyitás másik alkalmazásban
viewer-open-elsewhere-tip = Mentés erre az eszközre csak olvashatóként, majd megnyitás a rendszer alapértelmezett alkalmazásában
viewer-opening = Megnyitás…
viewer-opened = A fájl át lett adva egy másik alkalmazásnak. Ha nem nyílik meg, nyissa meg közvetlenül a mentett fájlt: { $file }
viewer-not-opened = Nem sikerült megnyitni a fájlt másik alkalmazásban: { $error }
viewer-folder-not-made = Nem sikerült mappát létrehozni a mentéshez: { $error }
viewer-save = Mentés
viewer-save-tip = Mentés erre az eszközre
viewer-save-tip-busy = Egy másik fájl mentése folyik. Ha befejeződött, ez is menthető.
viewer-saving = Mentés…
viewer-kind = { $extension } fájl
viewer-kind-unknown = Fájl
viewer-loading = Betöltés…
viewer-empty = Ez a fájl üres.
viewer-offline = A munkaszerver offline, ezért a fájl nem olvasható be. Nyissa meg újra, ha a szerver csatlakozott.
viewer-too-large = Ez a fájl nagyobb 50 MB-nál, ezért a tartalma nem jelenik meg. A „Mentés” gombbal erre az eszközre mentheti.
viewer-text-too-large = Ez a fájl túl nagy, ezért a tartalma nem jelenik meg. A szöveg legfeljebb 1 MB lehet.
viewer-not-shown = Az ilyen formátumú fájlok tartalma nem jeleníthető meg.
viewer-not-shown-large = Az ilyen formátumú fájlok tartalma nem jeleníthető meg. (A szövegfájl legfeljebb 1 MB lehet.)
viewer-not-text = A tartalom nem jeleníthető meg, mert nem olvasható UTF-8 szövegként. A fájl más kódolású, vagy nem szöveg.
viewer-reader-stopped = Nem sikerült megnyitni a fájlt. A tartalmat beolvasó folyamat félúton leállt.
viewer-timed-out = Nem sikerült megnyitni a fájlt. A beolvasás 30 másodperc alatt sem fejeződött be, ezért leállt.
viewer-given-up = A fájl beolvasása leállt.

## A 3D model

viewer-model-broken = Nem sikerült megnyitni a fájlt, mert sérült.
viewer-model-empty = Nem jeleníthető meg, mert a fájlban nincs 3D-felület.
viewer-model-too-fine = Nem jeleníthető meg, mert a modell túl részletes.
viewer-model-too-complex = Nem jeleníthető meg, mert a modell túl összetett.
viewer-model-version = A glTF { $version } fájlok nem jeleníthetők meg. Csak a 2-es verzió támogatott.
viewer-model-needs = Nem jeleníthető meg, mert a fájl nem támogatott bővítményt használ: { $name }.
viewer-model-elsewhere = Nem jeleníthető meg, mert a tartalom egy része másik fájlban van.
viewer-model-size = Mélység { $depth } × szélesség { $width } × magasság { $height }
viewer-model-size-meters = Mélység { $depth } × szélesség { $width } × magasság { $height } m
viewer-model-size-tip = A fájl nem adja meg a hosszak mértékegységét, és azt sem, merre van a felfelé. A legtöbb 3D-nyomtató szoftver mm-ként olvassa őket. A modellen a felfelé mutató tengely: { $up }.
viewer-model-size-meters-tip = A hosszak méterben értendők, ahogy a glTF előírja. Egyes szoftverek átváltás nélkül, mm-ben exportálják őket.
viewer-model-triangles = Háromszögek: { $count }
viewer-model-pictures-missing = A nem olvasható textúrák egyszínű felületként jelennek meg.
viewer-model-front = Elöl
viewer-model-front-tip = Nézet elölről, a teljes modellel
viewer-model-top = Felül
viewer-model-top-tip = Nézet felülről, a teljes modellel
viewer-model-side = Oldalt
viewer-model-side-tip = Nézet jobbról, a teljes modellel
viewer-model-flat-tip = A modell lapos, erről az oldalról nem látszik

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Nincs megadva név
viewer-font-weight = Vastagság
viewer-font-weights = { $min }–{ $max } (a mintában: { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Készítő
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licenc
viewer-font-not-said = Nincs megadva
viewer-font-field = Írjon be egy mintaszöveget
viewer-font-absent = Ebből a betűtípusból hiányzik: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = latin betűk
viewer-font-digits = számjegyek
viewer-font-hiragana = hiragana
viewer-font-kanji = kandzsi
viewer-font-missing = A □ olyan karaktert jelöl, amely nincs meg ebben a betűtípusban.
viewer-font-colored = A színesen vagy képként rajzolt karakterek nem jeleníthetők meg helyesen.
viewer-font-broken = Nem sikerült megnyitni a fájlt. Sérült, vagy nem betűtípusfájl.
viewer-font-only-images = Azok a betűtípusok, amelyeknek a karakterei képek, nem jeleníthetők meg.
viewer-font-too-detailed = A betűtípus nem jeleníthető meg, mert a karakterei túl részletesek.
viewer-font-text-too-long = Ilyen hosszú szöveg nem jeleníthető meg, mert a betűtípus karakterei részletesek. Próbálkozzon rövidebb szöveggel.

viewer-book-broken = Nem sikerült megnyitni a fájlt. Sérült, vagy nem EPUB-fájl.
viewer-book-drm = Ez az e-könyv nem nyitható meg, mert a másolást megakadályozó DRM védi.
viewer-book-no-chapter = A szöveg nem jeleníthető meg, mert ennek a fejezetnek a fájlja nem olvasható.
viewer-book-empty-chapter = Ebben a fejezetben nincs megjeleníthető szöveg.
viewer-book-broken-chapter = Ennek a fejezetnek a fájlja sérült, ezért csak a beolvasható része látható.
viewer-book-long-chapter = Ez a fejezet hosszú, ezért csak az első része látható.
viewer-book-many-pictures = Néhány kép nem látható, mert ebben a fejezetben sok van, vagy túl sokáig tart a kirajzolásuk.
viewer-book-no-picture = A kép nem jeleníthető meg
viewer-book-no-picture-named = A kép nem jeleníthető meg: { $name }
viewer-book-chapter = { $number }. fejezet
viewer-book-contents = Tartalom
viewer-book-text = Szöveg
viewer-book-previous = Előző fejezet
viewer-book-next = Következő fejezet
viewer-book-smaller = Kisebb szöveg
viewer-book-larger = Nagyobb szöveg

viewer-json-search = Keresés a nevekben és értékekben
viewer-json-not-found = Nincs találat
viewer-json-previous = Előző
viewer-json-next = Következő
viewer-json-copy-path = Útvonal másolása
viewer-json-copy-value = Érték másolása
viewer-json-copied = Másolva
viewer-json-line-broken = Nem olvasható JSON-ként
viewer-json-broken = Hibás a JSON szintaxisa a(z) { $line }. sorban. A fájl szövegként jelenik meg.
viewer-json-broken-large = Hibás a JSON szintaxisa a(z) { $line }. sorban. Szövegként csak legfeljebb 1 MB-os fájl jeleníthető meg.
viewer-json-too-many = A fájlban több mint 600 000 elem van, ezért a tartalma nem jelenik meg.
viewer-json-too-large = A fájl túl nagy, ezért a tartalma nem jelenik meg. A JSON legfeljebb 10 MB lehet.
viewer-notebook-not-one = Ez nem érvényes Jupyter Notebook. A fájl szövegként jelenik meg.
viewer-notebook-not-one-large = Ez nem érvényes Jupyter Notebook. Szövegként csak legfeljebb 1 MB-os fájl jeleníthető meg.
viewer-notebook-old = Ez a Jupyter Notebook régi formátumú (nbformat 3 vagy korábbi), ezért nem jeleníthető meg cellákként. A fájl szövegként jelenik meg.
viewer-notebook-old-large = Ez a Jupyter Notebook régi formátumú (nbformat 3 vagy korábbi), ezért nem jeleníthető meg cellákként. Szövegként csak legfeljebb 1 MB-os fájl jeleníthető meg.
viewer-notebook-empty = Ebben a jegyzetfüzetben nincsenek cellák.
viewer-notebook-more-cells = { $count ->
    [one] A jegyzetfüzet nagy, ezért további { $count } cella nem jelenik meg.
   *[other] A jegyzetfüzet nagy, ezért további { $count } cella nem jelenik meg.
}
viewer-notebook-large-cell = Ez a cella túl nagy, ezért nem jelenik meg.
viewer-notebook-more-results = { $count ->
    [one] Túl sok az eredmény, ezért további { $count } nem jelenik meg.
   *[other] Túl sok az eredmény, ezért további { $count } nem jelenik meg.
}
viewer-notebook-more-lines = { $count ->
    [one] A szöveg túl hosszú, ezért további { $count } sor nem jelenik meg.
   *[other] A szöveg túl hosszú, ezért további { $count } sor nem jelenik meg.
}
viewer-notebook-html-cell = Ez a cella HTML, ezért itt nem jeleníthető meg.
viewer-notebook-html-cell-pictures = Ez a cella HTML, ezért itt csak a képei láthatók.
viewer-notebook-html-attachment = Ez a melléklet HTML, ezért itt nem jeleníthető meg.
viewer-notebook-html-attachment-pictures = Ez a melléklet HTML, ezért itt csak a képei láthatók.
viewer-notebook-html-result = Ez az eredmény HTML, ezért itt nem jeleníthető meg.
viewer-notebook-html-result-pictures = Ez az eredmény HTML, ezért itt csak a képei láthatók.
viewer-notebook-attachment-not-shown = Ez a melléklet ({ $type }) itt nem jeleníthető meg.
viewer-notebook-result-not-shown = Ez az eredmény ({ $type }) itt nem jeleníthető meg.
viewer-notebook-picture-too-large = A kép túl nagy a megjelenítéshez.
viewer-notebook-picture-not-read = Nem sikerült megjeleníteni a képet.
viewer-frames-play = Lejátszás
viewer-frames-stop = Leállítás
viewer-frame-previous = Előző képkocka
viewer-frame-next = Következő képkocka

viewer-play = Lejátszás
viewer-pause = Szüneteltetés
viewer-sound-not-played = A hang nem játszható le. { $why }
viewer-sound-broken = Ez a hang nem játszható le. A fájl sérült, vagy a formátuma nem támogatott.
viewer-sound-timed-out = A hang beolvasása 30 másodperc alatt sem fejeződött be, ezért leállt.
viewer-sound-reader-stopped = A hangot beolvasó folyamat menet közben leállt.
viewer-sound-no-device = Nem található hangkimeneti eszköz.
viewer-sound-device-busy = A hangkimeneti eszközt egy másik alkalmazás használja.
viewer-sound-device-failed = A hangkimeneti eszköz nem használható ({ $error }).
viewer-sound-no-library = Erről az eszközről hiányzik a hang lejátszásához szükséges könyvtár (libasound.so.2).
viewer-archive-facts = Fájlok: { $count } · kicsomagolva { $size }
viewer-archive-cut = Túl sok a fájl, ezért csak az 1–{ $count }. sor látható.
viewer-archive-empty = Ebben az archívumban nincsenek fájlok.
viewer-archive-password = Nem nyitható meg, mert jelszóval védett.
viewer-archive-unsupported = Nem nyitható meg, mert a tömörítési módszere nem támogatott.
viewer-archive-too-much-memory = Nem nyitható meg, mert túl sok memóriát igényelne.
viewer-archive-split = Nem nyitható meg, mert egy darabolt archívum egyik része.
viewer-archive-broken = Nem sikerült megnyitni a fájlt. Nem olvasható archívumként, lehet, hogy sérült.
viewer-archive-broken-file = Nem sikerült kicsomagolni a fájlt az archívumból. Lehet, hogy sérült.
viewer-archive-no-file = Nem nyitható meg, mert hivatkozás vagy más, saját tartalom nélküli elem.
viewer-mail-facts = Mellékletek: { $count }
viewer-mail-no-subject = (Nincs tárgy)
viewer-mail-from = Feladó
viewer-mail-to = Címzett
viewer-mail-cc = Cc
viewer-mail-date = Dátum
viewer-mail-unnamed = Melléklet { $number }{ $extension }
viewer-mail-no-body = Ebben az e-mailben nincs szöveg.
viewer-mail-only-rtf = A szöveg nem jeleníthető meg, mert a formátuma (RTF) nem támogatott.
viewer-mail-sealed = A szöveg nem jeleníthető meg, mert titkosított vagy digitálisan aláírt (S/MIME vagy PGP).
viewer-mail-cut = A szöveg hosszú, ezért csak az első 1 MB látható.
viewer-mail-broken = Nem sikerült megnyitni a fájlt. Nem olvasható e-mailként, lehet, hogy sérült.
viewer-mail-broken-file = Nem sikerült kinyerni a fájlt az e-mailből. Lehet, hogy sérült.
viewer-mail-no-contents = Ennek a fájlnak a tartalma nincs benne az e-mailben.
viewer-mail-embedded = Nem nyerhető ki, mert a szövegbe ágyazott ábra vagy táblázat.
viewer-image-broken = Nem sikerült megjeleníteni a képet. Lehet, hogy sérült.
viewer-image-too-large = A kép túl nagy, ezért nem jelenik meg.
viewer-inner-save-timed-out = A mentés 10 perc alatt sem fejeződött be, ezért leállt.
viewer-inner-save-stopped = A fájlt kicsomagoló folyamat menet közben leállt.
viewer-video-press = { $name } (nyomja meg a lejátszáshoz)
viewer-full-screen = Teljes képernyő
viewer-full-screen-leave = Kilépés a teljes képernyőből
viewer-video-broken = Ez a videó nem játszható le. A fájl sérült, vagy a formátuma nem támogatott.
viewer-video-no-picture = Ebben a fájlban nincs videó.
viewer-video-codec = Ez a videó nem játszható le. Nem támogatott videó: { $what }.
viewer-video-codec-in-webm = Ez a videó nem játszható le. A webm fájlban lévő { $what } videó nem támogatott.
viewer-video-h264-not-here = Ez a videó nem játszható le. Ezen az operációs rendszeren nem játszható le H.264 videó. Lehet, hogy egy másik alkalmazás meg tudja nyitni.
viewer-video-h264-no-media-foundation = Ez a videó nem játszható le. Ebből a Windowsból hiányzik a H.264 videót lejátszó funkció (Media Foundation).
viewer-video-h264-refused = Ez a videó nem játszható le. A macOS nem tudja lejátszani a benne lévő H.264 videót ({ $what }).
viewer-video-timed-out = A videó beolvasása 30 másodperc alatt sem fejeződött be, ezért leállt.
viewer-video-reader-stopped = A videót beolvasó folyamat menet közben leállt.
viewer-video-silent = A hang nem játszható le. { $why }
viewer-video-sound-codec = Nincs hang. Nem támogatott hang: { $what }.
viewer-video-sound-unknown = Nincs hang. Az ilyen formátumú hang nem támogatott.
viewer-video-sound-aac = Nincs hang. Az ilyen típusú AAC hang nem támogatott.
viewer-video-sound-aac-channels = Nincs hang. A 3 vagy több csatornás AAC hang nem támogatott.
viewer-video-sound-not-aac = Nincs hang. Csak az AAC hang támogatott.
viewer-video-sound-opus = Nincs hang. Ez az Opus hang nem támogatott.
viewer-video-sound-opus-channels = Nincs hang. A 3 vagy több csatornás Opus hang nem támogatott.
viewer-video-sound-vorbis = Nincs hang. Ez az Vorbis hang nem támogatott.
viewer-video-sound-in-webm = Nincs hang. Csak az Opus és a Vorbis hang támogatott.
viewer-part-whole = A Gasho-szerver nem engedte a fájlt a közepétől olvasni
viewer-part-changed = A fájl olvasás közben megváltozott
viewer-pdf-broken = Nem sikerült megnyitni a fájlt. Nem olvasható PDF-ként, lehet, hogy sérült.
viewer-pdf-locked = Nem nyitható meg, mert jelszóval védett.
viewer-pdf-unknown-lock = Ez a PDF nem nyitható meg, mert a titkosítási módja nem támogatott.
viewer-page-not-shown = Ez az oldal nem jeleníthető meg. { $why }
viewer-page-not-shown-zoomed = Ez az oldal ezen a nagyításon nem jeleníthető meg. { $why }
viewer-page-timed-out = A kirajzolás 30 másodperc alatt sem fejeződött be, ezért leállt.
viewer-page-stopped = Az oldalt kirajzoló folyamat menet közben leállt.
viewer-page-drawing = Az oldal kirajzolása…
viewer-page-not-shown-short = Nem rajzolható ki
viewer-page-drawing-short = Kirajzolás…
viewer-word-broken = Nem sikerült megnyitni a fájlt. Nem olvasható Word-fájlként, lehet, hogy sérült vagy más formátumú.
viewer-word-no-text = Nem sikerült megnyitni a fájlt. Nem olvasható ki belőle szöveg. Lehet, hogy sérült, vagy csak képeket tartalmaz.
viewer-word-95 = Nem sikerült megnyitni a fájlt. A Word 95-ben japánul és néhány más nyelven készült fájlok szövege nem olvasható.
viewer-word-doc-note = A fájl régi Word-formátumú, ezért csak a szöveg és a táblázatok láthatók. Az eredeti másképp néz ki.
viewer-powerpoint-broken = Nem sikerült megnyitni a fájlt. Nem olvasható PowerPoint-fájlként, lehet, hogy sérült vagy más formátumú.
viewer-powerpoint-empty = A fájlban nincsenek diák.
viewer-powerpoint-ppt-note = A fájl régi PowerPoint-formátumú, ezért csak a diák szövege látható. Az eredeti másképp néz ki.
viewer-chart-not-shown = Ez a diagram nem jeleníthető meg.
viewer-chart-title = Diagramcím
viewer-chart-axis-title = Tengelycím
viewer-chart-series = Adatsor { $number }
viewer-chart-hundreds = Százak
viewer-chart-thousands = Ezrek
viewer-chart-ten-thousands = Tízezrek
viewer-chart-hundred-thousands = Százezrek
viewer-chart-millions = Milliók
viewer-chart-ten-millions = Tízmilliók
viewer-chart-hundred-millions = Százmilliók
viewer-chart-billions = Milliárdok
viewer-chart-trillions = Billiók
viewer-zoom = Nagyítás mértéke
viewer-zoom-in = Nagyítás
viewer-zoom-out = Kicsinyítés
viewer-zoom-width = Szélességhez igazítás
viewer-zoom-width-tip = Az oldalak szélességének igazítása a kerethez
viewer-zoom-whole = Teljes dia
viewer-zoom-whole-tip = A teljes dia igazítása a kerethez
viewer-slide-previous = Előző dia
viewer-slide-next = Következő dia
viewer-excel-locked = Nem nyitható meg, mert a fájl védett, például jelszóval.
viewer-excel-broken = Nem sikerült megnyitni a fájlt. Sérült, vagy nem Excel-fájl.
viewer-excel-too-wide = Nem jeleníthető meg, mert a cellák túl nagy tartományt foglalnak el. A „Megnyitás másik alkalmazásban” gombbal megnyithatja Excelben vagy hasonló alkalmazásban.
viewer-sheet-empty = Ezen a munkalapon nincs megjeleníthető cella.
viewer-sheet-not-read = Nem sikerült beolvasni ezt a munkalapot. A „Megnyitás másik alkalmazásban” gombbal megnézheti.
viewer-sheet-timed-out = A munkalap beolvasása 30 másodperc alatt sem fejeződött be, ezért leállt. A „Megnyitás másik alkalmazásban” gombbal megnézheti.
viewer-table-cut = A táblázat nagy, ezért csak az 1–{ $count }. sor látható.
viewer-table-cut-in-row = A táblázat nagy, ezért csak az 1–{ $count }. sor látható, az utolsó csak részben.
viewer-table-cell = { $row }. sor · { $column }

viewer-database-not-sqlite = Nem sikerült megnyitni a fájlt. Titkosítva van, vagy nem SQLite-adatbázis.
viewer-database-broken = Nem sikerült megnyitni a fájlt. Sérült, ezért nem olvasható.
viewer-database-no-tables = Ebben az adatbázisban nincsenek táblák.
viewer-database-table-unread = Nem sikerült beolvasni a tábla sorait.
viewer-database-wal = Ez az adatbázis WAL módban van. Az imént beírt sorok még nem biztos, hogy megjelennek.
viewer-database-rows = { $count ->
    [one] { $count } sor
   *[other] { $count } sor
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ sor
   *[other] { $count }+ sor
}
viewer-database-rows-cut = Néhány sor nem látható, mert nagy értékeket tartalmaz.
viewer-database-rows-unread = Néhány sort nem sikerült beolvasni.
viewer-database-cell-unread = Nem olvasható
viewer-database-cell-text = Szöveg, { $size }
viewer-database-cell-binary = Bináris, { $size }
