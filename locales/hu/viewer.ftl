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
viewer-zoom = Nagyítás mértéke
viewer-zoom-in = Nagyítás
viewer-zoom-out = Kicsinyítés
viewer-zoom-width = Szélességhez igazítás
viewer-zoom-width-tip = Az oldalak szélességének igazítása a kerethez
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
