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

## Under the box, how large the pages are shown

viewer-zoom = Zoom level
viewer-zoom-in = Zoom in
viewer-zoom-out = Zoom out
viewer-zoom-width = Fit width
viewer-zoom-width-tip = Fit the width of the pages to the box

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
