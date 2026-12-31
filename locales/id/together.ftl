# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Server Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count } server kerja
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } tersedia
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Siap diperbarui: { $names }
# …or does not.
together-summary-can-close = Siap diperbarui: { $names }

## The dialog that asks before the updates start

together-ask-all-to = Perbarui { $count } item ke { $version }?
# Where they do not all go to one version.
together-ask-all = Perbarui { $count } item?
together-ask-together = Semuanya diperbarui bersamaan. Gasho tidak dapat digunakan sampai selesai (1–2 menit). Sesi tetap berjalan.
together-ask-back = Yang tidak berjalan dengan baik dikembalikan ke versi sebelumnya secara otomatis.
# Only when this app is one of them.
together-ask-app-last = Aplikasi ini dibuka kembali paling akhir. Jika ada teks yang belum dikirim, Anda ditanya lebih dulu.
# The last line of the dialog of one card's update.
together-ask-lock = Gasho tidak dapat digunakan sampai selesai.
together-ask-senju = Perbarui gasho-senju di “{ $name }” ke { $version }?
together-ask-senju-does = Menginstal { $version }, beralih ke versi itu, lalu memulai ulang gasho-senju. Jika tidak berhasil, tidak ada yang diubah.
together-ask-senju-meanwhile = Selama dimulai ulang (beberapa detik), sesi tidak dapat mengendalikan Senju ini.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count } prompt sedang menunggu dikirim. Peralihan dilakukan setelah semuanya terkirim. Jika setelah 5 menit masih ada yang menunggu, pembaruan server kerja ini dibatalkan.
together-ask-requests = { $count } permintaan izin sedang menunggu. Setelah dimulai ulang, Anda tidak dapat menjawabnya dari Gasho, jadi jawablah di terminal atau aplikasi resmi.
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Lihat perubahan di GitHub
together-ask-run = Perbarui

## The panel over the whole window while the updates run

together-lock-title = Memperbarui { $count } item
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Memperbarui { $name }
# …or does not.
together-lock-title-one-close = Memperbarui { $name }
together-lock-sub = Gasho tidak dapat digunakan sampai selesai. Sesi tetap berjalan.
together-lock-leaving = Membuka kembali dengan { $version }…
together-lock-failed = Ada yang gagal diperbarui ke { $version }
together-lock-failed-sub = { $count } masih di versi sebelumnya
together-lock-ready = { $version } sudah siap
together-lock-ready-sub = Jika aplikasi dibuka kembali, teks yang belum dikirim akan hilang.
together-lock-ready-sub-files = Jika aplikasi dibuka kembali, teks yang belum dikirim dan perubahan file yang belum disimpan akan hilang.
together-lock-done = Diperbarui ke { $version }
together-lock-later = Nanti
together-lock-reopen = Buka kembali
together-lock-close = Tutup

## A line of the panel: the step one update is at

together-step-starting = Memulai pembaruan
together-step-install = Menginstal versi baru
together-step-check = Memeriksa apakah versi baru dapat dijalankan
together-step-check-hub = Memeriksa apakah versi baru dapat dijalankan dan membuka database
together-step-wait = Menunggu prompt dalam antrean dikirim
together-step-drain = Menunggu perintah yang sedang diproses selesai
together-step-restart = Beralih versi dan memulai ulang
together-step-restart-hub = Beralih versi dan memulai ulang
together-step-trial = Menguji versi baru
# A step this version of the app does not know.
together-step-other = Sedang diproses
together-step-download = Mengunduh { $version } ({ $percent }%)
together-step-checking = Memeriksa { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Menunggu pembaruan lain selesai
together-step-ready = { $version } sudah siap
together-step-leaving = Membuka kembali dengan { $version }…
together-step-done = Sudah diperbarui

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Gagal memperbarui ke { $version } ({ $error }). Tidak ada yang diubah.
together-failed-plain = Gagal memperbarui ke { $version }. Tidak ada yang diubah.
together-rolled-back = { $from } gagal dijalankan, jadi { $to } dikembalikan secara otomatis.
together-timed-out = Pembaruan ke { $version } belum selesai setelah 10 menit, jadi Gasho berhenti menunggu.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Gagal memulai pembaruan ke { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } kini tersedia. Perbarui sekali lagi.
together-not-answered = Tidak ada respons.
together-gone = Gagal memperbarui karena pendaftarannya dibatalkan.

## A Senju's card

# In its 「…」.
together-senju-update = Perbarui ke { $version }
together-senju-cannot = Tidak dapat diperbarui dari Gasho.
