# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Laman utama
home-server-count = { $count } pelayan kerja
home-session-count = { $count } sesi
home-new-session = Sesi baharu
home-reset-order = Tetapkan semula susunan
home-reset-order-tip = Mengembalikan jubin kepada susunan asal
home-order-not-saved = Tidak dapat menyimpan susunan jubin. { $error }
home-tile-move = Seret untuk memindahkan (kekunci anak panah juga boleh digunakan)

## The numbers at the top

home-busy = Bekerja
home-waiting = Menunggu anda
home-idle = Bersedia
home-sent = Gesaan dihantar
home-tokens = Token
home-names-more = { $names } dan { $count } lagi
home-names-none = Tiada
home-last-day = 24 jam terakhir
home-last-day-both = 24 jam terakhir (Claude Code + Codex)
home-last-day-subagents = 24 jam terakhir (dengan subejen)
home-day-before = Berbanding 24 jam sebelumnya
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sesi
home-sessions-none = Belum ada sesi yang dimulakan daripada Gasho.
home-sessions-loading = Menunggu senarai…
home-start-session = Mulakan sesi
home-show-less = Tunjukkan kurang
home-show-all = Tunjukkan semua ({ $count })
home-queued = { $count } dalam baris gilir
home-session-tokens = { $total } token
home-session-tokens-with = Token yang digunakan oleh sesi ini setakat ini (termasuk subejen)
home-session-tokens-without = Token yang digunakan oleh sesi ini setakat ini (tidak termasuk subejen)
home-cost = ${ $cost }
home-needs-permission = Permintaan kebenaran
home-needs-answer = Menunggu jawapan
home-waits-for-answer = Menunggu anda menjawab soalan
home-waits-for-plan = Menunggu anda meluluskan rancangan
home-waits = Menunggu anda

## The notifications

home-notifications = Pemberitahuan
home-notifications-count = { " " }({ $count })
home-notifications-spread = Lihat semua
home-notifications-stack = Tindan
home-notifications-read = Semua dibaca
home-notifications-none = Tiada pemberitahuan baharu

## The tokens

home-breakdown = Pecahan token (24 jam terakhir)
home-breakdown-none = Tiada token digunakan dalam 24 jam terakhir.
home-tokens-input = Input
home-tokens-output = Output
home-tokens-cache-write = Penulisan cache
home-tokens-cache-read = Pembacaan cache
home-tokens-cache-read-note = Pembacaan cache ialah perbualan setakat itu yang dibaca semula setiap kali.
home-heatmap = Peta haba token
home-heatmap-loading = Memuatkan…
home-heatmap-none = Belum ada token digunakan. Apabila sesi yang dimulakan daripada Gasho menggunakannya, jumlah bagi setiap hari akan muncul di sini.
home-heatmap-outdated = Tiada gasho-daemon yang menghantar jumlah token harian. Kemas kini gasho-daemon untuk melihatnya di sini.
home-heatmap-note = Hari dikira mengikut waktu Jepun. Subejen disertakan.
home-heatmap-note-both = Hari dikira mengikut waktu Jepun. Subejen disertakan untuk Claude Code, tetapi tidak untuk Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = token
home-heatmap-less = Kurang
home-heatmap-more = Lebih
home-heatmap-best = Tertinggi: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } dalam 1 tahun terakhir
home-heatmap-months = { $total } { $unit } dalam { $count } bulan terakhir
home-heatmap-weeks = { $total } { $unit } dalam { $count } minggu terakhir

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count } fail dihantar
home-did-send-prompt = Gesaan dihantar
home-did-what = { $did }: { $what }
home-did-allow = Dibenarkan
home-did-allow-always = Sentiasa dibenarkan
home-did-deny = Ditolak
home-did-answer = Soalan dijawab
home-did-approve = Rancangan diluluskan
home-did-revise = Perubahan pada rancangan diminta
home-did-answer-permission = Permintaan kebenaran dijawab
home-did-stop-at-question = Dihentikan tanpa menjawab soalan
home-did-stop-at-plan = Dihentikan tanpa meluluskan rancangan
home-did-screen = Tindakan skrin
home-did-screen-times = { $count } tindakan skrin
home-did-screen-times-on = { $count } tindakan skrin · { $device }
home-did-screen-times-on-others = { $count } tindakan skrin · { $device } dan lain-lain
home-did-enable-plugin = Pemalam didayakan
home-did-disable-plugin = Pemalam dilumpuhkan
home-did-move-plugin = Pelayan kerja untuk pemalam ditukar
home-did-set-plugin = Tetapan pemalam ditukar
home-did-add-plugin = Pemalam ditambah
home-did-update-plugin = Pemalam dikemas kini
home-did-remove-plugin = Pemalam dialih keluar
home-did-update-daemon = gasho-daemon dikemas kini
home-did-open-terminal = Terminal dibuka
home-did-close-terminal = Terminal ditutup
home-did-end-terminal = Terminal ditamatkan
home-did-create-folder = Folder dicipta
home-did-start = Dimulakan
home-did-trust-and-start = Dipercayai dan dimulakan
home-did-clone = Diklon
home-did-add-repo = Repositori ditambah
home-did-remove-repo = Repositori dialih keluar
home-did-create-file = Fail dicipta
home-did-save-file = Fail disimpan
home-did-interrupt = Kerja dihentikan
home-did-stop-task = Tugas latar belakang dihentikan
home-did-stop-tasks = Semua tugas latar belakang dihentikan
home-did-rename = Nama ditukar
home-did-rename-unnamed = Nama sesi ditukar
home-did-fork = Fork dibuat
home-did-fork-unnamed = Fork sesi dibuat
home-did-delete = Dipadamkan
home-did-delete-unnamed = Sesi dipadamkan
home-did-pin = Tab disemat
home-did-unpin = Tab dinyahsemat
home-did-end-outside = Perbualan di luar Gasho ditamatkan
home-did-delete-worktree = Worktree dipadamkan
home-did-delete-worktree-force = Worktree dipadamkan (perubahannya dibuang)
home-operations = Tindakan terkini
home-operations-none = Belum ada tindakan.
home-operation-of-plugin = Pemalam
home-operation-of-ended = Sesi yang telah tamat

## The working servers

home-machines = Pelayan kerja
home-machines-none = Tiada pelayan kerja didaftarkan.
home-machine-sessions = { $count } sesi
home-machine-can-update = { $facts } (kemas kini tersedia)
home-machine-offline = Luar talian · Terakhir disambungkan { $when }

## The memory

home-memory = Memori
home-memory-caution = Perhatian
home-memory-warning = Amaran
home-memory-unsupported = Tidak disokong
