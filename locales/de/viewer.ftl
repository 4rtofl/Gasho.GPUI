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
viewer-zoom = Zoomstufe
viewer-zoom-in = Vergrößern
viewer-zoom-out = Verkleinern
viewer-zoom-width = An Breite anpassen
viewer-zoom-width-tip = Die Breite der Seiten an den Rahmen anpassen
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
