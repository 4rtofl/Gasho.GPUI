# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Otevřít v prohlížeči souborů
viewer-close = Zavřít (Esc)
viewer-open-elsewhere = Otevřít v jiné aplikaci
viewer-open-elsewhere-tip = Uložit do tohoto zařízení jen pro čtení a otevřít ve výchozí aplikaci systému
viewer-opening = Otevírá se…
viewer-opened = Soubor byl předán jiné aplikaci. Pokud se neotevře, otevřete uložený soubor sami: { $file }
viewer-not-opened = Soubor se nepodařilo otevřít v jiné aplikaci: { $error }
viewer-folder-not-made = Nepodařilo se vytvořit složku pro uložení: { $error }
viewer-save = Uložit
viewer-save-tip = Uložit do tohoto zařízení
viewer-save-tip-busy = Ukládá se jiný soubor. Tento půjde uložit, až se to dokončí.
viewer-saving = Ukládá se…
viewer-kind = Soubor { $extension }
viewer-kind-unknown = Soubor
viewer-loading = Načítá se…
viewer-empty = Soubor je prázdný.
viewer-offline = Pracovní server je offline, takže soubor nelze přečíst. Otevřete ho znovu, až se server připojí.
viewer-too-large = Soubor je větší než 50 MB, takže se jeho obsah nezobrazuje. Tlačítkem „Uložit“ ho uložíte do tohoto zařízení.
viewer-text-too-large = Soubor je příliš velký, takže se jeho obsah nezobrazuje. Text může mít nejvýše 1 MB.
viewer-not-shown = Obsah souborů v tomto formátu nelze zobrazit.
viewer-not-shown-large = Obsah souborů v tomto formátu nelze zobrazit. (Textové soubory mohou mít nejvýše 1 MB.)
viewer-not-text = Obsah nelze zobrazit, protože ho nelze přečíst jako text v UTF-8. Soubor má jiné kódování, nebo to není text.
viewer-reader-stopped = Soubor se nepodařilo otevřít. Proces, který čte jeho obsah, se předčasně zastavil.
viewer-timed-out = Soubor se nepodařilo otevřít. Obsah se nenačetl ani za 30 s, takže čtení bylo zastaveno.
viewer-given-up = Čtení souboru bylo zastaveno.

## A 3D model

