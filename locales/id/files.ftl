# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = File
files-new = File baru
files-new-tip = Buat file baru di folder ini
files-edit = Edit
files-edit-tip = Edit file ini
files-edit-read-only = Tidak dapat menulis ke file ini (hanya baca)
files-stop-editing = Batal
files-save-tip = Simpan (Ctrl+S, ⌘S)

## A new file

files-new-name = Nama file baru (dibuat di folder ini)
files-create = Buat
files-creating = Membuat…
files-not-created = Gagal membuat file.
files-name-missing = Masukkan nama file.
files-name-spaces = Nama file tidak boleh diawali atau diakhiri dengan spasi.
files-name-not-allowed = Nama ini tidak dapat digunakan.
files-name-slash = Nama tidak boleh berisi /. Untuk membuat file di folder lain, buka folder itu dahulu.
files-name-control = Nama file tidak boleh berisi jeda baris atau karakter kontrol.
files-name-long = Nama file terlalu panjang.

## The files of a folder

files-empty-folder = Folder ini kosong.
files-truncated = Menampilkan { $count } item pertama menurut nama.
files-read-at = Dimuat pukul { $time }
files-outside = Di luar folder
files-outside-tip = Tautan ke luar folder sesi tidak dapat dibuka.
files-broken-link = Tautan rusak
files-cannot-open = Tidak dapat dibuka
files-unsaved = Belum disimpan

## A file

files-changed = Diperbarui { $time }
files-lines = { $count } baris
files-crlf = Jeda baris file ini berformat CRLF. Format CRLF dipertahankan saat file disimpan.
files-read-only = Hanya baca
files-unsaved-changes = Ada perubahan yang belum disimpan
files-saved = Tersimpan ({ $time })
files-view = Pratinjau
files-source = Teks
files-wrap = Bungkus baris
files-wrap-tip = Bungkus baris yang panjang
files-too-large = File ini terlalu besar untuk ditampilkan ({ $size }). Batasnya 1 MB untuk teks dan 5 MB untuk gambar.
files-not-text = Ini bukan file teks (file biner, atau pengodeannya bukan UTF-8), jadi tidak ditampilkan.
files-empty-file = File ini kosong.
files-encoding-auto = Otomatis
files-view-only = Hanya lihat
files-view-only-tip = Hanya file yang terbaca dengan benar sebagai UTF-8 yang dapat diedit dan disimpan
files-crlf-view-only = File ini memakai akhir baris CRLF.
files-loading = Memuat…
files-line-too-long = Ada baris yang terlalu panjang, jadi teksnya tidak ditampilkan. Jika encoding-nya salah, pilih yang lain di kolom di atas.
files-not-text-in-encoding = File tidak dapat dibaca sebagai teks, jadi tidak ditampilkan. Coba pilih encoding lain di kolom di atas.

## Saving a file

files-not-saved = Gagal menyimpan file.
files-conflict = File ini sudah berubah sejak Anda mulai mengedit (mungkin diubah oleh Claude). Jika Anda menimpanya, perubahan itu akan hilang.
files-conflict-refused = File tidak disimpan. File ini sudah berubah sejak Anda mulai mengedit (mungkin diubah oleh Claude). Jika Anda menimpanya, perubahan itu akan hilang.
files-overwrite = Timpa
files-discard-and-reload = Buang perubahan dan muat ulang
files-discard-and-reload-question = Buang perubahan Anda dan muat isi file yang sekarang?
files-discard-question = Buang perubahan yang belum disimpan dan berhenti mengedit?
files-leave-title = Tinggalkan situs?
files-leave-detail = Perubahan yang Anda buat mungkin tidak disimpan.
files-leave = Tinggalkan
files-view-not-kept = Gagal menyimpan cara menampilkan file. { $error }

## A picture

files-image-loading = Memuat gambar…
files-image-format = Tidak dapat menampilkan gambar berformat ini ({ $type }).
files-image-unreadable = Gagal membaca data gambar.
files-image-not-decoded = Gagal mendekode gambar. { $error }
files-image-not-read = File ini tidak dapat dibaca sebagai gambar, jadi tidak ditampilkan.
files-image-too-large = Gambar ini terlalu besar untuk ditampilkan ({ $size }). Batasnya 5 MB untuk gambar.
files-image-previous = Gambar sebelumnya (←)
files-image-next = Gambar berikutnya (→)
files-image-scale = Zoom
files-image-fit = Paskan
files-image-fit-tip = Kembali ke ukuran yang memuat seluruh gambar

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Kembali ke sesi
files-panel-width-not-kept = Gagal menyimpan lebar panel. { $error }
files-session-not-found = Sesi ini tidak ditemukan. Sesi sudah berakhir, atau gasho-daemon di { $name } tidak terhubung.
files-session-not-found-unnamed = Sesi ini tidak ditemukan. Sesi sudah berakhir, atau gasho-daemon di server kerja ini tidak terhubung.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Akhiri shell
files-terminal-opening = Membuka…
files-terminal-reopen = Buka kembali
files-terminal-reconnecting = Menghubungkan ulang ke server Gasho…
files-terminal-exited = Shell sudah berakhir.
files-terminal-exited-code = Shell sudah berakhir (kode keluar { $code }).
files-terminal-exited-error = Terminal sudah berakhir: { $error }
files-terminal-not-opened = Gagal membuka terminal.
files-terminal-hub-old = gasho-hub ini belum mendukung terminal. Perbarui gasho-hub.
files-terminal-not-permitted = { $plugin } tidak memiliki izin untuk membuka terminal (permissions di gasho-plugin.json).
files-terminal-server-unknown = Server kerja ini tidak dikenal.
files-terminal-daemon-old = gasho-daemon di server kerja ini sudah usang, jadi tidak dapat membuka terminal. Perbarui gasho-daemon.
files-terminal-no-session = Sesi ini tidak ada di server kerja.
