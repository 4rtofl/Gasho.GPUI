# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Perbarui gasho-daemon di { $name } ke 0.9.0 atau yang lebih baru untuk menggunakan ini.
dialogs-working-server = Server kerja
dialogs-sessions = { $count } sesi
dialogs-rename-run = Ganti nama
dialogs-renaming = Mengganti nama…
dialogs-not-renamed = Gagal mengganti nama
dialogs-not-deleted = Gagal menghapus
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = Sesi tidak ditemukan

## Registering repositories

dialogs-repos-title = Tambah/keluarkan repositori
dialogs-repos-note = Worktree dari repositori yang Anda tambahkan muncul di bar samping meskipun tidak ada percakapan di Gasho. Setiap server kerja memiliki daftar repositori sendiri.
dialogs-repos-no-server = Tidak ada server kerja.
dialogs-repos-old = gasho-daemon di server kerja ini sudah usang, jadi tidak dapat menambahkan repositori. Perbarui gasho-daemon.
dialogs-repos-offline = Repositori yang Anda tambahkan muncul di sini setelah server kerja terhubung.
dialogs-repos-none = Belum ada repositori yang ditambahkan.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Keluarkan
dialogs-repos-unregistering = Mengeluarkan…
dialogs-repos-not-unregistered = Gagal mengeluarkan.
dialogs-repos-offered = Repositori yang dapat ditambahkan
dialogs-repos-search = Filter menurut nama atau path repositori
dialogs-repos-no-match = Tidak ada repositori yang cocok.
dialogs-repos-offers-old = gasho-daemon di server kerja ini sudah usang, jadi tidak dapat menyarankan repositori. Perbarui gasho-daemon untuk melihat saran.
dialogs-repos-none-trusted = Tidak ada repositori Git di folder yang dipercayai Claude Code.
dialogs-repos-all-registered = Semua repositori di folder yang dipercayai Claude Code sudah ditambahkan.
dialogs-repos-other-folder = Tambahkan folder yang tidak ada di daftar (untuk worktree, atau folder berisi beberapa worktree, repositorinya yang ditambahkan)
dialogs-repos-register = Tambahkan
dialogs-repos-not-absolute = Masukkan path absolut folder.
dialogs-repos-registered = { $path } ditambahkan
dialogs-repos-not-registered = Gagal menambahkan.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Keluarkan repositori ini?
dialogs-repo-unregister-does = Mengeluarkan { $name } dari repositori yang ditambahkan di { $server }. Folder dan filenya tidak dihapus.
dialogs-repo-unregister-staying = { $count } worktree yang memiliki sesi ({ $sessions }) tetap ada di daftar setelah ini.
dialogs-repo-unregister-leaving = { $count } worktree tanpa sesi akan hilang dari daftar.
dialogs-repo-unregister-run = Keluarkan
dialogs-repo-unregister-running = Mengeluarkan…
dialogs-repo-unregister-failed = Gagal mengeluarkan repositori.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Bar samping menampilkan nama ini sebagai pengganti nama branch, di semua perangkat. Kosongkan nama untuk kembali ke nama branch.
dialogs-worktree-name-clear = Kosongkan nama
dialogs-worktree-names-title = Ganti nama { $count } worktree
dialogs-worktree-names-note = Mengganti teks yang Anda cari di semua nama saat ini (atau nama branch, jika tidak ada nama).
dialogs-worktree-names-search = Cari
dialogs-worktree-names-replace = Ganti dengan
dialogs-worktree-names-cleared = { $branch } (nama dikosongkan)
dialogs-worktree-names-unchanged = Tidak berubah
dialogs-worktree-names-run = Ganti { $count } nama

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Hapus worktree ini?
dialogs-worktree-remove-does = Menghapus file di disk (git worktree remove).
dialogs-worktree-remove-ends = Mengakhiri { $count } sesi di dalamnya dan menghapus file di disk (git worktree remove).
dialogs-worktree-remove-ends-claude = Mengakhiri Claude Code di { $count } sesi di dalamnya dan menghapus file di disk (git worktree remove).
dialogs-worktree-remove-stops = { " " }Sesi yang masih bekerja akan terhenti di tengah pekerjaan.
dialogs-worktree-remove-kept = Percakapannya tetap ada di { $server }.
dialogs-worktree-remove-branch = Hapus juga branch lokal { $branch }
dialogs-worktree-remove-forced = Buang perubahan dan hapus
dialogs-worktree-no-branch = (tidak ada)
dialogs-changes-uncommitted = { $count } perubahan yang belum di-commit
dialogs-changes-unpushed = { $count } commit yang belum di-push
dialogs-worktree-kept = Worktree tidak dihapus karena memiliki { $changes }. Jika dihapus, semua itu akan hilang.
dialogs-worktree-removing = Sedang dihapus.
dialogs-worktree-server-gone = Server kerjanya sudah tidak ada di daftar.
dialogs-bulk-remove-title = Hapus { $count } worktree?
dialogs-bulk-remove-kept = Percakapannya tetap ada di server kerja masing-masing.
dialogs-bulk-remove-left-out = Worktree yang tidak akan dihapus
dialogs-bulk-remove-branches = Hapus juga branch lokalnya
dialogs-bulk-remove-has = Memiliki { $changes }
dialogs-bulk-remove-with-changes = { $count } worktree tidak dihapus karena memiliki perubahan yang belum di-commit atau commit yang belum di-push. Jika dihapus, semua itu akan hilang.
dialogs-bulk-remove-done = Dihapus
dialogs-bulk-remove-run = Hapus { $count } worktree
dialogs-bulk-remove-running = Menghapus… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Pindahkan percakapan worktree ini ke Gasho?
dialogs-end-outside-note = Mengakhiri Claude Code di percakapan berikut, yang terbuka di luar Gasho (di Orca atau terminal).
dialogs-end-outside-working = Mengakhiri Claude Code di percakapan berikut, yang terbuka di luar Gasho (di Orca atau terminal). Percakapan yang masih bekerja akan terhenti di tengah pekerjaan.
dialogs-end-outside-kept = Percakapannya tetap ada di { $server }. Percakapan yang ingin Anda lanjutkan dapat dibuka kembali di Gasho dari daftar percakapan sebelumnya di sebelah kiri tab.
dialogs-end-outside-run = Akhiri Claude Code
dialogs-end-outside-running = Mengakhiri…
dialogs-end-outside-failed = Gagal mengakhiri Claude Code
dialogs-end-outside-changed = Percakapan atau status kerjanya sudah berubah. Periksa daftar, lalu tekan “Akhiri Claude Code” lagi.
dialogs-end-outside-none-left = Tidak ada lagi sesi di luar Gasho yang dapat diakhiri.
dialogs-end-outside-no-server = Server kerja tidak ditemukan.
dialogs-end-outside-offline = Server kerja sedang offline.
dialogs-end-outside-old = Server kerja ini tidak dapat mengakhiri sesi di luar Gasho.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Memulai sesi baru di folder yang sama dengan membawa percakapan sejauh ini. Sesi asli tetap dapat digunakan.
dialogs-fork-name = Nama sesi baru (juga muncul di aplikasi resmi)
dialogs-fork-name-codex = Nama sesi baru (juga muncul di Codex)
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Masukkan nama.
dialogs-fork-name-long = Nama maksimal 60 karakter.
dialogs-fork-name-control = Nama tidak boleh berisi jeda baris atau karakter kontrol.
dialogs-fork-account-own = { $name } (sama dengan sesi asli)
dialogs-fork-run = Buat fork
dialogs-fork-running = Memulai…
dialogs-fork-failed = Gagal membuat fork sesi.
dialogs-fork-opened = Fork sudah dibuka.

