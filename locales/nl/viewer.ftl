# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Openen in viewer
viewer-close = Sluiten (Esc)
viewer-open-elsewhere = Openen in een andere app
viewer-open-elsewhere-tip = Als alleen-lezen op dit apparaat opslaan en openen in de standaardapp van het besturingssysteem
viewer-opening = Openen…
viewer-opened = Het bestand is aan een andere app doorgegeven. Opent het niet, open het opgeslagen bestand dan zelf: { $file }
viewer-not-opened = Kon het bestand niet openen in een andere app: { $error }
viewer-folder-not-made = Kon geen map maken om het in op te slaan: { $error }
viewer-save = Opslaan
viewer-save-tip = Opslaan op dit apparaat
viewer-save-tip-busy = Er wordt een ander bestand opgeslagen. Daarna kun je dit bestand opslaan.
viewer-saving = Opslaan…
viewer-kind = { $extension }-bestand
viewer-kind-unknown = Bestand
viewer-loading = Laden…
viewer-empty = Dit bestand is leeg.
viewer-offline = De werkserver is offline, dus het bestand kan niet worden gelezen. Open het opnieuw zodra de server verbonden is.
viewer-too-large = Dit bestand is groter dan 50 MB, dus de inhoud wordt niet getoond. Klik op “Opslaan” om het op dit apparaat op te slaan.
viewer-text-too-large = Dit bestand is te groot, dus de inhoud wordt niet getoond. Tekst mag maximaal 1 MB zijn.
viewer-not-shown = Kan de inhoud van bestanden in deze indeling niet tonen.
viewer-not-shown-large = Kan de inhoud van bestanden in deze indeling niet tonen. (Tekstbestanden mogen maximaal 1 MB zijn.)
viewer-not-text = Kan de inhoud niet tonen, omdat die niet als UTF-8-tekst te lezen is. Het bestand heeft een andere codering of is geen tekst.
viewer-reader-stopped = Kon het bestand niet openen. Het proces dat de inhoud leest, is onderweg gestopt.
viewer-timed-out = Kon het bestand niet openen. De inhoud was na 30 seconden nog niet gelezen, dus het lezen is gestopt.
viewer-given-up = Het lezen van het bestand is gestopt.

## A 3D model

