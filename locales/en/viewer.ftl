# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The Viewer, a file open over the whole window (src/ui/file_viewer.rs, src/ui/file_viewer/).

## Its buttons, and what comes of them

# In the file panel, which cannot show the file itself.
viewer-open = Open in viewer
viewer-close = Close (Esc)
viewer-open-elsewhere = Open in another app
viewer-open-elsewhere-tip = Save it to this device as read-only, and open it in the OS’s default app
viewer-opening = Opening…
# { $file }: where it is saved.
viewer-opened = Handed the file to another app. If it doesn’t open, open the saved file yourself: { $file }
viewer-not-opened = Couldn’t open the file in another app: { $error }
# Why it was not opened in another app, after the text above.
viewer-folder-not-made = Couldn’t create a folder to save it in: { $error }
viewer-save = Save
viewer-save-tip = Save to this device
viewer-save-tip-busy = Another file is being saved. You can save this one once that’s done.
viewer-saving = Saving…

## Under the box, before the file's size

# { $extension }: in capitals, such as ZIP.
viewer-kind = { $extension } file
viewer-kind-unknown = File

## In the box, in place of what is in the file

viewer-loading = Loading…
viewer-empty = This file is empty.
viewer-offline = The working server is offline, so the file can’t be read. Open it again once the server is connected.
viewer-too-large = This file is larger than 50 MB, so its contents aren’t shown. Press “Save” to save it to this device.
viewer-text-too-large = This file is too large, so its contents aren’t shown. Text can be up to 1 MB.
viewer-not-shown = Can’t show the contents of files in this format.
# Of a file over 1 MB, which may be a text by any name.
viewer-not-shown-large = Can’t show the contents of files in this format. (Text files can be up to 1 MB.)
viewer-not-text = Can’t show the contents, because they can’t be read as UTF-8 text. The file has a different encoding, or isn’t text.
viewer-reader-stopped = Couldn’t open the file. The process that reads its contents stopped partway.
viewer-timed-out = Couldn’t open the file. Its contents still weren’t read after 30 seconds, so reading was stopped.
# The Viewer was closed meanwhile.
viewer-given-up = Stopped reading the file.

## A 3D model

# Why it is not shown.
viewer-model-broken = Couldn’t open the file, because it’s damaged.
viewer-model-empty = Can’t show this file, because it has no 3D surfaces in it.
viewer-model-too-fine = Can’t show this model, because it’s too detailed.
viewer-model-too-complex = Can’t show this model, because it’s too complex.
viewer-model-version = Can’t show glTF { $version } files. Only version 2 is supported.
# { $name }: an extension of glTF, such as KHR_draco_mesh_compression.
viewer-model-needs = Can’t show this file, because it uses { $name }, which isn’t supported.
viewer-model-elsewhere = Can’t show this file, because part of its contents is in another file.
# Under the box: how large the model is, in no unit the file tells, or in meters.
viewer-model-size = Depth { $depth } × width { $width } × height { $height }
viewer-model-size-meters = Depth { $depth } × width { $width } × height { $height } m
# { $up }: the axis, y or z.
viewer-model-size-tip = This file doesn’t say what unit its lengths are in, or which way is up. Most 3D printing software reads them as mm. The model is shown with { $up } up.
viewer-model-size-meters-tip = Lengths are read as meters, as glTF specifies. Some software exports them in mm without converting.
viewer-model-triangles = { $count ->
    [one] { $count } triangle
   *[other] { $count } triangles
}
viewer-model-pictures-missing = Textures that can’t be read are shown as plain colors.
# The buttons that turn the model to be seen from the front, from above and from the right.
viewer-model-front = Front
viewer-model-front-tip = View from the front, and fit the whole model in view
viewer-model-top = Top
viewer-model-top-tip = View from above, and fit the whole model in view
viewer-model-side = Side
viewer-model-side-tip = View from the right, and fit the whole model in view
# Of one of these buttons that cannot be pressed.
viewer-model-flat-tip = The model is flat, so it can’t be seen from this side

## A font: what it says of itself, and its characters shown at several sizes

