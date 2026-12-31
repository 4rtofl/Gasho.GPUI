# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } panggilan alat
conversation-tool-input = Input
conversation-tool-result = Hasil ({ $count } aksara)
conversation-tool-error = Ralat ({ $count } aksara)
conversation-tool-result-label = Hasil
conversation-tool-no-result = (Belum ada)
conversation-tool-no-output = (Tiada output)
conversation-tool-failed = Ralat
conversation-tools-failed = { $count } ralat
conversation-subagent = Subejen
conversation-copy = Salin
conversation-copied = Disalin

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = Pelayan kerja “{ $server }” berada di luar talian. Selebihnya akan dimuatkan setelah pelayan disambungkan.
conversation-not-loaded = Tidak dapat memuatkan perbualan: { $error }
conversation-empty = Belum ada mesej
conversation-loading-older = Memuatkan mesej terdahulu…

## Lines of the conversation

conversation-unreadable = Tidak dapat memaparkan baris ini
conversation-interrupted = Dihentikan
conversation-summarized = Perbualan telah diringkaskan
conversation-link-disabled = Pautan dimatikan demi keselamatan

## What the person sent

conversation-sent = Mesej yang anda hantar
conversation-image = Imej
conversation-pending-command = Menunggu untuk dijalankan (setelah kerja selesai)
conversation-pending-running = Berjalan…
conversation-pending-message = Menunggu untuk dihantar (setelah kerja selesai)
conversation-pending-step = Menunggu untuk dihantar (selepas langkah semasa)

## Files and images

conversation-press-to-show = { $name } (klik untuk melihat)
conversation-press-to-save = { $name } (klik untuk menyimpan)
conversation-press-to-enlarge = { $name } (klik untuk membesarkan)
conversation-files-offline = Pelayan kerja berada di luar talian, jadi fail tidak dapat disimpan.
conversation-media-offline = Pelayan kerja berada di luar talian, jadi imej dan video tidak dapat dipaparkan.
conversation-media-files-offline = Pelayan kerja berada di luar talian, jadi imej dan video tidak dapat dipaparkan dan fail tidak dapat disimpan.
conversation-files-not-sent = Tidak dapat menghantar: { $error }
conversation-no-reason = (tiada sebab direkodkan)
conversation-image-named = Imej: { $name }
conversation-image-unsupported = { $name }: Format ini tidak dapat dipaparkan ({ $type })
conversation-image-missing = { $name }: Tidak dapat dipaparkan (fail mungkin telah dipadamkan atau dipindahkan)
conversation-type-unknown = jenis tidak diketahui

## An image over the whole window

conversation-viewer-previous = Sebelumnya (←)
conversation-viewer-next = Seterusnya (→)
conversation-viewer-unsupported = Format ini tidak dapat dipaparkan ({ $type })
conversation-viewer-missing = Tidak dapat dipaparkan (fail mungkin telah dipadamkan atau dipindahkan)
conversation-viewer-unreadable = Tidak dapat membaca imej. Fail mungkin sudah tiada, atau pelayan kerja mungkin tidak disambungkan.
conversation-viewer-scale = Zum
conversation-viewer-fit = Muat skrin
conversation-viewer-fit-tip = Kembali kepada saiz yang memuatkan keseluruhan imej
conversation-subtasks = Kerja yang diagihkan
conversation-subtask-open = Buka
conversation-subtask-stop = Hentikan
conversation-subtask-stopping = Menghentikan…
conversation-subtask-stop-tip = Menghentikan kerja ini. Perbualannya kekal dan boleh dibuka kemudian
conversation-subtask-not-stopped = Tidak dapat menghentikannya
conversation-subtask-full = Buka skrin penuh
conversation-subtasks-given = Tugas yang diagihkan: { $count }
conversation-subtask-working = Bekerja
conversation-subtask-done = Selesai
conversation-subtask-stopped = Dihentikan
conversation-subtask-unfinished = Tidak selesai
conversation-subtask-not-started = Tidak dapat dimulakan: { $error }
conversation-subtasks-used = Ejen yang diagihkan kerja
conversation-subtasks-more = { $count } lagi
