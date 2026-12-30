# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Pelayan Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count } pelayan kerja
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } sudah tersedia
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Sedia dikemas kini: { $names }
# …or does not.
together-summary-can-close = Sedia dikemas kini: { $names }

## The dialog that asks before the updates start

together-ask-all-to = Kemas kini { $count } item kepada { $version }?
# Where they do not all go to one version.
together-ask-all = Kemas kini { $count } item?
together-ask-together = Semuanya dikemas kini serentak. Gasho tidak boleh digunakan sehingga selesai (1–2 minit). Sesi terus berjalan.
together-ask-back = Mana-mana yang tidak dapat dimulakan dengan betul dikembalikan kepada versi sebelumnya secara automatik.
# Only when this app is one of them.
together-ask-app-last = Aplikasi ini dibuka semula paling akhir. Jika ada teks yang belum dihantar, anda akan ditanya terlebih dahulu.
# The last line of the dialog of one card's update.
together-ask-lock = Gasho tidak boleh digunakan sehingga selesai.
together-ask-senju = Kemas kini gasho-senju pada “{ $name }” kepada { $version }?
together-ask-senju-does = Memasang { $version }, bertukar kepadanya, kemudian memulakan semula gasho-senju. Jika tidak berjaya, tiada apa-apa yang diubah.
together-ask-senju-meanwhile = Semasa dimulakan semula (beberapa saat), sesi tidak boleh mengawal Senju ini.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count } gesaan menunggu untuk dihantar. Pertukaran versi dibuat setelah semuanya dihantar. Jika masih ada yang menunggu selepas 5 minit, kemas kini pelayan kerja ini dibatalkan.
together-ask-requests = { $count } permintaan kebenaran sedang menunggu. Selepas dimulakan semula, anda tidak boleh menjawabnya daripada Gasho, jadi jawab dalam terminal atau aplikasi rasmi.
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Lihat perubahan di GitHub
together-ask-run = Kemas kini

## The panel over the whole window while the updates run

together-lock-title = Mengemas kini { $count } item
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Mengemas kini { $name }
# …or does not.
together-lock-title-one-close = Mengemas kini { $name }
together-lock-sub = Gasho tidak boleh digunakan sehingga selesai. Sesi terus berjalan.
together-lock-leaving = Membuka semula dengan versi { $version }…
together-lock-failed = Ada yang tidak dapat dikemas kini kepada { $version }
together-lock-failed-sub = { $count } masih menggunakan versi sebelumnya
together-lock-ready = Versi { $version } sudah sedia
together-lock-ready-sub = Jika anda membuka semula aplikasi, teks yang belum dihantar akan hilang.
together-lock-ready-sub-files = Jika anda membuka semula aplikasi, teks yang belum dihantar dan perubahan fail yang belum disimpan akan hilang.
together-lock-done = Dikemas kini kepada { $version }
together-lock-later = Kemudian
together-lock-reopen = Buka semula
together-lock-close = Tutup

## A line of the panel: the step one update is at

together-step-starting = Memulakan kemas kini
together-step-install = Memasang versi baharu
together-step-check = Menyemak sama ada versi itu boleh dimulakan
together-step-check-hub = Menyemak sama ada versi itu boleh dimulakan dan membuka pangkalan data
together-step-wait = Menunggu gesaan dalam baris gilir dihantar
together-step-drain = Menunggu perintah yang sedang berjalan selesai
together-step-restart = Bertukar versi dan memulakan semula
together-step-restart-hub = Bertukar versi dan memulakan semula
together-step-trial = Mencuba versi baharu
# A step this version of the app does not know.
together-step-other = Sedang berjalan
together-step-download = Memuat turun versi { $version } ({ $percent }%)
together-step-checking = Menyemak versi { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Menunggu kemas kini lain selesai
together-step-ready = Versi { $version } sudah sedia
together-step-leaving = Membuka semula dengan versi { $version }…
together-step-done = Sudah dikemas kini

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Tidak dapat mengemas kini kepada { $version } ({ $error }). Tiada apa-apa yang diubah.
together-failed-plain = Tidak dapat mengemas kini kepada { $version }. Tiada apa-apa yang diubah.
together-rolled-back = { $from } tidak dapat dimulakan, jadi { $to } dikembalikan secara automatik.
together-timed-out = Kemas kini kepada { $version } belum selesai selepas 10 minit, jadi Gasho berhenti menunggu.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Tidak dapat memulakan kemas kini kepada { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = Versi { $version } kini tersedia. Kemas kini sekali lagi.
together-not-answered = Tiada respons diterima.
together-gone = Tidak dapat mengemas kini kerana telah dinyahdaftar.

## A Senju's card

# In its 「…」.
together-senju-update = Kemas kini kepada { $version }
together-senju-cannot = Tidak boleh dikemas kini daripada Gasho.
