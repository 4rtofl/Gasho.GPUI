# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = Fail
files-new = Fail baharu
files-new-tip = Cipta fail baharu dalam folder ini
files-edit = Edit
files-edit-tip = Edit fail ini
files-edit-read-only = Tidak boleh menulis ke fail ini (baca sahaja)
files-stop-editing = Batal
files-save-tip = Simpan (Ctrl+S, ⌘S)

## A new file

files-new-name = Nama fail baharu (dicipta dalam folder ini)
files-create = Cipta
files-creating = Mencipta…
files-not-created = Tidak dapat mencipta fail.
files-name-missing = Masukkan nama fail.
files-name-spaces = Nama fail tidak boleh bermula atau berakhir dengan ruang.
files-name-not-allowed = Nama ini tidak boleh digunakan.
files-name-slash = Nama tidak boleh mengandungi /. Untuk mencipta fail dalam folder lain, buka folder itu dahulu.
files-name-control = Nama fail tidak boleh mengandungi pemisah baris atau aksara kawalan.
files-name-long = Nama fail terlalu panjang.

## The files of a folder

files-empty-folder = Folder ini kosong.
files-truncated = Memaparkan { $count } yang pertama mengikut nama.
files-read-at = Dimuatkan pada { $time }
files-outside = Di luar folder
files-outside-tip = Pautan ke luar folder sesi tidak boleh dibuka.
files-broken-link = Pautan putus
files-cannot-open = Tidak boleh dibuka
files-unsaved = Belum disimpan

## A file

files-changed = Dikemas kini { $time }
files-lines = { $count } baris
files-crlf = Pemisah baris fail ini ialah CRLF, dan kekal CRLF apabila disimpan.
files-read-only = Baca sahaja
files-unsaved-changes = Ada perubahan yang belum disimpan
files-saved = Disimpan ({ $time })
files-view = Pratonton
files-source = Teks
files-wrap = Balut
files-wrap-tip = Balut baris yang panjang
files-too-large = Fail ini terlalu besar untuk dipaparkan ({ $size }). Had saiz ialah 1 MB untuk teks dan 5 MB untuk imej.
files-not-text = Ini bukan fail teks (fail binari, atau pengekodannya bukan UTF-8), jadi tidak dipaparkan.
files-empty-file = Fail ini kosong.
files-encoding-auto = Automatik
files-view-only = Lihat sahaja
files-view-only-tip = Hanya fail yang dibaca dengan betul sebagai UTF-8 boleh diedit dan disimpan
files-crlf-view-only = Fail ini menggunakan penghujung baris CRLF.
files-loading = Memuatkan…
files-line-too-long = Ada baris yang terlalu panjang, jadi teks tidak dipaparkan. Jika pengekodan salah, pilih yang lain dalam medan di atas.
files-not-text-in-encoding = Fail tidak dapat dibaca sebagai teks, jadi tidak dipaparkan. Cuba pilih pengekodan lain dalam medan di atas.

## Saving a file

files-not-saved = Tidak dapat menyimpan fail.
files-conflict = Fail ini telah berubah sejak anda mula mengedit (mungkin diubah oleh Claude). Jika anda menulis ganti fail ini, perubahan itu akan hilang.
files-conflict-refused = Fail tidak disimpan. Fail ini telah berubah sejak anda mula mengedit (mungkin diubah oleh Claude). Jika anda menulis ganti fail ini, perubahan itu akan hilang.
files-overwrite = Tulis ganti
files-discard-and-reload = Buang suntingan dan muat semula
files-discard-and-reload-question = Buang suntingan anda dan muatkan fail seperti keadaannya sekarang?
files-discard-question = Buang perubahan yang belum disimpan dan berhenti mengedit?
files-leave-title = Tinggalkan tapak?
files-leave-detail = Perubahan yang anda buat mungkin tidak disimpan.
files-leave = Tinggalkan
files-view-not-kept = Tidak dapat menyimpan cara fail dipaparkan. { $error }

## A picture

files-image-loading = Memuatkan imej…
files-image-format = Imej dalam format ini tidak dapat dipaparkan ({ $type }).
files-image-unreadable = Tidak dapat membaca data imej.
files-image-not-decoded = Tidak dapat menyahkod imej. { $error }
files-image-not-read = Fail ini tidak dapat dibaca sebagai imej, jadi tidak dipaparkan.
files-image-too-large = Imej ini terlalu besar untuk dipaparkan ({ $size }). Had saiz imej ialah 5 MB.
files-image-previous = Imej sebelumnya (←)
files-image-next = Imej seterusnya (→)
files-image-scale = Zum
files-image-fit = Muat skrin
files-image-fit-tip = Kembali kepada saiz yang memuatkan keseluruhan imej

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = Kembali ke sesi
files-panel-width-not-kept = Tidak dapat menyimpan lebar panel. { $error }
files-session-not-found = Sesi ini tidak ditemui. Sesi sudah tamat, atau gasho-daemon pada { $name } tidak disambungkan.
files-session-not-found-unnamed = Sesi ini tidak ditemui. Sesi sudah tamat, atau gasho-daemon pada pelayan kerja ini tidak disambungkan.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = Terminal
files-terminal-end = Tamatkan shell
files-terminal-opening = Membuka…
files-terminal-reopen = Buka semula
files-terminal-reconnecting = Menyambung semula ke pelayan Gasho…
files-terminal-exited = Shell telah tamat.
files-terminal-exited-code = Shell telah tamat (kod keluar { $code }).
files-terminal-exited-error = Terminal telah tamat: { $error }
files-terminal-not-opened = Tidak dapat membuka terminal.
files-terminal-hub-old = gasho-hub ini tidak menyokong terminal. Kemas kini gasho-hub.
files-terminal-not-permitted = { $plugin } tiada kebenaran untuk membuka terminal (permissions dalam gasho-plugin.json).
files-terminal-server-unknown = Pelayan kerja ini tidak dikenali.
files-terminal-daemon-old = Versi gasho-daemon pada pelayan kerja ini terlalu lama untuk membuka terminal. Kemas kini gasho-daemon.
files-terminal-no-session = Sesi ini tiada pada pelayan kerja.
