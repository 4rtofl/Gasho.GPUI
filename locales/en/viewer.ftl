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
