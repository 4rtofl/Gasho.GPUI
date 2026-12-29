# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Files
files-new = New file
files-new-tip = Create a new file in this folder
files-edit = Edit
files-edit-tip = Edit this file
files-edit-read-only = Can’t write to this file (read-only)
# Discards the unsaved edits, once asked.
files-stop-editing = Cancel
files-save-tip = Save (Ctrl+S, ⌘S)

## A new file

files-new-name = Name of the new file (it’s created in this folder)
files-create = Create
files-creating = Creating…
files-not-created = Couldn’t create the file.
# Under the name, while it cannot be a file’s.
files-name-missing = Enter a name for the file.
files-name-spaces = A file name can’t start or end with a space.
files-name-not-allowed = This name can’t be used.
files-name-slash = A name can’t have a / in it. To create the file in another folder, open that folder first.
files-name-control = A file name can’t have line breaks or control characters.
files-name-long = The file name is too long.

## The files of a folder

files-empty-folder = This folder is empty.
files-truncated = Showing the first { $count } by name.
# { $time }: a time of day.
files-read-at = Loaded at { $time }
# At the right of a file’s name, why it cannot be opened.
files-outside = Outside folder
files-outside-tip = Can’t open links to outside the session’s folder.
files-broken-link = Broken link
files-cannot-open = Can’t open
# At the right of a file’s name: it is being edited.
files-unsaved = Unsaved

## A file

# { $time }: how long ago, such as 5 minutes ago.
files-changed = Updated { $time }
files-lines = { $count ->
    [one] { $count } line
   *[other] { $count } lines
}
files-crlf = This file’s line breaks are CRLF. They stay CRLF when it’s saved.
files-read-only = Read-only
files-unsaved-changes = Unsaved changes
# { $time }: a time of day.
files-saved = Saved ({ $time })
# Two buttons side by side: the file as it is to look, and as it is written.
files-view = Preview
files-source = Text
files-wrap = Wrap
files-wrap-tip = Wrap long lines
files-too-large = This file is too large to show ({ $size }). Text can be up to 1 MB, and images up to 5 MB.
files-not-text = This isn’t a text file (it’s binary, or its encoding isn’t UTF-8), so it isn’t shown.
files-empty-file = This file is empty.

## The encoding a file is read in (src/ui/files_panel/encoding.rs)

# In the field where the encoding a file is read in is picked, beside names such as Shift_JIS: Gasho tells it itself.
files-encoding-auto = Auto
# Of a file whose text is not UTF-8.
files-view-only = View only
files-view-only-tip = Only files that read correctly as UTF-8 can be edited and saved
# Over "CRLF", for a file that is only looked at.
files-crlf-view-only = This file has CRLF line endings.
# In place of the text, while it is read in the one picked.
files-loading = Loading…
# "The field above" is where the encoding is picked.
files-line-too-long = A line is too long, so the text isn’t shown. If the encoding is wrong, pick another in the field above.
files-not-text-in-encoding = This file can’t be read as text, so it isn’t shown. Try picking another encoding in the field above.

## Saving a file

files-not-saved = Couldn’t save the file.
# The connection was lost while a file was being created or saved.
files-conflict = This file has changed since you started editing (Claude may have changed it). If you overwrite it, those changes are lost.
# The same, as it is said after it was not saved for that.
files-conflict-refused = The file wasn’t saved. It has changed since you started editing (Claude may have changed it). If you overwrite it, those changes are lost.
files-overwrite = Overwrite
files-discard-and-reload = Discard edits and reload
# Questions, which OK and Cancel answer.
files-discard-and-reload-question = Discard your edits and load the file as it is now?
files-discard-question = Discard your unsaved changes and stop editing?
# What Chromium asks before a page with something unsaved is left.
files-leave-title = Leave site?
files-leave-detail = Changes you made may not be saved.
files-leave = Leave
# Whether it is shown as text, and whether its lines wrap.
files-view-not-kept = Couldn’t save how files are shown. { $error }

## A picture

files-image-loading = Loading the image…
# { $type }: such as image/heic.
files-image-format = Can’t show images of this format ({ $type }).
files-image-unreadable = Couldn’t read the image’s data.
files-image-not-decoded = Couldn’t decode the image. { $error }
files-image-not-read = Couldn’t read this as an image, so it isn’t shown.
files-image-too-large = This image is too large to show ({ $size }). Images can be up to 5 MB.
files-image-previous = Previous image (←)
files-image-next = Next image (→)
# On a percentage, such as 50%.
files-image-scale = Zoom
files-image-fit = Fit
files-image-fit-tip = Back to the size at which the whole image fits

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Back to session
files-panel-width-not-kept = Couldn’t save the panel’s width. { $error }
# { $name }: a working server.
files-session-not-found = This session can’t be found. It has ended, or gasho-daemon on { $name } isn’t connected.
files-session-not-found-unnamed = This session can’t be found. It has ended, or gasho-daemon on this working server isn’t connected.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = End shell
files-terminal-opening = Opening…
files-terminal-reopen = Reopen
files-terminal-reconnecting = Reconnecting to the Gasho server…
files-terminal-exited = The shell has ended.
# { $code }: a number, such as 130.
files-terminal-exited-code = The shell has ended (exit code { $code }).
files-terminal-exited-error = The terminal has ended: { $error }
files-terminal-not-opened = Couldn’t open the terminal.
# Why it cannot be opened. { $plugin }: the name of a plugin.
files-terminal-hub-old = This gasho-hub doesn’t support terminals. Update gasho-hub.
files-terminal-not-permitted = { $plugin } doesn’t have permission to open a terminal (permissions in gasho-plugin.json).
files-terminal-server-unknown = This working server isn’t known.
files-terminal-daemon-old = This working server’s gasho-daemon is too old to open a terminal. Update gasho-daemon.
files-terminal-no-session = This session isn’t on the working server.