# { $name }: in Japanese. { $english }: in English.
viewer-font-name = { $name } ({ $english })
viewer-font-no-name = No name given
viewer-font-weight = Weight
# Of a font that can be given any weight between two. { $shown }: the one its characters are shown in.
viewer-font-weights = { $min }–{ $max } (shown in { $shown })
# { $style }: what the font calls it, such as Bold. { $weight }: a number, such as 700.
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = Made by
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = License
# Of who made it, or its license, which the font does not say.
viewer-font-not-said = Not given
# In the empty field of the text it is shown with.
viewer-font-field = Type text to preview
# { $kinds }: some of the four below, with the separator between them.
viewer-font-absent = Not in this font: { $kinds }.
viewer-font-separator = { ", " }
# Of the alphabet, from A to Z.
viewer-font-letters = Latin letters
viewer-font-digits = digits
viewer-font-hiragana = hiragana
viewer-font-kanji = kanji
viewer-font-missing = □ marks a character this font doesn’t have.
viewer-font-colored = Characters drawn in color or as images can’t be shown correctly.
viewer-font-broken = Couldn’t open the file. It’s damaged, or isn’t a font file.
viewer-font-only-images = Can’t show fonts whose characters are images.
viewer-font-too-detailed = Can’t show this font, because its characters are too detailed.
# Of the text typed in the field.
viewer-font-text-too-long = Can’t show text this long, because the font’s characters are detailed. Try a shorter text.

## Of an electronic book

viewer-book-broken = Couldn’t open the file. It’s damaged, or isn’t an EPUB file.
viewer-book-drm = Can’t open this e-book, because it’s protected by DRM, which prevents copying.
viewer-book-no-chapter = Can’t show the text, because this chapter’s file can’t be read.
viewer-book-empty-chapter = This chapter has no text to show.
# The three below are under the text of the chapter.
viewer-book-broken-chapter = This chapter’s file is damaged, so only the part that could be read is shown.
viewer-book-long-chapter = This chapter is long, so only the first part is shown.
viewer-book-many-pictures = Some images aren’t shown, because this chapter has many or they take too long to draw.
# In place of a picture in the text.
viewer-book-no-picture = Image can’t be shown
# { $name }: what the book says is in the picture.
viewer-book-no-picture-named = Image can’t be shown: { $name }
# A chapter without a name, in the table of contents.
viewer-book-chapter = Chapter { $number }
# The button that shows the table of contents in place of the text, in a narrow window, and the one back to the text.
viewer-book-contents = Contents
viewer-book-text = Text
viewer-book-previous = Previous chapter
viewer-book-next = Next chapter
viewer-book-smaller = Make text smaller
viewer-book-larger = Make text larger

## A JSON or a JSONL drawn as a tree (json_pane.rs)

# In the search field, while nothing is typed: it looks through the names and the values.
viewer-json-search = Search names and values
viewer-json-not-found = Not found
# To the one found before or after.
viewer-json-previous = Previous
viewer-json-next = Next
# The way to a value, such as a.b[0].
viewer-json-copy-path = Copy path
viewer-json-copy-value = Copy value
viewer-json-copied = Copied
# In the row of a line of a JSONL.
viewer-json-line-broken = Can’t be read as JSON
# Over its text.
viewer-json-broken = The JSON syntax is wrong on line { $line }. The file is shown as text.
viewer-json-broken-large = The JSON syntax is wrong on line { $line }. Only files up to 1 MB can be shown as text.
viewer-json-too-many = This file has more than 600,000 items, so its contents aren’t shown.
viewer-json-too-large = This file is too large, so its contents aren’t shown. JSON can be up to 10 MB.

## A Mermaid drawn as a diagram, in a file or in the conversation (diagram_pane.rs, diagram_fence.rs, mermaid.rs)

