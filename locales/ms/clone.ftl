# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Mulakan sesi baharu
clone-launch-note = Memulakan sesi pada pelayan kerja. Anda boleh memasukkan input daripada Gasho.
clone-launch-note-claude = Memulakan { $command } pada pelayan kerja. Anda boleh memasukkan input daripada Gasho, dan mengendalikan sesi ini daripada aplikasi rasmi juga.
clone-launch-no-server = Tiada pelayan kerja yang boleh memulakan sesi. Anda memerlukan pelayan kerja yang disambungkan dan boleh membuka terminal untuk sesi (lihat baris tentang terminal dalam gasho-daemon doctor).
clone-launch-server = Pelayan kerja
clone-launch-name = Nama (pilihan)
clone-launch-name-claude = Nama (pilihan, muncul di aplikasi rasmi)
clone-launch-name-by-codex = Jika kosong, Codex beri nama
clone-launch-name-by-message = Jika kosong, guna mesej pertama
clone-launch-name-example = Contoh: Kajian Bobert
clone-launch-agent = Ejen
clone-launch-account-default = { $name } (lalai)
clone-launch-other-folder = Masukkan folder lain…
clone-launch-folder-example = /home/rg/repos/… (laluan mutlak)
clone-launch-folders-note = Senarai ini mengandungi folder yang dipercayai oleh Claude Code dan folder induknya. Jika Claude Code belum mempercayai sesuatu folder, anda akan ditanya sama ada mahu mempercayainya sebelum sesi dimulakan di situ.
clone-launch-folders-note-old = Senarai ini mengandungi folder yang sudah dipercayai oleh Claude Code. Untuk menggunakan folder lain, mulakan claude di situ sekali dalam terminal dan percayai folder itu.
clone-launch-start = Mulakan
clone-launch-starting = Memulakan… (hingga 30 saat)
clone-launch-started = Sesi telah dimulakan.
clone-launch-open = Buka sesi

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Kemas kini gasho-daemon pada { $server } kepada 0.10.0 atau lebih baharu untuk mencipta folder dan mengklon repositori.
clone-launch-new-folder = Folder baharu
clone-launch-from-github = Klon daripada GitHub
clone-launch-new-folder-name = Nama folder untuk dicipta dalam folder yang dipilih
clone-launch-make = Cipta
clone-launch-making = Mencipta…
clone-launch-made = Folder telah dicipta dan dipilih
clone-launch-not-made = Tidak dapat mencipta folder.
clone-launch-repo = Repositori (owner/name atau URL GitHub)
clone-launch-repo-example = Contoh: owner/repo
clone-launch-clone-name = Nama folder (pilihan; jika kosong, nama repositori digunakan)
clone-launch-clone-name-empty = Masukkan nama folder tempat repositori akan diklon.
clone-launch-clone-note = Menjalankan { $command } dengan GitHub CLI pada { $server }. Anda perlu log masuk ke gh terlebih dahulu. Repositori yang besar mengambil masa beberapa minit.
clone-launch-clone = Klon
clone-launch-cloning = Mengklon…
clone-launch-cloned = { $repo } telah diklon
clone-launch-pick-made = Gunakan folder ini

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code belum mempercayai folder ini
clone-trust-note = Jika anda mempercayainya, Claude Code boleh membaca dan menulis fail dalam folder ini serta menjalankan perintah. Tetapan dalam folder ini juga digunakan (seperti kebenaran dan hook dalam .claude/settings.json). Percayai hanya folder yang anda cipta sendiri dan repositori yang benar-benar anda kenali. Claude Code akan mengingati pilihan anda, dan anda tidak akan ditanya lagi.
clone-trust-warnings = Amaran daripada Claude Code
clone-trust-mcp = Jika .mcp.json dalam folder ini mempunyai pelayan MCP, Gasho tidak mendayakannya (sesi dimulakan dengan pelayan itu dimatikan).
clone-trust-start = Percaya dan mulakan

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Masukkan nama folder.
clone-folder-name-spaces = Nama folder tidak boleh bermula atau berakhir dengan ruang.
clone-folder-name-reserved = Nama ini tidak boleh digunakan.
clone-folder-name-slash = Nama folder tidak boleh mengandungi /.
clone-folder-name-control = Nama folder tidak boleh mengandungi pemisah baris atau aksara kawalan.
clone-folder-name-dash = Nama tidak boleh bermula dengan “-”.
clone-folder-name-long = Nama folder terlalu panjang.
clone-repo-empty = Masukkan repositori untuk diklon.
clone-repo-long = Nama atau URL repositori terlalu panjang.
clone-repo-form = Masukkan repositori sebagai “owner/name” atau URL GitHub repositori itu.
clone-parent-empty = Masukkan folder tempat repositori akan diklon.
clone-parent-not-absolute = Masukkan laluan mutlak folder tempat repositori akan diklon.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repositori untuk diklon (owner/name atau URL)
clone-search-place = Cari folder, atau taip laluan dari /
clone-search-name = Nama folder
clone-step-repo = Repositori
clone-step-place = Lokasi
clone-step-name = Nama
clone-step-clone = Klon
clone-status-cloning = Mengklon
clone-status-registering = Menambah ke bar sisi
clone-status-done = Selesai
clone-status-not-registered = Tidak dapat menambahnya

## Its list where no working server can clone

clone-no-server = Tiada pelayan kerja yang boleh mengklon
clone-no-server-note = Anda memerlukan pelayan kerja yang disambungkan dengan gasho-daemon 0.10.0 atau lebih baharu.
clone-servers = Pelayan kerja
clone-server-old = gasho-daemon lebih lama daripada 0.10.0

