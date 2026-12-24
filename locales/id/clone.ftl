# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Mulai sesi baru
clone-launch-note = Memulai sesi di server kerja. Anda dapat mengetik ke sesi itu dari Gasho.
clone-launch-note-claude = Menjalankan { $command } di server kerja. Anda dapat mengetik ke sesi itu dari Gasho, dan juga menggunakannya dari aplikasi resmi.
clone-launch-no-server = Tidak ada server kerja yang dapat memulai sesi. Diperlukan server kerja yang terhubung dan dapat membuka terminal untuk sesi (lihat baris tentang terminal di gasho-daemon doctor).
clone-launch-server = Server kerja
clone-launch-name = Nama (opsional)
clone-launch-name-claude = Nama (opsional, muncul di aplikasi resmi)
clone-launch-name-by-codex = Jika kosong, dinamai oleh Codex
clone-launch-name-by-message = Jika kosong, dari pesan pertama
clone-launch-name-example = Contoh: Riset Bobert
clone-launch-agent = Agen
clone-launch-account-default = { $name } (default)
clone-launch-other-folder = Masukkan folder lain…
clone-launch-folder-example = /home/rg/repos/… (path absolut)
clone-launch-folders-note = Daftar ini berisi folder yang dipercayai Claude Code beserta folder induknya. Jika Claude Code belum memercayai suatu folder, Anda ditanya dahulu apakah akan memercayainya sebelum sesi dimulai di sana.
clone-launch-folders-note-old = Daftar ini berisi folder yang sudah dipercayai Claude Code. Untuk menggunakan folder lain, jalankan claude sekali di folder itu lewat terminal, lalu percayai.
clone-launch-start = Mulai
clone-launch-starting = Memulai… (maksimal 30 detik)
clone-launch-started = Sesi dimulai.
clone-launch-open = Buka sesi

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Perbarui gasho-daemon di { $server } ke 0.10.0 atau yang lebih baru untuk membuat folder dan meng-clone repositori.
clone-launch-new-folder = Folder baru
clone-launch-from-github = Clone dari GitHub
clone-launch-new-folder-name = Nama folder yang akan dibuat di dalam folder terpilih
clone-launch-make = Buat
clone-launch-making = Membuat…
clone-launch-made = Folder dibuat dan dipilih
clone-launch-not-made = Gagal membuat folder.
clone-launch-repo = Repositori (owner/name atau URL GitHub)
clone-launch-repo-example = Contoh: owner/repo
clone-launch-clone-name = Nama folder (opsional; jika kosong, nama repositori digunakan)
clone-launch-clone-name-empty = Masukkan nama folder tujuan clone.
clone-launch-clone-note = Menjalankan { $command } dengan GitHub CLI di { $server }. gh harus sudah login. Repositori besar memerlukan beberapa menit.
clone-launch-clone = Clone
clone-launch-cloning = Meng-clone…
clone-launch-cloned = { $repo } sudah di-clone
clone-launch-pick-made = Gunakan folder ini

## Claude Code's question whether to trust the folder

clone-trust-title = Folder ini belum dipercayai Claude Code
clone-trust-note = Jika Anda memercayainya, Claude Code dapat membaca dan menulis file di folder ini serta menjalankan perintah. Pengaturan di dalam folder juga digunakan (seperti izin dan hooks di .claude/settings.json). Percayai hanya folder yang Anda buat sendiri dan repositori yang Anda kenal baik. Claude Code mengingat pilihan Anda, jadi Anda tidak akan ditanya lagi.
clone-trust-warnings = Peringatan dari Claude Code
clone-trust-mcp = Jika .mcp.json di folder ini berisi server MCP, Gasho tidak mengaktifkannya (sesi dimulai dengan server itu nonaktif).
clone-trust-start = Percayai dan mulai

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Masukkan nama folder.
clone-folder-name-spaces = Nama folder tidak boleh diawali atau diakhiri dengan spasi.
clone-folder-name-reserved = Nama ini tidak dapat digunakan.
clone-folder-name-slash = Nama folder tidak boleh berisi /.
clone-folder-name-control = Nama folder tidak boleh berisi jeda baris atau karakter kontrol.
clone-folder-name-dash = Nama tidak boleh diawali dengan “-”.
clone-folder-name-long = Nama folder terlalu panjang.
clone-repo-empty = Masukkan repositori yang akan di-clone.
clone-repo-long = Nama atau URL repositori terlalu panjang.
clone-repo-form = Masukkan repositori sebagai “owner/name” atau URL GitHub-nya.
clone-parent-empty = Masukkan folder tujuan clone.
clone-parent-not-absolute = Masukkan path absolut folder tujuan clone.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repositori yang akan di-clone (owner/name atau URL)
clone-search-place = Cari folder, atau ketik path yang diawali /
clone-search-name = Nama folder
clone-step-repo = Repositori
clone-step-place = Lokasi
clone-step-name = Nama
clone-step-clone = Clone
clone-status-cloning = Meng-clone
clone-status-registering = Menambahkan ke bar samping
clone-status-done = Selesai
clone-status-not-registered = Gagal menambahkan

## Its list where no working server can clone

clone-no-server = Tidak ada server kerja yang dapat meng-clone
clone-no-server-note = Diperlukan server kerja yang terhubung dengan gasho-daemon 0.10.0 atau yang lebih baru.
clone-servers = Server kerja
clone-server-old = gasho-daemon lebih lama dari 0.10.0

## Its list of the repositories

