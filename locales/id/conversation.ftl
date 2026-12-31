# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } panggilan alat
conversation-tool-input = Input
conversation-tool-result = Hasil ({ $count } karakter)
conversation-tool-error = Error ({ $count } karakter)
conversation-tool-result-label = Hasil
conversation-tool-no-result = (Belum ada)
conversation-tool-no-output = (Tidak ada output)
conversation-tool-failed = Error
conversation-tools-failed = { $count } error
conversation-subagent = Subagen
conversation-copy = Salin
conversation-copied = Disalin

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Server kerja “{ $server }” sedang offline. Sisanya akan dimuat setelah server kerja terhubung.
conversation-not-loaded = Gagal memuat percakapan: { $error }
conversation-empty = Belum ada pesan
conversation-loading-older = Memuat pesan yang lebih lama…

## Lines of the conversation

conversation-unreadable = Tidak dapat menampilkan baris ini
conversation-interrupted = Dihentikan
conversation-summarized = Percakapan diringkas
conversation-link-disabled = Tautan dinonaktifkan demi keamanan

## What the person sent

conversation-sent = Pesan yang Anda kirim
conversation-image = Gambar
conversation-pending-command = Menunggu dijalankan (setelah pekerjaan selesai)
conversation-pending-running = Sedang berjalan…
conversation-pending-message = Menunggu dikirim (setelah pekerjaan selesai)
conversation-pending-step = Menunggu dikirim (setelah langkah saat ini)

## Files and images

conversation-press-to-show = { $name } (klik untuk melihat)
conversation-press-to-save = { $name } (klik untuk menyimpan)
conversation-press-to-enlarge = { $name } (klik untuk memperbesar)
conversation-files-offline = Server kerja sedang offline, jadi file tidak dapat disimpan.
conversation-media-offline = Server kerja sedang offline, jadi gambar dan video tidak dapat ditampilkan.
conversation-media-files-offline = Server kerja sedang offline, jadi gambar dan video tidak dapat ditampilkan dan file tidak dapat disimpan.
conversation-files-not-sent = Gagal mengirim: { $error }
conversation-no-reason = (tidak ada alasan yang tercatat)
conversation-image-named = Gambar: { $name }
conversation-image-unsupported = { $name }: Format ini tidak dapat ditampilkan ({ $type })
conversation-image-missing = { $name }: Tidak dapat ditampilkan (file mungkin sudah dihapus atau dipindahkan)
conversation-type-unknown = jenis tidak diketahui

## An image over the whole window

conversation-viewer-previous = Sebelumnya (←)
conversation-viewer-next = Berikutnya (→)
conversation-viewer-unsupported = Format ini tidak dapat ditampilkan ({ $type })
conversation-viewer-missing = Tidak dapat ditampilkan (file mungkin sudah dihapus atau dipindahkan)
conversation-viewer-unreadable = Gagal membaca gambar. File mungkin sudah tidak ada, atau server kerja tidak terhubung.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Paskan
conversation-viewer-fit-tip = Paskan seluruh gambar ke tampilan
conversation-subtasks = Pekerjaan yang didelegasikan
conversation-subtask-open = Buka
conversation-subtask-stop = Hentikan
conversation-subtask-stopping = Menghentikan…
conversation-subtask-stop-tip = Menghentikan pekerjaan ini. Percakapannya tetap ada dan dapat dibuka nanti
conversation-subtask-not-stopped = Gagal menghentikan
conversation-subtask-full = Buka layar penuh
conversation-subtasks-given = Tugas yang didelegasikan: { $count }
conversation-subtask-working = Bekerja
conversation-subtask-done = Selesai
conversation-subtask-stopped = Dihentikan
conversation-subtask-unfinished = Tidak selesai
conversation-subtask-not-started = Gagal memulai: { $error }
conversation-subtasks-used = Agen yang diberi tugas
conversation-subtasks-more = { $count } lainnya
