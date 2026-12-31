# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = Im Viewer öffnen
viewer-close = Schließen (Esc)
viewer-open-elsewhere = In anderer App öffnen
viewer-open-elsewhere-tip = Schreibgeschützt auf diesem Gerät speichern und in der Standard-App des Betriebssystems öffnen
viewer-opening = Wird geöffnet …
viewer-opened = Die Datei wurde an eine andere App übergeben. Falls sie sich nicht öffnet, bitte die gespeicherte Datei direkt öffnen: { $file }
viewer-not-opened = Die Datei konnte nicht in einer anderen App geöffnet werden: { $error }
viewer-folder-not-made = Der Ordner zum Speichern konnte nicht erstellt werden: { $error }
viewer-save = Speichern
viewer-save-tip = Auf diesem Gerät speichern
viewer-save-tip-busy = Eine andere Datei wird gerade gespeichert. Danach kann diese gespeichert werden.
viewer-saving = Wird gespeichert …
viewer-kind = Datei ({ $extension })
viewer-kind-unknown = Datei
viewer-loading = Wird geladen …
viewer-empty = Diese Datei ist leer.
viewer-offline = Der Arbeitsserver ist offline, daher kann die Datei nicht gelesen werden. Bitte erneut öffnen, sobald die Verbindung steht.
viewer-too-large = Diese Datei ist größer als 50 MB, daher wird ihr Inhalt nicht angezeigt. Mit „Speichern“ lässt sie sich auf diesem Gerät speichern.
viewer-text-too-large = Diese Datei ist zu groß, daher wird ihr Inhalt nicht angezeigt. Textdateien dürfen bis zu 1 MB groß sein.
viewer-not-shown = Der Inhalt von Dateien in diesem Format kann nicht angezeigt werden.
viewer-not-shown-large = Der Inhalt von Dateien in diesem Format kann nicht angezeigt werden. (Textdateien dürfen bis zu 1 MB groß sein.)
viewer-not-text = Der Inhalt kann nicht angezeigt werden, weil er sich nicht als UTF-8-Text lesen lässt. Die Datei ist anders codiert oder kein Text.
viewer-reader-stopped = Die Datei konnte nicht geöffnet werden. Der Prozess, der den Inhalt liest, wurde vorzeitig beendet.
viewer-timed-out = Die Datei konnte nicht geöffnet werden. Der Inhalt war nach 30 Sekunden noch nicht gelesen, daher wurde abgebrochen.
viewer-given-up = Das Lesen der Datei wurde abgebrochen.

## A 3D model

