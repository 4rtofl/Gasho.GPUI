# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = Chat baru
chat-today = Hari ini
chat-yesterday = Kemarin
chat-earlier = Lebih lama
chat-none = Belum ada chat.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Halaman bawaan Just Chat tidak tersedia.
chat-connecting = Menunggu terhubung ke server Gasho…
chat-missing = Chat ini tidak ditemukan. Chat sudah dihapus, atau server kerjanya sedang offline.

## The first screen of a new chat

chat-start-with = Chat dengan { $agent }
chat-starting = Memulai…
chat-runs-on = Berjalan di { $server } ·{ " " }
chat-change-server = Ubah di Pengaturan

## The chat open

chat-saving-name = Menyimpan…
chat-rename-tip = Ganti nama
chat-delete-ends = Sesinya juga akan diakhiri.
chat-offline = { $server } sedang offline. Setelah terhubung lagi, Anda dapat melanjutkan percakapan ini.
chat-not-started = Sesi chat ini belum dimulai.
chat-start = Mulai
chat-not-reopened = Gagal membuka kembali percakapan chat ini.
chat-open-again = Coba lagi
chat-start-another = Mulai chat baru
chat-waiting-session = Menunggu sesi…
chat-reopening = Membuka kembali percakapan…
chat-keep-session = Simpan sesi ke daftar

## Why no chat can be started

chat-server-outdated = gasho-daemon di { $server } tidak dapat memulai chat. Perbarui gasho-daemon.
chat-server-part-stopped = Just Chat tidak berjalan di { $server }.
chat-open-plugins = Buka Plugin
chat-server-cannot = Chat tidak dapat dimulai di server kerja ini.
chat-no-server = Tidak ada server kerja yang dapat memulai chat. Perbarui ke gasho-daemon yang mendukung chat.
chat-daemon-cannot = gasho-daemon ini tidak dapat memulai chat.
chat-part-stopped = Bagian daemon Just Chat tidak berjalan.
chat-agent-outdated = gasho-daemon di server kerja ini tidak dapat menjalankan agen ini.
chat-agent-not-installed = Belum terinstal di server kerja ini.
chat-agent-logged-out = Anda perlu login.
chat-agent-cannot = Tidak dapat dijalankan di server kerja ini.
chat-agent-no-chats = gasho-daemon di server kerja ini tidak mendukung chat dengan agen ini.

## What went wrong

chat-unknown-reason = Alasannya tidak diketahui.
chat-no-session-id = ID sesi tidak diterima.
chat-session-missing = Sesi yang dilanjutkan tidak ditemukan.
chat-session-ended = Sesi chat ini sudah diakhiri.
chat-session-not-ended = Gagal mengakhiri sesi: { $error }
chat-session-not-kept = Gagal menyimpan sesi ke daftar chat: { $error }
chat-launched-not-kept = Sesi sudah dimulai, tetapi gagal disimpan ke daftar chat: { $error }
chat-resumed-not-kept = Percakapan sudah dilanjutkan, tetapi gagal disimpan ke daftar chat: { $error }
chat-setting-not-kept = Gagal menyimpan: { $why }
chat-value-not-saved = Nilai gagal disimpan.
chat-answer-unread = Gagal membaca respons Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = Membuat chat
chat-log-attach = Menyimpan sesi chat
chat-log-rename = Mengganti nama chat
chat-log-delete = Menghapus chat

## Just Chat's settings

chat-settings-server = Server kerja
chat-settings-server-note = Chat baru dimulai di server kerja ini. Chat yang sudah ada tetap berjalan di server kerja tempat chat itu dibuat.
chat-settings-offline = { $server } (offline)
