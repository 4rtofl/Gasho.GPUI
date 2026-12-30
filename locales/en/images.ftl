# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The images gpui does not read by itself, an AVIF, an ICO, a TIFF and a HEIC (src/ui/more_images/), in the conversation,
### the file panel and the message box.

## Why one is not shown. Those with no full stop also follow a file's name.

images-broken = Couldn’t read the image (it’s damaged, or a kind that isn’t supported)
images-too-large = Not shown because it’s too large (images can be up to 10 MB)
# In the web's app.
images-avif-not-on-web = Can’t be shown in this app (AVIF is for the desktop app only)
images-heic-not-on-web = Can’t be shown in this app (HEIC is for the macOS desktop app only)
# On Linux and Windows.
images-heic-not-on-os = Can’t be shown on this OS (HEIC is for macOS only)
images-avif-not-on-macos = Can’t be shown on this version of macOS (AVIF needs macOS 13 or later)
# { $why }: one of those above, on its own.
images-why = { $why }.
# { $name }: a file's name or path. { $why }: one of those above, on its own.
images-named-why = { $name }: { $why }
images-not-read = Couldn’t read the image.
images-old-daemon = Can’t show this image, because gasho-daemon on this working server is out of date. Update gasho-daemon.

## Beside the size of one that is shown

# The first page of a file that has { $pages }.
images-page = Page 1 of { $pages }
# { $width }, { $height }: its own size.
images-shrunk = Shown smaller (originally { $width } × { $height } px)
images-page-shrunk = Page 1 of { $pages }, shown smaller (originally { $width } × { $height } px)

## The tooltips of one in the conversation. { $note }: one of the three above.

images-sent-tip = { $file } ({ $note }. Click to enlarge)
images-attached-tip = { $file } ({ $note }. Click to show)
