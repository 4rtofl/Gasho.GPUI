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