# What a diagram of the conversation is called, also as the file it is saved in.
viewer-diagram-name = Mermaid diagram
# In the file panel.
viewer-diagram-reading = Drawing the diagram…
viewer-diagram-scale = Zoom level
viewer-diagram-fit = Fit
viewer-diagram-fit-tip = Fit the whole diagram in view
viewer-diagram-large = Enlarge
viewer-diagram-large-tip = View over the whole window
viewer-diagram-save = Save as image
viewer-diagram-save-tip = Save the diagram to this device as a PNG image
# { $file }: where it is saved.
viewer-diagram-saved = Saved: { $file }
viewer-diagram-not-saved = Couldn’t save the diagram: { $error }
# Why it was not saved, after the text above.
viewer-diagram-no-picture = Couldn’t make an image of it
viewer-diagram-no-dialog = Couldn’t open the save dialog: { $error }
# In place of the diagram.
viewer-diagram-not-painted = Couldn’t draw the diagram.
# Over its text.
viewer-diagram-too-large = This is too large to draw as a diagram. It’s shown as text.
viewer-diagram-too-long = Drawing the diagram took too long, so it was stopped. It’s shown as text.
viewer-diagram-failed = Couldn’t draw the diagram. It’s shown as text.
viewer-mermaid-no-kind = Can’t draw the diagram, because it doesn’t start with its type, such as flowchart. It’s shown as text.
# { $kind }: as Mermaid names it, such as pie.
viewer-mermaid-other-kind = Only flowcharts and sequence diagrams can be drawn. This diagram ({ $kind }) is shown as text.
viewer-mermaid-not-yet = Can’t draw the diagram, because it uses syntax that isn’t supported yet. It’s shown as text.
viewer-mermaid-broken = The Mermaid syntax is wrong. It’s shown as text.
viewer-mermaid-broken-at = The Mermaid syntax is wrong on line { $line }. It’s shown as text.
# In place of what is in the file.
viewer-mermaid-too-large = This file is too large, so its contents aren’t shown. Mermaid diagrams can be up to 1 MB.

## A Jupyter Notebook drawn as its cells (notebook.rs, notebook_pane.rs)

# Over its text.
viewer-notebook-not-one = This isn’t a valid Jupyter Notebook. The file is shown as text.
viewer-notebook-not-one-large = This isn’t a valid Jupyter Notebook. Only files up to 1 MB can be shown as text.
viewer-notebook-old = This Jupyter Notebook is in an old format (nbformat 3 or earlier), so it can’t be shown as cells. The file is shown as text.
viewer-notebook-old-large = This Jupyter Notebook is in an old format (nbformat 3 or earlier), so it can’t be shown as cells. Only files up to 1 MB can be shown as text.
viewer-notebook-empty = This notebook has no cells.
# Under the last cell drawn.
viewer-notebook-more-cells = { $count ->
    [one] This notebook is large, so { $count } more cell isn’t shown.
   *[other] This notebook is large, so { $count } more cells aren’t shown.
}
# In place of a cell, or of a result of its code.
viewer-notebook-large-cell = This cell is too large, so it isn’t shown.
viewer-notebook-more-results = { $count ->
    [one] There are too many results, so { $count } more isn’t shown.
   *[other] There are too many results, so { $count } more aren’t shown.
}
viewer-notebook-more-lines = { $count ->
    [one] This is too long, so { $count } more line isn’t shown.
   *[other] This is too long, so { $count } more lines aren’t shown.
}
# Over its source. The same with “-pictures”: over its source too, with the pictures in it drawn under that.
viewer-notebook-html-cell = This cell is HTML, so it can’t be shown here.
viewer-notebook-html-cell-pictures = This cell is HTML, so only its images are shown here.
viewer-notebook-html-attachment = This attachment is HTML, so it can’t be shown here.
viewer-notebook-html-attachment-pictures = This attachment is HTML, so only its images are shown here.
viewer-notebook-html-result = This result is HTML, so it can’t be shown here.
viewer-notebook-html-result-pictures = This result is HTML, so only its images are shown here.
# { $type }: its MIME type, such as image/tiff.
viewer-notebook-attachment-not-shown = This attachment ({ $type }) can’t be shown here.
viewer-notebook-result-not-shown = This result ({ $type }) can’t be shown here.
viewer-notebook-picture-too-large = This image is too large to show.
viewer-notebook-picture-not-read = Couldn’t show the image.