## Renaming a session

dialogs-session-rename-claude = Mengubah nama di Gasho dan aplikasi resmi. Claude Code diberi tahu lewat /rename (jika sedang bekerja, setelah selesai).
dialogs-session-rename-codex = Mengubah nama di Gasho dan Codex.
dialogs-session-rename-antigravity = Mengubah nama di Gasho. Judul percakapan di Antigravity tidak berubah.
dialogs-session-rename-qwen = Mengubah nama di Gasho. Judul percakapan di Qwen Code tidak berubah.
dialogs-session-renamed = Nama sudah diganti.
dialogs-session-not-renamed = Gagal mengganti nama.

## Deleting a session

dialogs-session-remove-title = Hapus sesi ini?
dialogs-session-remove-does = Mengeluarkan “{ $name }” dari daftar Gasho.
dialogs-session-remove-does-claude = Mengakhiri Claude Code di “{ $name }” dan mengeluarkannya dari daftar Gasho.
dialogs-session-remove-stops = { " " }Sesi akan terhenti di tengah pekerjaannya.
dialogs-session-remove-unsent = { " " }{ $count } pesan yang menunggu dikirim tidak akan dikirim.
dialogs-session-remove-kept = Percakapannya tetap ada di { $server }. Anda dapat membukanya kembali dari daftar percakapan sebelumnya di sebelah kiri tab.
dialogs-session-remove-kept-terminal = Percakapannya tetap ada di { $server }. Anda dapat membukanya kembali dengan { $command } di terminal.
dialogs-session-remove-kept-codex = Percakapannya tetap ada di Codex. Anda dapat membukanya dengan codex resume di { $server }.
dialogs-session-remove-kept-agent = Percakapannya tetap ada di { $agent } di { $server }. Anda dapat membukanya kembali dari daftar percakapan sebelumnya di sebelah kiri tab (tanpa gambar yang Anda kirim).

## The menus a right click opens

dialogs-menu-rename = Ganti nama…
dialogs-menu-delete = Hapus…
dialogs-menu-unregister = Keluarkan…
dialogs-menu-unregister-named = Keluarkan { $name }…
dialogs-menu-worktrees = { $count } worktree dipilih
dialogs-menu-worktrees-kept = Tidak satu pun worktree yang dipilih dapat dihapus.
dialogs-menu-fork = Fork…
dialogs-menu-pin = Sematkan tab
dialogs-menu-unpin = Lepas sematan tab
dialogs-menu-account-add = Tambahkan ke { $server }
dialogs-menu-account-add-old = Perbarui gasho-daemon untuk memakainya
dialogs-menu-account-default = Jadikan default { $provider }
dialogs-menu-account-cvp = CVP aktif
dialogs-menu-account-cvp-note = Tampilkan “CVP” di samping nama model pada sesi Opus, Sonnet, dan Mythos
dialogs-menu-account-remove = Hapus…
dialogs-menu-account-logout = Logout…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Konfirmasi
dialogs-plugin-button-yes = Lanjutkan