## Its list of the repositories

clone-repos-mine = Repositori GitHub anda
clone-repos-loading = Memuatkan
clone-repos-matching = Repositori yang sepadan
clone-repos-no-match = Tiada repositori yang sepadan. Taip owner/name atau URL untuk mengklonnya terus.
clone-repos-failed = Tidak dapat mendapatkan repositori anda
clone-repos-failed-hint = Taip owner/name atau URL untuk mengklonnya terus.
clone-repo-typed = Mengklon tepat seperti yang anda taip

## Its list of the folders to clone into

clone-place-typed = Folder yang anda taip
clone-place-repos = Ada { $count } repositori yang anda tambah
clone-place-holder = Ada { $count } folder yang dipercayai
clone-place-trusted = Dipercayai oleh Claude Code
clone-place-no-match = Tiada folder yang sepadan. Taip laluan yang bermula dengan / untuk mengklon ke dalam folder itu.
clone-place-server-offline = Luar talian, jadi tidak boleh mengklon sekarang
clone-place-server-old = Tidak boleh mengklon sekarang: gasho-daemon lebih lama daripada 0.10.0

## Its folder's name

clone-name-at = Klon ke
clone-name-does = Mengklon { $repo } ke { $server }
clone-name-taken = Folder ini sudah wujud. Gunakan nama lain.
clone-name-server-offline = Tidak boleh mengklon pada { $server } sekarang kerana pelayan ini berada di luar talian. Pilih lokasi lain.
clone-name-server-old = Tidak boleh mengklon pada { $server } sekarang kerana gasho-daemon padanya lebih lama daripada 0.10.0. Pilih lokasi lain.

## The clone as it goes, and how it ended

clone-stage-register = Tambah ke bar sisi
clone-stage-wait = Repositori yang besar boleh mengambil masa hingga 10 minit. Anda tidak boleh menutup skrin ini sehingga selesai.
clone-done-start = Mulakan sesi di sini
clone-failed = Tidak dapat mengklonnya
clone-failed-unknown = Tidak dapat mengklonnya.
clone-failed-again = Pilih repositori lain
clone-not-registered = Telah diklon, tetapi tidak dapat ditambah
clone-not-registered-unknown = Sebabnya tidak diketahui.
clone-not-registered-again = Cuba tambah sekali lagi

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Repositori mungkin belum diklon
clone-lost-cloning-hub = Sambungan ke pelayan Gasho terputus semasa mengklon. Pengklonan mungkin masih berjalan pada pelayan kerja.
clone-lost-cloning-server = Sambungan antara pelayan kerja dengan pelayan Gasho terputus semasa mengklon. Pengklonan mungkin masih berjalan pada pelayan kerja.
clone-lost-cloning-hint = Folder ini akan wujud setelah pengklonan selesai. { $register }
clone-lost-cloning-server-hint = Folder ini akan wujud setelah pengklonan selesai. Tunggu sehingga pelayan kerja disambungkan semula. { $register }
clone-lost-registering = Telah diklon, tetapi mungkin belum ditambah
clone-lost-registering-hub = Sambungan ke pelayan Gasho terputus semasa menambahnya.
clone-lost-registering-server = Sambungan antara pelayan kerja dengan pelayan Gasho terputus semasa menambahnya.
clone-lost-registering-hint = Tiada dalam senarai bar sisi? { $register }
clone-lost-registering-server-hint = Masih tiada dalam senarai bar sisi selepas pelayan kerja disambungkan semula? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Folder telah dicipta: { $path }
clone-left-folder-not-made = Tidak dapat mencipta folder: { $why }
clone-left-cloned = Telah diklon ke { $path }
clone-left-not-cloned = Tidak dapat mengklonnya: { $why }
clone-left-needs-trust = Claude Code bertanya sama ada anda mempercayai folder ini. Mulakan sesi sekali lagi untuk menjawab.

## The panel that adds a repository, beside the worktrees' title

clone-add = Tambah repositori
clone-add-search = Cari, atau taip laluan yang bermula dengan /
clone-add-from-github = Klon daripada GitHub…
clone-add-offered = Repositori untuk ditambah
clone-add-typed = Folder yang anda taip
clone-add-unreadable = Repositori yang tidak dapat dibaca
clone-add-unregister = Alih keluar
clone-add-done = Telah ditambah
clone-add-start = Mulakan sesi
clone-add-registered = Sudah ditambah
clone-add-failed = Tidak dapat menambahnya.
clone-add-refused = Menambah { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = Tiada pelayan kerja.
clone-add-none-connected = Tiada pelayan kerja yang disambungkan.
clone-add-server-offline = { $server } berada di luar talian. Anda boleh menambah repositori setelah pelayan ini disambungkan.
clone-add-server-old = Versi gasho-daemon pada { $server } terlalu lama untuk menambah repositori. Kemas kini gasho-daemon.
clone-add-offers-old = Versi gasho-daemon pada { $server } terlalu lama untuk mencadangkan repositori. Kemas kini gasho-daemon untuk melihat cadangan.
clone-add-no-match =
    Tiada repositori yang sepadan.
    Taip laluan yang bermula dengan / untuk menambah folder yang tidak disenaraikan.
clone-add-none-trusted =
    Tiada repositori Git dalam folder yang dipercayai oleh Claude Code.
    Taip laluan yang bermula dengan / untuk menambah folder lain.
clone-add-all-registered =
    Semua repositori yang ditemui telah ditambah.
    Taip laluan yang bermula dengan / untuk menambah folder lain.

## The sidebar's list while it is empty

clone-add-none-yet = Belum ada repositori.
clone-add-none-shown = Tiada repositori untuk dipaparkan.