viewer-model-broken = Kon het bestand niet openen, omdat het beschadigd is.
viewer-model-empty = Kan dit niet tonen, omdat het bestand geen 3D-oppervlakken bevat.
viewer-model-too-fine = Kan dit niet tonen, omdat het model te gedetailleerd is.
viewer-model-too-complex = Kan dit niet tonen, omdat het model te complex is.
viewer-model-version = Kan glTF { $version }-bestanden niet tonen. Alleen versie 2 wordt ondersteund.
viewer-model-needs = Kan dit niet tonen, omdat het bestand { $name } gebruikt. Dat wordt niet ondersteund.
viewer-model-elsewhere = Kan dit niet tonen, omdat een deel van de inhoud in een ander bestand staat.
viewer-model-size = Diepte { $depth } × breedte { $width } × hoogte { $height }
viewer-model-size-meters = Diepte { $depth } × breedte { $width } × hoogte { $height } m
viewer-model-size-tip = Het bestand vermeldt niet in welke eenheid de lengtes zijn en wat boven is. De meeste 3D-printsoftware leest ze als mm. Het model wordt getoond met { $up } naar boven.
viewer-model-size-meters-tip = Lengtes worden als meters gelezen, zoals glTF voorschrijft. Sommige software exporteert ze in mm zonder om te rekenen.
viewer-model-triangles = Driehoeken: { $count }
viewer-model-pictures-missing = Texturen die niet te lezen zijn, worden als effen kleuren getoond.
viewer-model-front = Voor
viewer-model-front-tip = Van voren bekijken, met het hele model in beeld
viewer-model-top = Boven
viewer-model-top-tip = Van boven bekijken, met het hele model in beeld
viewer-model-side = Zijkant
viewer-model-side-tip = Van rechts bekijken, met het hele model in beeld
viewer-model-flat-tip = Het model is plat en van deze kant niet te zien

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Geen naam vermeld
viewer-font-weight = Dikte
viewer-font-weights = { $min }–{ $max } (getoond in { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Gemaakt door
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Licentie
viewer-font-not-said = Niet vermeld
viewer-font-field = Typ een voorbeeldtekst
viewer-font-absent = Niet in dit lettertype: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = Latijnse letters
viewer-font-digits = cijfers
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ staat voor een teken dat dit lettertype niet heeft.
viewer-font-colored = Tekens die in kleur of als afbeelding zijn getekend, kunnen niet goed worden getoond.
viewer-font-broken = Kon het bestand niet openen. Het is beschadigd of geen lettertypebestand.
viewer-font-only-images = Kan geen lettertypen tonen waarvan de tekens afbeeldingen zijn.
viewer-font-too-detailed = Kan dit lettertype niet tonen, omdat de tekens te gedetailleerd zijn.
viewer-font-text-too-long = Kan zo’n lange tekst niet tonen, omdat de tekens van het lettertype gedetailleerd zijn. Probeer een kortere tekst.

viewer-book-broken = Kon het bestand niet openen. Het is beschadigd of geen EPUB-bestand.
viewer-book-drm = Kan dit e-book niet openen, omdat het is beveiligd met DRM, dat kopiëren voorkomt.
viewer-book-no-chapter = Kan de tekst niet tonen, omdat het bestand van dit hoofdstuk niet te lezen is.
viewer-book-empty-chapter = Dit hoofdstuk heeft geen tekst om te tonen.
viewer-book-broken-chapter = Het bestand van dit hoofdstuk is beschadigd, dus alleen het leesbare deel wordt getoond.
viewer-book-long-chapter = Dit hoofdstuk is lang, dus alleen het eerste deel wordt getoond.
viewer-book-many-pictures = Sommige afbeeldingen worden niet getoond, omdat dit hoofdstuk er veel heeft of het tekenen te lang duurt.
viewer-book-no-picture = Kan afbeelding niet tonen
viewer-book-no-picture-named = Kan afbeelding niet tonen: { $name }
viewer-book-chapter = Hoofdstuk { $number }
viewer-book-contents = Inhoud
viewer-book-text = Tekst
viewer-book-previous = Vorig hoofdstuk
viewer-book-next = Volgend hoofdstuk
viewer-book-smaller = Tekst verkleinen
viewer-book-larger = Tekst vergroten

viewer-json-search = Zoeken in namen en waarden
viewer-json-not-found = Niet gevonden
viewer-json-previous = Vorige
viewer-json-next = Volgende
viewer-json-copy-path = Pad kopiëren
viewer-json-copy-value = Waarde kopiëren
viewer-json-copied = Gekopieerd
viewer-json-line-broken = Kan niet als JSON worden gelezen
viewer-json-broken = De JSON-syntaxis klopt niet op regel { $line }. Het bestand wordt als tekst getoond.
viewer-json-broken-large = De JSON-syntaxis klopt niet op regel { $line }. Alleen bestanden tot 1 MB kunnen als tekst worden getoond.
viewer-json-too-many = Dit bestand heeft meer dan 600.000 items, dus de inhoud wordt niet getoond.
viewer-json-too-large = Dit bestand is te groot, dus de inhoud wordt niet getoond. JSON mag maximaal 10 MB zijn.
viewer-notebook-not-one = Dit is geen geldig Jupyter Notebook. Het bestand wordt als tekst getoond.
viewer-notebook-not-one-large = Dit is geen geldig Jupyter Notebook. Alleen bestanden tot 1 MB kunnen als tekst worden getoond.
viewer-notebook-old = Dit Jupyter Notebook heeft een oude indeling (nbformat 3 of ouder) en kan dus niet in cellen worden getoond. Het bestand wordt als tekst getoond.
viewer-notebook-old-large = Dit Jupyter Notebook heeft een oude indeling (nbformat 3 of ouder) en kan dus niet in cellen worden getoond. Alleen bestanden tot 1 MB kunnen als tekst worden getoond.
viewer-notebook-empty = Dit notebook heeft geen cellen.
viewer-notebook-more-cells = { $count ->
    [one] Dit notebook is groot, dus nog { $count } cel wordt niet getoond.
   *[other] Dit notebook is groot, dus nog { $count } cellen worden niet getoond.
}
viewer-notebook-large-cell = Deze cel is te groot en wordt dus niet getoond.
viewer-notebook-more-results = { $count ->
    [one] Er zijn te veel resultaten, dus nog { $count } resultaat wordt niet getoond.
   *[other] Er zijn te veel resultaten, dus nog { $count } resultaten worden niet getoond.
}
viewer-notebook-more-lines = { $count ->
    [one] De tekst is te lang, dus nog { $count } regel wordt niet getoond.
   *[other] De tekst is te lang, dus nog { $count } regels worden niet getoond.
}
viewer-notebook-html-cell = Deze cel is HTML en kan hier niet worden getoond.
viewer-notebook-html-cell-pictures = Deze cel is HTML, dus hier worden alleen de afbeeldingen getoond.
viewer-notebook-html-attachment = Deze bijlage is HTML en kan hier niet worden getoond.
viewer-notebook-html-attachment-pictures = Deze bijlage is HTML, dus hier worden alleen de afbeeldingen getoond.
viewer-notebook-html-result = Dit resultaat is HTML en kan hier niet worden getoond.
viewer-notebook-html-result-pictures = Dit resultaat is HTML, dus hier worden alleen de afbeeldingen getoond.
viewer-notebook-attachment-not-shown = Deze bijlage ({ $type }) kan hier niet worden getoond.
viewer-notebook-result-not-shown = Dit resultaat ({ $type }) kan hier niet worden getoond.
viewer-notebook-picture-too-large = De afbeelding is te groot om te tonen.
viewer-notebook-picture-not-read = Kon de afbeelding niet tonen.
viewer-frames-play = Afspelen
viewer-frames-stop = Stoppen
viewer-frame-previous = Vorig frame
viewer-frame-next = Volgend frame

viewer-play = Afspelen
viewer-pause = Pauzeren
viewer-sound-not-played = Kan het geluid niet afspelen. { $why }
viewer-sound-broken = Dit geluid kan niet worden afgespeeld. Het bestand is beschadigd of de indeling wordt niet ondersteund.
viewer-sound-timed-out = Het geluid was na 30 seconden nog niet gelezen, dus het lezen is gestopt.
viewer-sound-reader-stopped = Het proces dat het geluid leest, is halverwege gestopt.
viewer-sound-no-device = Geen audio-uitvoerapparaat gevonden.
viewer-sound-device-busy = Een andere app gebruikt het audio-uitvoerapparaat.
viewer-sound-device-failed = Kon het audio-uitvoerapparaat niet gebruiken ({ $error }).
viewer-sound-no-library = Dit apparaat mist de bibliotheek om geluid af te spelen (libasound.so.2).
viewer-archive-facts = Bestanden: { $count } · { $size } uitgepakt
viewer-archive-cut = Er zijn te veel bestanden, dus alleen rij 1–{ $count } wordt getoond.
viewer-archive-empty = Er zitten geen bestanden in dit archief.
viewer-archive-password = Kan dit niet openen, omdat het met een wachtwoord is beveiligd.
viewer-archive-unsupported = Kan dit niet openen, omdat de compressiemethode niet wordt ondersteund.
viewer-archive-too-much-memory = Kan dit niet openen, omdat het te veel geheugen zou kosten.
viewer-archive-split = Kan dit niet openen, omdat het één deel van een gesplitst archief is.
viewer-archive-broken = Kon het bestand niet openen. Het is niet als archief te lezen en is mogelijk beschadigd.
viewer-archive-broken-file = Kon het bestand niet uit het archief halen. Het is mogelijk beschadigd.
viewer-archive-no-file = Kan dit niet openen, omdat het een link is of iets anders zonder eigen inhoud.
viewer-mail-facts = Bijlagen: { $count }
viewer-mail-no-subject = (Geen onderwerp)
viewer-mail-from = Van
viewer-mail-to = Aan
viewer-mail-cc = Cc
viewer-mail-date = Datum
viewer-mail-unnamed = Bijlage { $number }{ $extension }
viewer-mail-no-body = Deze e-mail bevat geen tekst.
viewer-mail-only-rtf = Kan de tekst niet tonen, omdat de indeling (RTF) niet wordt ondersteund.
viewer-mail-sealed = Kan de tekst niet tonen, omdat die versleuteld of digitaal ondertekend is (S/MIME of PGP).
viewer-mail-cut = De tekst is lang, dus alleen de eerste 1 MB wordt getoond.
viewer-mail-broken = Kon het bestand niet openen. Het is niet als e-mail te lezen en is mogelijk beschadigd.
viewer-mail-broken-file = Kon het bestand niet uit de e-mail halen. Het is mogelijk beschadigd.
viewer-mail-no-contents = De inhoud van dit bestand zit niet in de e-mail.
viewer-mail-embedded = Kan dit er niet uit halen, omdat het een figuur of tabel is die in de tekst is ingesloten.
viewer-image-broken = Kon de afbeelding niet tonen. Die is mogelijk beschadigd.
viewer-image-too-large = De afbeelding is te groot en wordt daarom niet getoond.
viewer-inner-save-timed-out = Het opslaan was na 10 minuten nog niet klaar, dus het is gestopt.
viewer-inner-save-stopped = Het proces dat het bestand uitpakt, is halverwege gestopt.
viewer-video-press = { $name } (druk om af te spelen)
viewer-full-screen = Volledig scherm
viewer-full-screen-leave = Volledig scherm sluiten
viewer-video-broken = Deze video kan niet worden afgespeeld. Het bestand is beschadigd of de indeling wordt niet ondersteund.
viewer-video-no-picture = Dit bestand bevat geen video.
viewer-video-codec = Deze video kan niet worden afgespeeld. { $what }-video wordt niet ondersteund.
viewer-video-codec-in-webm = Deze video kan niet worden afgespeeld. { $what }-video in een webm-bestand wordt niet ondersteund.
viewer-video-h264-not-here = Deze video kan niet worden afgespeeld. H.264-video kan op dit besturingssysteem niet worden afgespeeld. Een andere app kan de video misschien wel openen.
viewer-video-h264-no-media-foundation = Deze video kan niet worden afgespeeld. Deze Windows mist de functie die H.264-video afspeelt (Media Foundation).
viewer-video-h264-refused = Deze video kan niet worden afgespeeld. macOS kan de H.264-video in dit bestand niet afspelen ({ $what }).
viewer-video-timed-out = De video was na 30 seconden nog niet gelezen, dus het lezen is gestopt.
viewer-video-reader-stopped = Het proces dat de video leest, is halverwege gestopt.
viewer-video-silent = Kan het geluid niet afspelen. { $why }
viewer-video-sound-codec = Geen geluid. { $what }-audio wordt niet ondersteund.
viewer-video-sound-unknown = Geen geluid. Audio in deze indeling wordt niet ondersteund.
viewer-video-sound-aac = Geen geluid. Dit soort AAC-audio wordt niet ondersteund.
viewer-video-sound-aac-channels = Geen geluid. AAC-audio met 3 of meer kanalen wordt niet ondersteund.
viewer-video-sound-not-aac = Geen geluid. Andere audio dan AAC wordt niet ondersteund.
viewer-video-sound-opus = Geen geluid. Deze Opus-audio wordt niet ondersteund.
viewer-video-sound-opus-channels = Geen geluid. Opus-audio met 3 of meer kanalen wordt niet ondersteund.
viewer-video-sound-vorbis = Geen geluid. Deze Vorbis-audio wordt niet ondersteund.
viewer-video-sound-in-webm = Geen geluid. Andere audio dan Opus en Vorbis wordt niet ondersteund.
viewer-part-whole = De Gasho-server stond niet toe het bestand vanaf een punt halverwege te lezen
viewer-part-changed = Het bestand is tijdens het lezen gewijzigd
viewer-pdf-broken = Kon het bestand niet openen. Het is niet als PDF te lezen en is mogelijk beschadigd.
viewer-pdf-locked = Kan dit niet openen, omdat het met een wachtwoord is beveiligd.
viewer-pdf-unknown-lock = Kan deze PDF niet openen, omdat de versleuteling niet wordt ondersteund.
viewer-page-not-shown = Kan deze pagina niet tonen. { $why }
viewer-page-not-shown-zoomed = Kan deze pagina niet tonen bij dit zoomniveau. { $why }
viewer-page-timed-out = De pagina was na 30 seconden nog niet getekend, dus het tekenen is gestopt.
viewer-page-stopped = Het proces dat de pagina tekent, is halverwege gestopt.
viewer-page-drawing = Pagina tekenen…
viewer-page-not-shown-short = Kan niet tekenen
viewer-page-drawing-short = Tekenen…
viewer-word-broken = Kon het bestand niet openen. Het is niet als Word-bestand te lezen en is mogelijk beschadigd of heeft een andere indeling.
viewer-word-no-text = Kon het bestand niet openen. Er is geen tekst uit te lezen. Het is mogelijk beschadigd of bevat alleen afbeeldingen.
viewer-word-95 = Kon het bestand niet openen. De tekst van bestanden die met Word 95 in het Japans en enkele andere talen zijn gemaakt, is niet te lezen.
viewer-word-doc-note = Dit bestand heeft een oude Word-indeling, dus alleen de tekst en de tabellen worden getoond. Het origineel ziet er anders uit.
viewer-powerpoint-broken = Kon het bestand niet openen. Het is niet als PowerPoint-bestand te lezen en is mogelijk beschadigd of heeft een andere indeling.
viewer-powerpoint-empty = Dit bestand bevat geen dia’s.
viewer-powerpoint-ppt-note = Dit bestand heeft een oude PowerPoint-indeling, dus alleen de tekst van de dia’s wordt getoond. Het origineel ziet er anders uit.
viewer-chart-not-shown = Deze grafiek kan niet worden getoond.
viewer-chart-title = Grafiektitel
viewer-chart-axis-title = Astitel
viewer-chart-series = Reeks { $number }
viewer-chart-hundreds = Honderdtallen
viewer-chart-thousands = Duizendtallen
viewer-chart-ten-thousands = Tienduizendtallen
viewer-chart-hundred-thousands = Honderdduizendtallen
viewer-chart-millions = Miljoenen
viewer-chart-ten-millions = Tientallen miljoenen
viewer-chart-hundred-millions = Honderden miljoenen
viewer-chart-billions = Miljarden
viewer-chart-trillions = Biljoenen
viewer-zoom = Zoomniveau
viewer-zoom-in = Inzoomen
viewer-zoom-out = Uitzoomen
viewer-zoom-width = Breedte passend
viewer-zoom-width-tip = De breedte van de pagina’s aan het kader aanpassen
viewer-zoom-whole = Dia passend
viewer-zoom-whole-tip = De hele dia in het kader passen
viewer-slide-previous = Vorige dia
viewer-slide-next = Volgende dia
viewer-excel-locked = Kan dit bestand niet openen, omdat het is beveiligd, bijvoorbeeld met een wachtwoord.
viewer-excel-broken = Kon het bestand niet openen. Het is beschadigd of geen Excel-bestand.
viewer-excel-too-wide = Kan dit niet tonen, omdat de cellen een te groot bereik beslaan. Klik op “Openen in een andere app” om het in Excel of een vergelijkbare app te openen.
viewer-sheet-empty = Dit werkblad heeft geen cellen om te tonen.
viewer-sheet-not-read = Kon dit werkblad niet lezen. Klik op “Openen in een andere app” om het te bekijken.
viewer-sheet-timed-out = Dit werkblad was na 30 seconden nog niet gelezen, dus het lezen is gestopt. Klik op “Openen in een andere app” om het te bekijken.
viewer-table-cut = De tabel is groot, dus alleen rij 1–{ $count } wordt getoond.
viewer-table-cut-in-row = De tabel is groot, dus alleen rij 1–{ $count } wordt getoond, de laatste gedeeltelijk.
viewer-table-cell = Rij { $row } · { $column }

viewer-database-not-sqlite = Kan het bestand niet openen. Het is versleuteld of is geen SQLite-database.
viewer-database-broken = Kan het bestand niet openen. Het is beschadigd en kan niet worden gelezen.
viewer-database-no-tables = Deze database heeft geen tabellen.
viewer-database-table-unread = Kan de rijen van deze tabel niet lezen.
viewer-database-wal = Deze database staat in WAL-modus. Zojuist geschreven rijen verschijnen mogelijk nog niet.
viewer-database-rows = { $count ->
    [one] { $count } rij
   *[other] { $count } rijen
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ rij
   *[other] { $count }+ rijen
}
viewer-database-rows-cut = Sommige rijen worden niet getoond omdat ze grote waarden bevatten.
viewer-database-rows-unread = Sommige rijen konden niet worden gelezen.
viewer-database-cell-unread = Niet leesbaar
viewer-database-cell-text = Tekst, { $size }
viewer-database-cell-binary = Binair, { $size }
