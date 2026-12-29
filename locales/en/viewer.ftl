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