viewer-model-broken = Die Datei konnte nicht geöffnet werden, weil sie beschädigt ist.
viewer-model-empty = Kann nicht angezeigt werden, weil die Datei keine 3D-Flächen enthält.
viewer-model-too-fine = Kann nicht angezeigt werden, weil das Modell zu detailliert ist.
viewer-model-too-complex = Kann nicht angezeigt werden, weil das Modell zu komplex ist.
viewer-model-version = Dateien mit glTF { $version } können nicht angezeigt werden. Nur Version 2 wird unterstützt.
viewer-model-needs = Kann nicht angezeigt werden, weil die Datei { $name } verwendet. Das wird nicht unterstützt.
viewer-model-elsewhere = Kann nicht angezeigt werden, weil ein Teil des Inhalts in einer anderen Datei liegt.
viewer-model-size = Tiefe { $depth } × Breite { $width } × Höhe { $height }
viewer-model-size-meters = Tiefe { $depth } × Breite { $width } × Höhe { $height } m
viewer-model-size-tip = Die Datei gibt weder die Längeneinheit an noch, wo oben ist. Die meisten 3D-Druckprogramme lesen die Längen als mm. Das Modell wird mit { $up } nach oben angezeigt.
viewer-model-size-meters-tip = Die Längen werden als Meter gelesen, wie glTF es vorgibt. Manche Programme exportieren sie unverändert in mm.
viewer-model-triangles = Dreiecke: { $count }
viewer-model-pictures-missing = Nicht lesbare Texturen werden als einfache Farben angezeigt.
viewer-model-front = Vorne
viewer-model-front-tip = Ansicht von vorne, das ganze Modell im Bild
viewer-model-top = Oben
viewer-model-top-tip = Ansicht von oben, das ganze Modell im Bild
viewer-model-side = Seite
viewer-model-side-tip = Ansicht von rechts, das ganze Modell im Bild
viewer-model-flat-tip = Das Modell ist flach und von dieser Seite nicht zu sehen

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = Kein Name angegeben
viewer-font-weight = Schriftstärke
viewer-font-weights = { $min }–{ $max } (angezeigt mit { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Erstellt von
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = Lizenz
viewer-font-not-said = Nicht angegeben
viewer-font-field = Beispieltext eingeben
viewer-font-absent = In dieser Schriftart nicht enthalten: { $kinds }.
viewer-font-separator = { ", " }
viewer-font-letters = lateinische Buchstaben
viewer-font-digits = Ziffern
viewer-font-hiragana = Hiragana
viewer-font-kanji = Kanji
viewer-font-missing = □ steht für ein Zeichen, das in dieser Schriftart fehlt.
viewer-font-colored = Farbig oder als Bilder gezeichnete Zeichen können nicht richtig angezeigt werden.
viewer-font-broken = Die Datei konnte nicht geöffnet werden. Sie ist beschädigt oder keine Schriftartdatei.
viewer-font-only-images = Schriftarten, deren Zeichen Bilder sind, können nicht angezeigt werden.
viewer-font-too-detailed = Die Schriftart kann nicht angezeigt werden, weil ihre Zeichen zu detailliert sind.
viewer-font-text-too-long = Ein so langer Text kann nicht angezeigt werden, weil die Zeichen der Schriftart detailliert sind. Mit einem kürzeren Text klappt es.

viewer-book-broken = Die Datei konnte nicht geöffnet werden. Sie ist beschädigt oder keine EPUB-Datei.
viewer-book-drm = Dieses E-Book kann nicht geöffnet werden, weil es mit DRM geschützt ist, das das Kopieren verhindert.
viewer-book-no-chapter = Der Text kann nicht angezeigt werden, weil sich die Datei dieses Kapitels nicht lesen lässt.
viewer-book-empty-chapter = Dieses Kapitel hat keinen Text zum Anzeigen.
viewer-book-broken-chapter = Die Datei dieses Kapitels ist beschädigt, daher wird nur der lesbare Teil angezeigt.
viewer-book-long-chapter = Dieses Kapitel ist lang, daher wird nur der erste Teil angezeigt.
viewer-book-many-pictures = Einige Bilder werden nicht angezeigt, weil dieses Kapitel viele enthält oder das Zeichnen zu lange dauert.
viewer-book-no-picture = Bild kann nicht angezeigt werden
viewer-book-no-picture-named = Bild kann nicht angezeigt werden: { $name }
viewer-book-chapter = Kapitel { $number }
viewer-book-contents = Inhalt
viewer-book-text = Text
viewer-book-previous = Vorheriges Kapitel
viewer-book-next = Nächstes Kapitel
viewer-book-smaller = Text verkleinern
viewer-book-larger = Text vergrößern

viewer-json-search = Namen und Werte durchsuchen
viewer-json-not-found = Nicht gefunden
viewer-json-previous = Zurück
viewer-json-next = Weiter
viewer-json-copy-path = Pfad kopieren
viewer-json-copy-value = Wert kopieren
viewer-json-copied = Kopiert
viewer-json-line-broken = Kann nicht als JSON gelesen werden
viewer-json-broken = Die JSON-Syntax ist in Zeile { $line } fehlerhaft. Die Datei wird als Text angezeigt.
viewer-json-broken-large = Die JSON-Syntax ist in Zeile { $line } fehlerhaft. Als Text lassen sich nur Dateien bis 1 MB anzeigen.
viewer-json-too-many = Die Datei hat mehr als 600.000 Einträge, daher wird ihr Inhalt nicht angezeigt.
viewer-json-too-large = Die Datei ist zu groß, daher wird ihr Inhalt nicht angezeigt. JSON darf bis zu 10 MB groß sein.
viewer-notebook-not-one = Dies ist kein gültiges Jupyter Notebook. Die Datei wird als Text angezeigt.
viewer-notebook-not-one-large = Dies ist kein gültiges Jupyter Notebook. Als Text lassen sich nur Dateien bis 1 MB anzeigen.
viewer-notebook-old = Dieses Jupyter Notebook hat ein altes Format (nbformat 3 oder älter) und kann daher nicht in Zellen angezeigt werden. Die Datei wird als Text angezeigt.
viewer-notebook-old-large = Dieses Jupyter Notebook hat ein altes Format (nbformat 3 oder älter) und kann daher nicht in Zellen angezeigt werden. Als Text lassen sich nur Dateien bis 1 MB anzeigen.
viewer-notebook-empty = Dieses Notebook hat keine Zellen.
viewer-notebook-more-cells = { $count ->
    [one] Das Notebook ist groß, daher wird { $count } weitere Zelle nicht angezeigt.
   *[other] Das Notebook ist groß, daher werden { $count } weitere Zellen nicht angezeigt.
}
viewer-notebook-large-cell = Diese Zelle ist zu groß und wird daher nicht angezeigt.
viewer-notebook-more-results = { $count ->
    [one] Es gibt zu viele Ergebnisse, daher wird { $count } weiteres nicht angezeigt.
   *[other] Es gibt zu viele Ergebnisse, daher werden { $count } weitere nicht angezeigt.
}
viewer-notebook-more-lines = { $count ->
    [one] Der Text ist zu lang, daher wird { $count } weitere Zeile nicht angezeigt.
   *[other] Der Text ist zu lang, daher werden { $count } weitere Zeilen nicht angezeigt.
}
viewer-notebook-html-cell = Diese Zelle ist HTML und kann hier nicht angezeigt werden.
viewer-notebook-html-cell-pictures = Diese Zelle ist HTML, daher werden hier nur die Bilder angezeigt.
viewer-notebook-html-attachment = Dieser Anhang ist HTML und kann hier nicht angezeigt werden.
viewer-notebook-html-attachment-pictures = Dieser Anhang ist HTML, daher werden hier nur die Bilder angezeigt.
viewer-notebook-html-result = Dieses Ergebnis ist HTML und kann hier nicht angezeigt werden.
viewer-notebook-html-result-pictures = Dieses Ergebnis ist HTML, daher werden hier nur die Bilder angezeigt.
viewer-notebook-attachment-not-shown = Dieser Anhang ({ $type }) kann hier nicht angezeigt werden.
viewer-notebook-result-not-shown = Dieses Ergebnis ({ $type }) kann hier nicht angezeigt werden.
viewer-notebook-picture-too-large = Das Bild ist zu groß und kann nicht angezeigt werden.
viewer-notebook-picture-not-read = Das Bild konnte nicht angezeigt werden.
viewer-frames-play = Abspielen
viewer-frames-stop = Stoppen
viewer-frame-previous = Vorheriges Bild
viewer-frame-next = Nächstes Bild

viewer-play = Abspielen
viewer-pause = Pausieren
viewer-sound-not-played = Der Ton kann nicht abgespielt werden. { $why }
viewer-sound-broken = Dieser Ton kann nicht abgespielt werden. Die Datei ist beschädigt oder ihr Format wird nicht unterstützt.
viewer-sound-timed-out = Der Ton war nach 30 Sekunden noch nicht gelesen, daher wurde abgebrochen.
viewer-sound-reader-stopped = Der Prozess, der den Ton liest, wurde mittendrin beendet.
viewer-sound-no-device = Es wurde kein Audioausgabegerät gefunden.
viewer-sound-device-busy = Eine andere App verwendet das Audioausgabegerät.
viewer-sound-device-failed = Das Audioausgabegerät konnte nicht verwendet werden ({ $error }).
viewer-sound-no-library = Auf diesem Gerät fehlt die Bibliothek zum Abspielen von Ton (libasound.so.2).
viewer-archive-facts = Dateien: { $count } · entpackt { $size }
viewer-archive-cut = Es sind zu viele Dateien, daher werden nur die Zeilen 1–{ $count } angezeigt.
viewer-archive-empty = Dieses Archiv enthält keine Dateien.
viewer-archive-password = Kann nicht geöffnet werden, weil die Datei mit einem Passwort geschützt ist.
viewer-archive-unsupported = Kann nicht geöffnet werden, weil das Komprimierungsverfahren nicht unterstützt wird.
viewer-archive-too-much-memory = Kann nicht geöffnet werden, weil dafür zu viel Speicher nötig wäre.
viewer-archive-split = Kann nicht geöffnet werden, weil dies nur ein Teil eines geteilten Archivs ist.
viewer-archive-broken = Die Datei konnte nicht geöffnet werden. Sie lässt sich nicht als Archiv lesen und ist möglicherweise beschädigt.
viewer-archive-broken-file = Die Datei konnte nicht aus dem Archiv entpackt werden. Sie ist möglicherweise beschädigt.
viewer-archive-no-file = Kann nicht geöffnet werden, weil es ein Link oder etwas anderes ohne eigenen Inhalt ist.
viewer-mail-facts = Anhänge: { $count }
viewer-mail-no-subject = (Kein Betreff)
viewer-mail-from = Von
viewer-mail-to = An
viewer-mail-cc = Cc
viewer-mail-date = Datum
viewer-mail-unnamed = Anhang { $number }{ $extension }
viewer-mail-no-body = Diese E-Mail enthält keinen Text.
viewer-mail-only-rtf = Der Text kann nicht angezeigt werden, weil sein Format (RTF) nicht unterstützt wird.
viewer-mail-sealed = Der Text kann nicht angezeigt werden, weil er verschlüsselt oder digital signiert ist (S/MIME oder PGP).
viewer-mail-cut = Der Text ist lang, daher wird nur das erste 1 MB angezeigt.
viewer-mail-broken = Die Datei konnte nicht geöffnet werden. Sie lässt sich nicht als E-Mail lesen und ist möglicherweise beschädigt.
viewer-mail-broken-file = Die Datei konnte nicht aus der E-Mail geholt werden. Sie ist möglicherweise beschädigt.
viewer-mail-no-contents = Der Inhalt dieser Datei ist nicht in der E-Mail enthalten.
viewer-mail-embedded = Kann nicht herausgeholt werden, weil es eine in den Text eingebettete Abbildung oder Tabelle ist.
viewer-image-broken = Das Bild konnte nicht angezeigt werden. Es ist möglicherweise beschädigt.
viewer-image-too-large = Das Bild ist zu groß und wird daher nicht angezeigt.
viewer-inner-save-timed-out = Das Speichern war nach 10 Minuten noch nicht fertig, daher wurde abgebrochen.
viewer-inner-save-stopped = Der Prozess, der die Datei entpackt, wurde mittendrin beendet.
viewer-video-press = { $name } (zum Abspielen drücken)
viewer-full-screen = Vollbild
viewer-full-screen-leave = Vollbild beenden
viewer-video-broken = Dieses Video kann nicht abgespielt werden. Die Datei ist beschädigt oder ihr Format wird nicht unterstützt.
viewer-video-no-picture = Diese Datei enthält kein Video.
viewer-video-codec = Dieses Video kann nicht abgespielt werden. { $what }-Video wird nicht unterstützt.
viewer-video-codec-in-webm = Dieses Video kann nicht abgespielt werden. { $what }-Video in einer webm-Datei wird nicht unterstützt.
viewer-video-h264-not-here = Dieses Video kann nicht abgespielt werden. H.264-Video kann auf diesem Betriebssystem nicht abgespielt werden. Eine andere App kann es möglicherweise öffnen.
viewer-video-h264-no-media-foundation = Dieses Video kann nicht abgespielt werden. Diesem Windows fehlt die Funktion zum Abspielen von H.264-Video (Media Foundation).
viewer-video-h264-refused = Dieses Video kann nicht abgespielt werden. macOS kann das enthaltene H.264-Video nicht abspielen ({ $what }).
viewer-video-timed-out = Das Video war nach 30 Sekunden noch nicht gelesen, daher wurde abgebrochen.
viewer-video-reader-stopped = Der Prozess, der das Video liest, wurde mittendrin beendet.
viewer-video-silent = Der Ton kann nicht abgespielt werden. { $why }
viewer-video-sound-codec = Kein Ton. { $what }-Ton wird nicht unterstützt.
viewer-video-sound-unknown = Kein Ton. Ton in diesem Format wird nicht unterstützt.
viewer-video-sound-aac = Kein Ton. Diese Art von AAC-Ton wird nicht unterstützt.
viewer-video-sound-aac-channels = Kein Ton. AAC-Ton mit 3 oder mehr Kanälen wird nicht unterstützt.
viewer-video-sound-not-aac = Kein Ton. Anderer Ton als AAC wird nicht unterstützt.
viewer-video-sound-opus = Kein Ton. Dieser Opus-Ton wird nicht unterstützt.
viewer-video-sound-opus-channels = Kein Ton. Opus-Ton mit 3 oder mehr Kanälen wird nicht unterstützt.
viewer-video-sound-vorbis = Kein Ton. Dieser Vorbis-Ton wird nicht unterstützt.
viewer-video-sound-in-webm = Kein Ton. Anderer Ton als Opus und Vorbis wird nicht unterstützt.
viewer-part-whole = Der Gasho-Server hat das Lesen mitten aus der Datei nicht zugelassen
viewer-part-changed = Die Datei hat sich beim Lesen geändert
viewer-pdf-broken = Die Datei konnte nicht geöffnet werden. Sie lässt sich nicht als PDF lesen und ist möglicherweise beschädigt.
viewer-pdf-locked = Kann nicht geöffnet werden, weil die Datei mit einem Passwort geschützt ist.
viewer-pdf-unknown-lock = Diese PDF kann nicht geöffnet werden, weil ihre Verschlüsselung nicht unterstützt wird.
viewer-page-not-shown = Diese Seite kann nicht angezeigt werden. { $why }
viewer-page-not-shown-zoomed = Diese Seite kann in dieser Zoomstufe nicht angezeigt werden. { $why }
viewer-page-timed-out = Die Seite war nach 30 Sekunden noch nicht gezeichnet, daher wurde abgebrochen.
viewer-page-stopped = Der Prozess, der die Seite zeichnet, wurde mittendrin beendet.
viewer-page-drawing = Seite wird gezeichnet …
viewer-page-not-shown-short = Nicht darstellbar
viewer-page-drawing-short = Zeichnet …
viewer-word-broken = Die Datei konnte nicht geöffnet werden. Sie lässt sich nicht als Word-Datei lesen und ist möglicherweise beschädigt oder in einem anderen Format.
viewer-word-no-text = Die Datei konnte nicht geöffnet werden. Es lässt sich kein Text daraus lesen. Sie ist möglicherweise beschädigt oder enthält nur Bilder.
viewer-word-95 = Die Datei konnte nicht geöffnet werden. Aus Dateien, die mit Word 95 auf Japanisch und in einigen anderen Sprachen erstellt wurden, lässt sich kein Text lesen.
viewer-word-doc-note = Diese Datei hat ein altes Word-Format, daher werden nur Text und Tabellen angezeigt. Das Original sieht anders aus.
viewer-powerpoint-broken = Die Datei konnte nicht geöffnet werden. Sie lässt sich nicht als PowerPoint-Datei lesen und ist möglicherweise beschädigt oder in einem anderen Format.
viewer-powerpoint-empty = Diese Datei enthält keine Folien.
viewer-powerpoint-ppt-note = Diese Datei hat ein altes PowerPoint-Format, daher wird nur der Text der Folien angezeigt. Das Original sieht anders aus.
viewer-chart-not-shown = Dieses Diagramm kann nicht angezeigt werden.
viewer-chart-title = Diagrammtitel
viewer-chart-axis-title = Achsentitel
viewer-chart-series = Reihe { $number }
viewer-chart-hundreds = Hunderte
viewer-chart-thousands = Tausende
viewer-chart-ten-thousands = Zehntausende
viewer-chart-hundred-thousands = Hunderttausende
viewer-chart-millions = Millionen
viewer-chart-ten-millions = Zehnmillionen
viewer-chart-hundred-millions = Hundertmillionen
viewer-chart-billions = Milliarden
viewer-chart-trillions = Billionen
viewer-zoom = Zoomstufe
viewer-zoom-in = Vergrößern
viewer-zoom-out = Verkleinern
viewer-zoom-width = An Breite anpassen
viewer-zoom-width-tip = Die Breite der Seiten an den Rahmen anpassen
viewer-zoom-whole = Folie einpassen
viewer-zoom-whole-tip = Die ganze Folie in den Rahmen einpassen
viewer-slide-previous = Vorherige Folie
viewer-slide-next = Nächste Folie
viewer-excel-locked = Kann nicht geöffnet werden, weil die Datei geschützt ist, etwa mit einem Passwort.
viewer-excel-broken = Die Datei konnte nicht geöffnet werden. Sie ist beschädigt oder keine Excel-Datei.
viewer-excel-too-wide = Kann nicht angezeigt werden, weil die Zellen einen zu großen Bereich umfassen. Mit „In anderer App öffnen“ lässt sich die Datei in Excel oder einer ähnlichen App öffnen.
viewer-sheet-empty = Dieses Blatt hat keine Zellen zum Anzeigen.
viewer-sheet-not-read = Dieses Blatt konnte nicht gelesen werden. Mit „In anderer App öffnen“ lässt es sich ansehen.
viewer-sheet-timed-out = Dieses Blatt war nach 30 Sekunden noch nicht gelesen, daher wurde abgebrochen. Mit „In anderer App öffnen“ lässt es sich ansehen.
viewer-table-cut = Die Tabelle ist groß, daher werden nur die Zeilen 1–{ $count } angezeigt.
viewer-table-cut-in-row = Die Tabelle ist groß, daher werden nur die Zeilen 1–{ $count } angezeigt, die letzte davon nur teilweise.
viewer-table-cell = Zeile { $row } · { $column }

viewer-database-not-sqlite = Die Datei konnte nicht geöffnet werden. Sie ist verschlüsselt oder keine SQLite-Datenbank.
viewer-database-broken = Die Datei konnte nicht geöffnet werden. Sie ist beschädigt und lässt sich nicht lesen.
viewer-database-no-tables = Diese Datenbank hat keine Tabellen.
viewer-database-table-unread = Die Zeilen dieser Tabelle konnten nicht gelesen werden.
viewer-database-wal = Diese Datenbank ist im WAL-Modus. Gerade geschriebene Zeilen erscheinen möglicherweise noch nicht.
viewer-database-rows = { $count ->
    [one] { $count } Zeile
   *[other] { $count } Zeilen
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ Zeile
   *[other] { $count }+ Zeilen
}
viewer-database-rows-cut = Einige Zeilen werden nicht angezeigt, weil sie große Werte enthalten.
viewer-database-rows-unread = Einige Zeilen konnten nicht gelesen werden.
viewer-database-cell-unread = Nicht lesbar
viewer-database-cell-text = Text, { $size }
viewer-database-cell-binary = Binärdaten, { $size }
