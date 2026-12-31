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
