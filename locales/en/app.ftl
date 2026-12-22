# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

# The titles say what the Gasho server says in Japanese. { $session }: a session's name.
app-notification-done = { $session } has finished
app-notification-error = { $session } stopped with an error
app-notification-question = { $session } has a question for you
app-notification-plan = { $session } is waiting for you to approve its plan
app-notification-permission = { $session } is waiting for your permission
app-notification-idle = { $session } is ready for input
app-notification-open = Open
