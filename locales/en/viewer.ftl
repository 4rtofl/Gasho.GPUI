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