## The buttons of an image of several frames, here, in the conversation and in the file panel
## (src/ui/animated_image.rs)

viewer-frames-play = Play
viewer-frames-stop = Stop
viewer-frame-previous = Previous frame
viewer-frame-next = Next frame

## A sound

viewer-play = Play
viewer-pause = Pause
# { $why }: one of the texts below, or g2rusl-sound-no-answer (g2rusl.ftl).
viewer-sound-not-played = Can’t play the sound. { $why }
viewer-sound-broken = Can’t play this sound. The file is damaged, or its format isn’t supported.
viewer-sound-timed-out = The sound still wasn’t read after 30 seconds, so reading was stopped.
viewer-sound-reader-stopped = The process that reads the sound stopped partway.
viewer-sound-no-device = No audio output device was found.
viewer-sound-device-busy = Another app is using the audio output device.
# { $error }: as the OS says it.
viewer-sound-device-failed = Couldn’t use the audio output device ({ $error }).
# On Linux.
viewer-sound-no-library = This device doesn’t have the library for playing sound (libasound.so.2).

## Of an archive

# Under the box, after the archive's own size. { $size }: of its files once unpacked, such as 2.0 KB.
viewer-archive-facts = { $count ->
    [one] { $count } file · { $size } unpacked
   *[other] { $count } files · { $size } unpacked
}
# Under the list, which leaves out the rows after these.
viewer-archive-cut = { $count ->
    [one] There are too many files to list, so only the first { $count } row is shown.
   *[other] There are too many files to list, so only the first { $count } rows are shown.
}
viewer-archive-empty = There are no files in this archive.
# Of an archive or of a file in one, as those below.
viewer-archive-password = Can’t open this, because it’s protected by a password.
viewer-archive-unsupported = Can’t open this, because it’s compressed with an unsupported method.
viewer-archive-too-much-memory = Can’t open this, because it would take too much memory.
viewer-archive-split = Can’t open this, because it’s one part of a split archive.
viewer-archive-broken = Couldn’t open the file. It can’t be read as an archive, and may be damaged.
viewer-archive-broken-file = Couldn’t extract the file from the archive. It may be damaged.
viewer-archive-no-file = Can’t open this, because it’s a link or something else with no contents of its own.

## Of a mail

# Under the box, after the mail's own size.
viewer-mail-facts = { $count ->
    [one] { $count } attachment
   *[other] { $count } attachments
}
viewer-mail-no-subject = (No subject)
# Before what they are of, in a narrow column.
viewer-mail-from = From
viewer-mail-to = To
viewer-mail-cc = Cc
viewer-mail-date = Date
# The name given to an attachment that has none, also as it is saved. { $extension }: such as .png, or empty.
viewer-mail-unnamed = Attachment { $number }{ $extension }
# In place of the text, as the two after it.
viewer-mail-no-body = There is no text in this email.
viewer-mail-only-rtf = Can’t show the text of this email, because it’s in an unsupported format (RTF).
viewer-mail-sealed = Can’t show the text of this email, because it’s encrypted or digitally signed (S/MIME or PGP).
# Under the text.
viewer-mail-cut = The text is long, so only the first 1 MB is shown.
viewer-mail-broken = Couldn’t open the file. It can’t be read as an email, and may be damaged.
# Of an attachment, as those below.
viewer-mail-broken-file = Couldn’t extract the file from the email. It may be damaged.
viewer-mail-no-contents = The contents of this file aren’t in the email.
viewer-mail-embedded = Can’t extract this, because it’s a figure or table embedded in the text.

## Of a file held by another, as by an archive or a mail

viewer-image-broken = Couldn’t show the image. It may be damaged.
viewer-image-too-large = This image is too large, so it isn’t shown.
# Why it was not saved.
viewer-inner-save-timed-out = Saving still wasn’t done after 10 minutes, so it was stopped.
viewer-inner-save-stopped = The process that extracts the file stopped partway.