clone-repos-mine = Repositori GitHub Anda
clone-repos-loading = Memuat
clone-repos-matching = Repositori yang cocok
clone-repos-no-match = Tidak ada repositori yang cocok. Ketik owner/name atau URL untuk langsung meng-clone-nya.
clone-repos-failed = Gagal mengambil repositori Anda
clone-repos-failed-hint = Ketik owner/name atau URL untuk langsung meng-clone-nya.
clone-repo-typed = Di-clone persis seperti yang Anda ketik

## Its list of the folders to clone into

clone-place-typed = Folder yang Anda ketik
clone-place-repos = Berisi { $count } repositori yang Anda tambahkan
clone-place-holder = Berisi { $count } folder tepercaya
clone-place-trusted = Dipercayai Claude Code
clone-place-no-match = Tidak ada folder yang cocok. Ketik path yang diawali / untuk meng-clone ke folder itu.
clone-place-server-offline = Sedang offline, jadi tidak dapat meng-clone sekarang
clone-place-server-old = Tidak dapat meng-clone sekarang: gasho-daemon lebih lama dari 0.10.0

## Its folder's name

clone-name-at = Clone ke
clone-name-does = Meng-clone { $repo } ke { $server }
clone-name-taken = Folder ini sudah ada. Gunakan nama lain.
clone-name-server-offline = Tidak dapat meng-clone di { $server } sekarang karena sedang offline. Pilih lokasi lain.
clone-name-server-old = Tidak dapat meng-clone di { $server } sekarang karena gasho-daemon-nya lebih lama dari 0.10.0. Pilih lokasi lain.

## The clone as it goes, and how it ended

clone-stage-register = Tambahkan ke bar samping
clone-stage-wait = Repositori besar dapat memerlukan waktu hingga 10 menit. Dialog ini tidak dapat ditutup sebelum selesai.
clone-done-start = Mulai sesi di sini
clone-failed = Gagal meng-clone
clone-failed-unknown = Gagal meng-clone.
clone-failed-again = Pilih repositori lain
clone-not-registered = Berhasil di-clone, tetapi gagal ditambahkan
clone-not-registered-unknown = Penyebabnya tidak diketahui.
clone-not-registered-again = Coba tambahkan lagi

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Repositori mungkin belum di-clone
clone-lost-cloning-hub = Koneksi ke server Gasho terputus saat meng-clone. Proses clone mungkin masih berjalan di server kerja.
clone-lost-cloning-server = Koneksi server kerja ke server Gasho terputus saat meng-clone. Proses clone mungkin masih berjalan di sana.
clone-lost-cloning-hint = Folder ini akan ada setelah proses clone selesai. { $register }
clone-lost-cloning-server-hint = Folder ini akan ada setelah proses clone selesai. Tunggu hingga server kerja terhubung lagi. { $register }
clone-lost-registering = Berhasil di-clone, tetapi mungkin belum ditambahkan
clone-lost-registering-hub = Koneksi ke server Gasho terputus saat menambahkannya.
clone-lost-registering-server = Koneksi server kerja ke server Gasho terputus saat menambahkannya.
clone-lost-registering-hint = Tidak muncul di daftar bar samping? { $register }
clone-lost-registering-server-hint = Masih tidak muncul di daftar bar samping setelah server kerja terhubung lagi? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Folder dibuat: { $path }
clone-left-folder-not-made = Gagal membuat folder: { $why }
clone-left-cloned = Berhasil di-clone: { $path }
clone-left-not-cloned = Gagal meng-clone: { $why }
clone-left-needs-trust = Claude Code menanyakan apakah Anda memercayai folder ini. Mulai sesi lagi untuk menjawab.

## The panel that adds a repository, beside the worktrees' title

clone-add = Tambah repositori
clone-add-search = Cari, atau ketik path yang diawali /
clone-add-from-github = Clone dari GitHub…
clone-add-offered = Repositori yang dapat ditambahkan
clone-add-typed = Folder yang Anda ketik
clone-add-unreadable = Repositori yang tidak dapat dibaca
clone-add-unregister = Keluarkan
clone-add-done = Ditambahkan
clone-add-start = Mulai sesi
clone-add-registered = Sudah ditambahkan
clone-add-failed = Gagal menambahkan.
clone-add-refused = Menambahkan { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Tidak ada server kerja.
clone-add-none-connected = Tidak ada server kerja yang terhubung.
clone-add-server-offline = { $server } sedang offline. Anda dapat menambahkan repositori setelah server kerja ini terhubung.
clone-add-server-old = gasho-daemon di { $server } sudah usang, jadi tidak dapat menambahkan repositori. Perbarui gasho-daemon.
clone-add-offers-old = gasho-daemon di { $server } sudah usang, jadi tidak dapat menyarankan repositori. Perbarui gasho-daemon untuk melihat saran.
clone-add-no-match =
    Tidak ada repositori yang cocok.
    Ketik path yang diawali / untuk menambahkan folder yang tidak ada di daftar.
clone-add-none-trusted =
    Tidak ada repositori Git di folder yang dipercayai Claude Code.
    Ketik path yang diawali / untuk menambahkan folder lain.
clone-add-all-registered =
    Semua repositori yang ditemukan sudah ditambahkan.
    Ketik path yang diawali / untuk menambahkan folder lain.

## The sidebar's list while it is empty

clone-add-none-yet = Belum ada repositori.
clone-add-none-shown = Tidak ada repositori untuk ditampilkan.
