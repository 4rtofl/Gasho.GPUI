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

## A sound

viewer-play = Play
viewer-pause = Pause
# { $why }: one of the texts below.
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
# { $status }: the HTTP status. { $why }: as the Gasho server says it.
viewer-part-refused = Couldn’t read the file ({ $status }).
viewer-part-refused-why = Couldn’t read the file ({ $status }): { $why }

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