## A video

# In the conversation, over its first picture. { $name }: its file's.
viewer-video-press = { $name } (press to play)
viewer-full-screen = Full screen
viewer-full-screen-leave = Exit full screen
viewer-video-broken = Can’t play this video. The file is damaged, or its format isn’t supported.
viewer-video-no-picture = This file has no video in it.
# { $what }: a codec's name, such as HEVC, here and below.
viewer-video-codec = Can’t play this video. { $what } video isn’t supported.
viewer-video-codec-in-webm = Can’t play this video. { $what } video in a webm file isn’t supported.
# On Linux.
viewer-video-h264-not-here = Can’t play this video. H.264 video can’t be played on this OS. Another app may be able to open it.
viewer-video-h264-no-media-foundation = Can’t play this video. This Windows doesn’t have the feature that plays H.264 video (Media Foundation).
# { $what }: the number of macOS's error.
viewer-video-h264-refused = Can’t play this video. macOS can’t play its H.264 video ({ $what }).
viewer-video-timed-out = The video still wasn’t read after 30 seconds, so reading was stopped.
viewer-video-reader-stopped = The process that reads the video stopped partway.

## A video that plays without its sound

# { $why }: one of the texts of the device under 「A sound」.
viewer-video-silent = Can’t play the sound. { $why }
viewer-video-sound-codec = There’s no sound. { $what } audio isn’t supported.
viewer-video-sound-unknown = There’s no sound. Audio in this format isn’t supported.
viewer-video-sound-aac = There’s no sound. This kind of AAC audio isn’t supported.
viewer-video-sound-aac-channels = There’s no sound. AAC audio with 3 or more channels isn’t supported.
viewer-video-sound-not-aac = There’s no sound. Audio other than AAC isn’t supported.
viewer-video-sound-opus = There’s no sound. This Opus audio isn’t supported.
viewer-video-sound-opus-channels = There’s no sound. Opus audio with 3 or more channels isn’t supported.
viewer-video-sound-vorbis = There’s no sound. This Vorbis audio isn’t supported.
viewer-video-sound-in-webm = There’s no sound. Audio other than Opus and Vorbis isn’t supported.

## A part of a video's file that could not be read from the Gasho server (src/hub.rs)

viewer-part-whole = The Gasho server didn’t allow reading the file from partway.
viewer-part-changed = The file changed while it was being read.

## The pages of a PDF, and why they are not shown

viewer-pdf-broken = Couldn’t open the file. It can’t be read as a PDF, and may be damaged.
viewer-pdf-locked = Can’t open this file, because it’s protected with a password.
viewer-pdf-unknown-lock = Can’t open this PDF, because the way it’s encrypted isn’t supported.
# { $why }: viewer-page-timed-out or viewer-page-stopped.
viewer-page-not-shown = Can’t show this page. { $why }
# Drawn for another zoom, which is still shown.
viewer-page-not-shown-zoomed = Can’t show this page at this zoom level. { $why }
viewer-page-timed-out = It still wasn’t drawn after 30 seconds, so drawing was stopped.
viewer-page-stopped = The process that draws it stopped partway.
viewer-page-drawing = Drawing the page…
# On a page too small for the texts above, where a line is 50 pixels wide.
viewer-page-not-shown-short = Can’t draw
viewer-page-drawing-short = Wait…

## The pages of a Word file, and why they are not shown

viewer-word-broken = Couldn’t open the file. It can’t be read as a Word file, and may be damaged or in another format.
viewer-word-no-text = Couldn’t open the file. No text can be read from it. It may be damaged, or contain only images.
viewer-word-95 = Couldn’t open the file. Text can’t be read from files made in Word 95 in Japanese and some other languages.
# Under the pages of a .doc.
viewer-word-doc-note = This file is in an old Word format, so only its body text and tables are shown. It looks different from the original.

## The slides of a PowerPoint file, and why they are not shown

