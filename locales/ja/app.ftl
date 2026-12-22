# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

# The titles say what the Gasho server says in Japanese. { $session }: a session's name.
app-notification-done = { $session } の応答が終わりました
app-notification-error = { $session } がエラーで止まりました
app-notification-question = { $session } が質問しています
app-notification-plan = { $session } が計画の承認を待っています
app-notification-permission = { $session } が権限の確認を待っています
app-notification-idle = { $session } が入力を待っています
app-notification-open = 開く