viewer-model-broken = Soubor se nepodařilo otevřít, protože je poškozený.
viewer-model-empty = Nelze zobrazit, protože soubor neobsahuje žádné 3D plochy.
viewer-model-too-fine = Nelze zobrazit, protože model je příliš podrobný.
viewer-model-too-complex = Nelze zobrazit, protože model je příliš složitý.
viewer-model-version = Soubory glTF { $version } nelze zobrazit. Podporována je jen verze 2.
viewer-model-needs = Nelze zobrazit, protože soubor používá nepodporované rozšíření { $name }.
viewer-model-elsewhere = Nelze zobrazit, protože část obsahu je v jiném souboru.
viewer-model-size = Hloubka { $depth } × šířka { $width } × výška { $height }
viewer-model-size-meters = Hloubka { $depth } × šířka { $width } × výška { $height } m
viewer-model-size-tip = Soubor neuvádí jednotku délek ani to, kde je nahoře. Většina programů pro 3D tisk je čte jako mm. Model je zobrazen osou { $up } nahoru.
viewer-model-size-meters-tip = Délky se čtou v metrech, jak určuje glTF. Některé programy je exportují v mm bez převodu.
viewer-model-triangles = Trojúhelníky: { $count }
viewer-model-pictures-missing = Textury, které nelze přečíst, se zobrazují jako jednolité barvy.
viewer-model-front = Zepředu
viewer-model-front-tip = Pohled zepředu s celým modelem v záběru
viewer-model-top = Shora
viewer-model-top-tip = Pohled shora s celým modelem v záběru
viewer-model-side = Z boku
viewer-model-side-tip = Pohled zprava s celým modelem v záběru
viewer-model-flat-tip = Model je plochý a z této strany není vidět

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Název neuveden
viewer-font-weight = Tloušťka
viewer-font-weights = { $min }–{ $max } (ukázka: { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Autor
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licence
viewer-font-not-said = Neuvedeno
viewer-font-field = Zadejte text ukázky
viewer-font-absent = V tomto písmu chybí: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = latinka
viewer-font-digits = číslice
viewer-font-hiragana = hiragana
viewer-font-kanji = kandži
viewer-font-missing = □ označuje znak, který v tomto písmu není.
viewer-font-colored = Znaky kreslené barevně nebo jako obrázky nelze zobrazit správně.
viewer-font-broken = Soubor se nepodařilo otevřít. Je poškozený, nebo to není soubor písma.
viewer-font-only-images = Písma, jejichž znaky jsou obrázky, nelze zobrazit.
viewer-font-too-detailed = Toto písmo nelze zobrazit, protože tvary jeho znaků jsou příliš podrobné.
viewer-font-text-too-long = Takto dlouhý text nelze zobrazit, protože tvary znaků písma jsou podrobné. Zkuste kratší text.

viewer-book-broken = Soubor se nepodařilo otevřít. Je poškozený, nebo to není soubor EPUB.
viewer-book-drm = Tuto e-knihu nelze otevřít, protože je chráněna pomocí DRM, které brání kopírování.
viewer-book-no-chapter = Text nelze zobrazit, protože soubor této kapitoly nelze přečíst.
viewer-book-empty-chapter = V této kapitole není žádný text k zobrazení.
viewer-book-broken-chapter = Soubor této kapitoly je poškozený, proto se zobrazuje jen část, kterou se podařilo přečíst.
viewer-book-long-chapter = Tato kapitola je dlouhá, proto se zobrazuje jen její první část.
viewer-book-many-pictures = Některé obrázky se nezobrazují, protože jich je v této kapitole mnoho nebo jejich vykreslení trvá příliš dlouho.
viewer-book-no-picture = Obrázek nelze zobrazit
viewer-book-no-picture-named = Obrázek nelze zobrazit: { $name }
viewer-book-chapter = Kapitola { $number }
viewer-book-contents = Obsah
viewer-book-text = Text
viewer-book-previous = Předchozí kapitola
viewer-book-next = Další kapitola
viewer-book-smaller = Zmenšit text
viewer-book-larger = Zvětšit text

viewer-json-search = Hledat v názvech a hodnotách
viewer-json-not-found = Nenalezeno
viewer-json-previous = Předchozí
viewer-json-next = Další
viewer-json-copy-path = Kopírovat cestu
viewer-json-copy-value = Kopírovat hodnotu
viewer-json-copied = Zkopírováno
viewer-json-line-broken = Nelze přečíst jako JSON
viewer-json-broken = Chyba syntaxe JSON na řádku { $line }. Soubor se zobrazuje jako text.
viewer-json-broken-large = Chyba syntaxe JSON na řádku { $line }. Jako text lze zobrazit jen soubory do 1 MB.
viewer-json-too-many = Soubor má více než 600 000 položek, proto se jeho obsah nezobrazuje.
viewer-json-too-large = Soubor je příliš velký, proto se jeho obsah nezobrazuje. JSON může mít nejvýše 10 MB.
viewer-frames-play = Přehrát
viewer-frames-stop = Zastavit
viewer-frame-previous = Předchozí snímek
viewer-frame-next = Další snímek

viewer-play = Přehrát
viewer-pause = Pozastavit
viewer-sound-not-played = Zvuk nelze přehrát. { $why }
viewer-sound-broken = Tento zvuk nelze přehrát. Soubor je poškozený, nebo jeho formát není podporován.
viewer-sound-timed-out = Zvuk se nenačetl ani za 30 s, takže čtení bylo zastaveno.
viewer-sound-reader-stopped = Proces, který čte zvuk, se v průběhu zastavil.
viewer-sound-no-device = Nebylo nalezeno žádné zvukové výstupní zařízení.
viewer-sound-device-busy = Zvukové výstupní zařízení používá jiná aplikace.
viewer-sound-device-failed = Zvukové výstupní zařízení nelze použít ({ $error }).
viewer-sound-no-library = V tomto zařízení chybí knihovna pro přehrávání zvuku (libasound.so.2).
viewer-archive-facts = Soubory: { $count } · po rozbalení { $size }
viewer-archive-cut = Souborů je příliš mnoho, proto se zobrazují jen řádky 1–{ $count }.
viewer-archive-empty = V archivu nejsou žádné soubory.
viewer-archive-password = Nelze otevřít, protože je chráněn heslem.
viewer-archive-unsupported = Nelze otevřít, protože je komprimován nepodporovanou metodou.
viewer-archive-too-much-memory = Nelze otevřít, protože by to zabralo příliš mnoho paměti.
viewer-archive-split = Nelze otevřít, protože je to jen část rozděleného archivu.
viewer-archive-broken = Soubor se nepodařilo otevřít. Nelze ho přečíst jako archiv, možná je poškozený.
viewer-archive-broken-file = Soubor se nepodařilo rozbalit z archivu. Možná je poškozený.
viewer-archive-no-file = Nelze otevřít, protože je to odkaz nebo něco jiného bez vlastního obsahu.
viewer-mail-facts = Přílohy: { $count }
viewer-mail-no-subject = (Bez předmětu)
viewer-mail-from = Od
viewer-mail-to = Komu
viewer-mail-cc = Cc
viewer-mail-date = Datum
viewer-mail-unnamed = Příloha { $number }{ $extension }
viewer-mail-no-body = V tomto e-mailu není žádný text.
viewer-mail-only-rtf = Text nelze zobrazit, protože je v nepodporovaném formátu (RTF).
viewer-mail-sealed = Text nelze zobrazit, protože je zašifrovaný nebo digitálně podepsaný (S/MIME nebo PGP).
viewer-mail-cut = Text je dlouhý, proto se zobrazuje jen první 1 MB.
viewer-mail-broken = Soubor se nepodařilo otevřít. Nelze ho přečíst jako e-mail, možná je poškozený.
viewer-mail-broken-file = Soubor se nepodařilo z e-mailu získat. Možná je poškozený.
viewer-mail-no-contents = Obsah tohoto souboru v e-mailu není.
viewer-mail-embedded = Nelze získat, protože je to obrázek nebo tabulka vložená v textu.
viewer-image-broken = Obrázek se nepodařilo zobrazit. Možná je poškozený.
viewer-image-too-large = Obrázek je příliš velký, proto se nezobrazuje.
viewer-inner-save-timed-out = Ukládání neskončilo ani za 10 minut, takže bylo zastaveno.
viewer-inner-save-stopped = Proces, který soubor rozbaluje, se v průběhu zastavil.
viewer-pdf-broken = Soubor se nepodařilo otevřít. Nelze ho přečíst jako PDF, možná je poškozený.
viewer-pdf-locked = Nelze otevřít, protože je chráněn heslem.
viewer-pdf-unknown-lock = Toto PDF nelze otevřít, protože způsob jeho šifrování není podporován.
viewer-page-not-shown = Tuto stránku nelze zobrazit. { $why }
viewer-page-not-shown-zoomed = Tuto stránku nelze při tomto přiblížení zobrazit. { $why }
viewer-page-timed-out = Vykreslování neskončilo ani za 30 sekund, takže bylo zastaveno.
viewer-page-stopped = Proces, který stránku vykresluje, se v průběhu zastavil.
viewer-page-drawing = Vykresluje se stránka…
viewer-page-not-shown-short = Nelze vykreslit
viewer-page-drawing-short = Vykresluje se…
viewer-word-broken = Soubor se nepodařilo otevřít. Nelze ho přečíst jako soubor Wordu, možná je poškozený nebo v jiném formátu.
viewer-word-no-text = Soubor se nepodařilo otevřít. Nelze z něj přečíst žádný text. Možná je poškozený nebo obsahuje jen obrázky.
viewer-word-95 = Soubor se nepodařilo otevřít. Ze souborů vytvořených ve Wordu 95 v japonštině a některých dalších jazycích nelze přečíst text.
viewer-word-doc-note = Soubor je ve starém formátu Wordu, proto se zobrazuje jen text a tabulky. Původní vzhled je jiný.
viewer-powerpoint-broken = Soubor se nepodařilo otevřít. Nelze ho přečíst jako soubor PowerPointu, možná je poškozený nebo v jiném formátu.
viewer-powerpoint-empty = V souboru nejsou žádné snímky.
viewer-powerpoint-ppt-note = Soubor je ve starém formátu PowerPointu, proto se zobrazuje jen text snímků. Původní vzhled je jiný.
viewer-chart-not-shown = Tento graf nelze zobrazit.
viewer-chart-title = Název grafu
viewer-chart-axis-title = Název osy
viewer-chart-series = Řada { $number }
viewer-chart-hundreds = Stovky
viewer-chart-thousands = Tisíce
viewer-chart-ten-thousands = Desetitisíce
viewer-chart-hundred-thousands = Statisíce
viewer-chart-millions = Miliony
viewer-chart-ten-millions = Desítky milionů
viewer-chart-hundred-millions = Stovky milionů
viewer-chart-billions = Miliardy
viewer-chart-trillions = Biliony
viewer-zoom = Přiblížení
viewer-zoom-in = Přiblížit
viewer-zoom-out = Oddálit
viewer-zoom-width = Na šířku
viewer-zoom-width-tip = Přizpůsobit šířku stránek šířce rámečku
viewer-zoom-whole = Celý snímek
viewer-zoom-whole-tip = Přizpůsobit celý snímek rámečku
viewer-slide-previous = Předchozí snímek
viewer-slide-next = Další snímek
viewer-excel-locked = Nelze otevřít, protože je soubor chráněn, například heslem.
viewer-excel-broken = Soubor se nepodařilo otevřít. Je poškozený, nebo to není soubor Excelu.
viewer-excel-too-wide = Nelze zobrazit, protože buňky zabírají příliš velký rozsah. Tlačítkem „Otevřít v jiné aplikaci“ ho otevřete v Excelu nebo podobné aplikaci.
viewer-sheet-empty = Na tomto listu nejsou žádné buňky k zobrazení.
viewer-sheet-not-read = Tento list se nepodařilo přečíst. Otevřete ho tlačítkem „Otevřít v jiné aplikaci“.
viewer-sheet-timed-out = Tento list se nenačetl ani za 30 sekund, takže čtení bylo zastaveno. Otevřete ho tlačítkem „Otevřít v jiné aplikaci“.
viewer-table-cut = Tabulka je velká, proto se zobrazují jen řádky 1–{ $count }.
viewer-table-cut-in-row = Tabulka je velká, proto se zobrazují jen řádky 1–{ $count }, poslední z nich jen zčásti.
viewer-table-cell = Řádek { $row } · { $column }

viewer-database-not-sqlite = Soubor se nepodařilo otevřít. Je zašifrovaný, nebo to není databáze SQLite.
viewer-database-broken = Soubor se nepodařilo otevřít. Je poškozený, takže ho nelze přečíst.
viewer-database-no-tables = Tato databáze nemá žádné tabulky.
viewer-database-table-unread = Řádky této tabulky se nepodařilo přečíst.
viewer-database-wal = Tato databáze je v režimu WAL. Právě zapsané řádky se ještě nemusí zobrazit.
viewer-database-rows = { $count ->
    [one] { $count } řádek
    [few] { $count } řádky
    [many] { $count } řádku
   *[other] { $count } řádků
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ řádek
    [few] { $count }+ řádky
    [many] { $count }+ řádku
   *[other] { $count }+ řádků
}
viewer-database-rows-cut = Některé řádky se nezobrazují, protože obsahují velké hodnoty.
viewer-database-rows-unread = Některé řádky se nepodařilo přečíst.
viewer-database-cell-unread = Nelze přečíst
viewer-database-cell-text = Text, { $size }
viewer-database-cell-binary = Binární data, { $size }