viewer-powerpoint-broken = Couldn’t open the file. It can’t be read as a PowerPoint file, and may be damaged or in another format.
viewer-powerpoint-empty = This file has no slides.
# Under the slides of a .ppt.
viewer-powerpoint-ppt-note = This file is in an old PowerPoint format, so only the text of its slides is shown. It looks different from the original.

## On a chart of a slide: what PowerPoint itself puts there in this language, where the file does not say it

# In place of a chart.
viewer-chart-not-shown = Can’t show this chart.
# In the place of a title that is not written yet, of a chart and of an axis.
viewer-chart-title = Chart Title
viewer-chart-axis-title = Axis Title
# { $number }: which of the series of a chart it is, from 1, for one without a name.
viewer-chart-series = Series{ $number }
# By an axis: what the numbers along it are counted in.
viewer-chart-hundreds = Hundreds
viewer-chart-thousands = Thousands
viewer-chart-ten-thousands = Ten thousands
viewer-chart-hundred-thousands = Hundred thousands
viewer-chart-millions = Millions
viewer-chart-ten-millions = Ten millions
viewer-chart-hundred-millions = Hundred millions
viewer-chart-billions = Billions
viewer-chart-trillions = Trillions

## Under the box, how large the pages are shown

viewer-zoom = Zoom level
viewer-zoom-in = Zoom in
viewer-zoom-out = Zoom out
viewer-zoom-width = Fit width
viewer-zoom-width-tip = Fit the width of the pages to the box
viewer-zoom-whole = Fit slide
viewer-zoom-whole-tip = Fit the whole slide in the box

## Under the box, to the slide beside the one shown

viewer-slide-previous = Previous slide
viewer-slide-next = Next slide

## Of an Excel file, and the table of a sheet of it

viewer-excel-locked = Can’t open this file, because it’s protected, such as with a password.
viewer-excel-broken = Couldn’t open the file. It’s damaged, or isn’t an Excel file.
viewer-excel-too-wide = Can’t show this file, because its cells cover too large a range. Press “Open in another app” to open it in Excel or a similar app.
viewer-sheet-empty = This sheet has no cells to show.
viewer-sheet-not-read = Couldn’t read this sheet. Press “Open in another app” to see it.
viewer-sheet-timed-out = This sheet still wasn’t read after 30 seconds, so reading was stopped. Press “Open in another app” to see it.
# Under a table too large to show whole. { $count }: the rows shown, from the first.
viewer-table-cut = { $count ->
    [one] This table is large, so only the first { $count } row is shown.
   *[other] This table is large, so only the first { $count } rows are shown.
}
# The same, with the last of those rows not whole.
viewer-table-cut-in-row = { $count ->
    [one] This table is large, so only part of the first { $count } row is shown.
   *[other] This table is large, so only the first { $count } rows are shown, the last of them in part.
}

## Of a CSV or a TSV

# Which cell is picked, before its text. { $row }: its row in the file, the heading being 1. { $column }: the name of its column.
viewer-table-cell = Row { $row } · { $column }

## Of a SQLite database, and the rows of a table of it

viewer-database-not-sqlite = Couldn’t open the file. It’s encrypted, or isn’t a SQLite database.
viewer-database-broken = Couldn’t open the file. It’s damaged, so it can’t be read.
viewer-database-no-tables = This database has no tables.
viewer-database-table-unread = Couldn’t read the rows of this table.
# Under the list of the tables. WAL is a mode of SQLite, which keeps what is written last in another file.
viewer-database-wal = This database is in WAL mode. Rows written just now may not appear yet.
# Beside the name of a table, in a narrow list: how many rows it has.
viewer-database-rows = { $count ->
    [one] { $count } row
   *[other] { $count } rows
}
# The same of a broken table, which may have more that can't be read.
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ row
   *[other] { $count }+ rows
}
# Under the rows of a table.
viewer-database-rows-cut = Some rows aren’t shown, because they have large values.
viewer-database-rows-unread = Some rows couldn’t be read.
# In a cell, in place of its value. { $size }: such as 4.9 KB.
viewer-database-cell-unread = Can’t be read
viewer-database-cell-text = Text, { $size }
viewer-database-cell-binary = Binary, { $size }
