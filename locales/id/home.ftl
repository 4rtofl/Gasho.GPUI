# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Beranda
home-server-count = { $count } server kerja
home-session-count = { $count } sesi
home-new-session = Sesi baru
home-reset-order = Reset tata letak
home-reset-order-tip = Mengembalikan petak ke urutan semula
home-order-not-saved = Gagal menyimpan urutan petak. { $error }
home-tile-move = Seret untuk memindahkan (tombol panah juga dapat dipakai)

## The numbers at the top

home-busy = Bekerja
home-waiting = Menunggu Anda
home-idle = Siaga
home-sent = Prompt terkirim
home-tokens = Token
home-names-more = { $names } dan { $count } lagi
home-names-none = Tidak ada
home-last-day = 24 jam terakhir
home-last-day-both = 24 jam terakhir (Claude Code & Codex)
home-last-day-subagents = 24 jam terakhir (termasuk subagen)
home-day-before = Dibandingkan dengan 24 jam sebelumnya
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sesi
home-sessions-none = Belum ada sesi yang dimulai dari Gasho.
home-sessions-loading = Menunggu daftar…
home-start-session = Mulai sesi
home-show-less = Tampilkan lebih sedikit
home-show-all = Tampilkan semua ({ $count })
home-queued = { $count } dalam antrean
home-session-tokens = { $total } token
home-session-tokens-with = Token yang sudah digunakan sesi ini (termasuk subagen)
home-session-tokens-without = Token yang sudah digunakan sesi ini (tidak termasuk subagen)
home-cost = ${ $cost }
home-needs-permission = Permintaan izin
home-needs-answer = Menunggu jawaban
home-waits-for-answer = Menunggu Anda menjawab pertanyaan
home-waits-for-plan = Menunggu Anda menyetujui rencana
home-waits = Menunggu Anda

## The notifications

home-notifications = Notifikasi
home-notifications-count = { " " }({ $count })
home-notifications-spread = Lihat semua
home-notifications-stack = Tumpuk
home-notifications-read = Tandai dibaca
home-notifications-none = Tidak ada notifikasi baru

## The tokens

home-breakdown = Rincian token (24 jam terakhir)
home-breakdown-none = Tidak ada token yang digunakan dalam 24 jam terakhir.
home-tokens-input = Input
home-tokens-output = Output
home-tokens-cache-write = Penulisan cache
home-tokens-cache-read = Pembacaan cache
home-tokens-cache-read-note = Pembacaan cache adalah percakapan sejauh ini yang dibaca ulang setiap kali.
home-heatmap = Heatmap token
home-heatmap-loading = Memuat…
home-heatmap-none = Belum ada token yang digunakan. Setelah sesi yang dimulai dari Gasho menggunakan token, jumlah per harinya muncul di sini.
home-heatmap-outdated = Tidak ada gasho-daemon yang mengirim jumlah token per hari. Perbarui gasho-daemon untuk melihatnya di sini.
home-heatmap-note = Pergantian hari mengikuti waktu Jepang. Subagen disertakan.
home-heatmap-note-both = Pergantian hari mengikuti waktu Jepang. Subagen disertakan untuk Claude Code, tetapi tidak untuk Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = token
home-heatmap-less = Sedikit
home-heatmap-more = Banyak
home-heatmap-best = Terbanyak: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } dalam setahun terakhir
home-heatmap-months = { $total } { $unit } dalam { $count } bulan terakhir
home-heatmap-weeks = { $total } { $unit } dalam { $count } minggu terakhir

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = Mengirim { $count } file
home-did-send-prompt = Mengirim prompt
home-did-what = { $did }: { $what }
home-did-allow = Mengizinkan
home-did-allow-always = Selalu mengizinkan
home-did-deny = Menolak
home-did-answer = Menjawab pertanyaan
home-did-approve = Menyetujui rencana
home-did-revise = Meminta perubahan rencana
home-did-answer-permission = Menjawab permintaan izin
home-did-stop-at-question = Menghentikan agen tanpa menjawab pertanyaan
home-did-stop-at-plan = Menghentikan agen tanpa menyetujui rencana
home-did-screen = Tindakan layar
home-did-screen-times = { $count } tindakan layar
home-did-screen-times-on = { $count } tindakan layar · { $device }
home-did-screen-times-on-others = { $count } tindakan layar · { $device } dan lainnya
home-did-enable-plugin = Mengaktifkan plugin
home-did-disable-plugin = Menonaktifkan plugin
home-did-move-plugin = Mengubah server kerja untuk plugin
home-did-set-plugin = Mengubah pengaturan plugin
home-did-add-plugin = Menambahkan plugin
home-did-update-plugin = Memperbarui plugin
home-did-remove-plugin = Mencopot plugin
home-did-update-daemon = Memperbarui gasho-daemon
home-did-open-terminal = Membuka terminal
home-did-close-terminal = Menutup terminal
home-did-end-terminal = Mengakhiri terminal
home-did-create-folder = Membuat folder
home-did-start = Memulai
home-did-trust-and-start = Memercayai dan memulai
home-did-clone = Meng-clone
home-did-add-repo = Menambahkan repositori
home-did-remove-repo = Mengeluarkan repositori
home-did-create-file = Membuat file
home-did-save-file = Menyimpan file
home-did-interrupt = Menghentikan pekerjaan
home-did-stop-task = Menghentikan tugas di latar belakang
home-did-stop-tasks = Menghentikan semua tugas di latar belakang
home-did-rename = Mengganti nama
home-did-rename-unnamed = Mengganti nama sesi
home-did-fork = Membuat fork
home-did-fork-unnamed = Membuat fork sesi
home-did-delete = Menghapus
home-did-delete-unnamed = Menghapus sesi
home-did-pin = Menyematkan tab
home-did-unpin = Melepas sematan tab
home-did-end-outside = Mengakhiri percakapan di luar Gasho
home-did-delete-worktree = Menghapus worktree
home-did-delete-worktree-force = Menghapus worktree (perubahannya dibuang)
home-operations = Tindakan terbaru
home-operations-none = Belum ada tindakan.
home-operation-of-plugin = Plugin
home-operation-of-ended = Sesi yang sudah berakhir

## The working servers

home-machines = Server kerja
home-machines-none = Belum ada server kerja yang terdaftar.
home-machine-sessions = { $count } sesi
home-machine-can-update = { $facts } (pembaruan tersedia)
home-machine-offline = Offline · Terakhir terhubung { $when }

## The memory

home-memory = Memori
home-memory-caution = Perhatian
home-memory-warning = Peringatan
home-memory-unsupported = Tidak didukung
