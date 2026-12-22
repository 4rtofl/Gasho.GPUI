# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Akun
accounts-note = Akun di setiap server kerja: Claude Code, Codex, Antigravity, dan koneksi API.
accounts-note-two-agents = Akun Claude Code dan Codex di setiap server kerja.
accounts-no-machines = Belum ada server kerja.
accounts-awaiting-machines = Menunggu daftar server kerja…
accounts-no-agents = Claude Code dan Codex tidak ditemukan.
accounts-agents-untold = gasho-daemon ini tidak melaporkan status agennya.
accounts-daemon-too-old = gasho-daemon ini belum mendukung login dan penggantian akun dari halaman ini. Perbarui untuk menggunakannya.
accounts-log-in-by-command = Untuk login, jalankan perintah ini di server kerja.
accounts-none = Tidak ada akun.
accounts-none-add = Tidak ada akun. Tambahkan dengan tombol +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Koneksi API
accounts-how-claude = Login lewat browser, lalu tempel kode
accounts-how-codex = Masukkan kode perangkat di browser
accounts-how-antigravity = Login dengan Google, lalu tempel kode
accounts-how-api = Daftarkan URL, model, dan kunci API

## An account

accounts-home = Login yang sudah ada di mesin ini
accounts-no-address = Akun dengan alamat yang tidak diketahui
accounts-this-one = akun ini
accounts-state-ready = Siap digunakan
accounts-state-logged-out = Belum login
accounts-state-unchecked = Gagal memeriksa statusnya
accounts-state-unknown = Status tidak diketahui
accounts-no-limits = Bukan paket Claude.ai, jadi tanpa batas penggunaan
accounts-reading-usage = Memuat penggunaan…

## The buttons of the list

accounts-add = Tambah akun
accounts-log-in = Login
accounts-log-out = Logout
accounts-make-default = Jadikan default

## What is asked before it is done

accounts-ask-switch = Ada { $count } giliran Codex yang sedang berjalan. Mengganti akun akan memulai ulang Codex dan menghentikan giliran itu. Tetap ganti?
accounts-ask-log-out = Logout dari { $name }?
accounts-ask-log-out-default = Logout dari { $name }? Ini akun default, jadi default akan kembali ke login yang sudah ada di mesin ini.
accounts-ask-log-out-of = Logout dari { $name } ({ $provider })?
accounts-ask-log-out-in-use = Sesi di bawah ini sedang menggunakan { $name }. Jika Anda logout, sesi tersebut tidak dapat dilanjutkan dengan akun ini. Tetap logout?
accounts-ask-remove-api = Hapus koneksi API “{ $name }”? Kuncinya juga akan dihapus dari mesin ini.
accounts-ask-remove-api-in-use = Sesi di bawah ini sedang menggunakan koneksi API “{ $name }”. Jika dihapus, sesi tersebut tidak dapat dilanjutkan dengan koneksi ini. Tetap hapus?
accounts-switch-now = Hentikan dan ganti
accounts-log-out-now = Logout
accounts-remove-now = Hapus

## What was done, under the accounts

accounts-logged-in = Berhasil login.
accounts-logged-out = Berhasil logout dari { $name }.
accounts-removed = { $name } dihapus.
accounts-added = { $name } ditambahkan.
accounts-cvp-on = CVP diaktifkan untuk { $name }. Sesi Opus, Sonnet, dan Mythos dengan akun ini menampilkan “CVP” di samping nama model.
accounts-cvp-off = CVP dinonaktifkan untuk { $name }.
accounts-switched = Akun diganti ke { $name }. Sesi baru akan menggunakannya.
accounts-switched-stopped = Akun diganti ke { $name }. { $count } giliran Codex dihentikan.
accounts-default-set = { $name } sekarang menjadi default untuk { $provider }. Sesi baru akan menggunakannya.
accounts-default-set-stopped = { $name } sekarang menjadi default untuk { $provider }. { $count } giliran Codex dihentikan.
accounts-failed = Tidak berhasil.

## A login under way

accounts-open-login-page = Buka halaman login
accounts-copy-url = Salin URL
accounts-login-page = 1. Buka halaman login, lalu login.
accounts-login-enter-code = 2. Masukkan kode ini di halaman tersebut.
accounts-login-paste-code = 2. Tempel kode yang ditampilkan halaman tersebut setelah Anda login.
accounts-code = Kode
accounts-send-code = Kirim
accounts-login-waiting = Menunggu login selesai…
accounts-cancel-login = Batalkan

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Tambah akun { $provider }
accounts-add-api-title = Daftarkan koneksi API
accounts-add-saved-on = Akan disimpan di { $machine }
accounts-add-done = { $detail } ditambahkan
accounts-step-page = Buka halaman login, lalu login
accounts-step-google = Login dengan akun Google Anda
accounts-step-enter-code = Masukkan kode ini di halaman tersebut
accounts-step-paste-code = Tempel kode yang ditampilkan halaman tersebut setelah Anda login
accounts-step-paste-code-google = Tempel kode otorisasi yang ditampilkan halaman tersebut
accounts-step-wait = Tunggu login selesai
accounts-login-starting = Memulai login…
accounts-login-again = Mulai lagi
accounts-login-not-started = Gagal memulai login.
accounts-code-refused = Kode tidak diterima.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL API yang kompatibel dengan Anthropic
accounts-api-model = Nama model
accounts-api-context = Konteks (opsional)
accounts-api-key = Kunci API
accounts-api-key-note = Hanya disimpan di server kerja ini. Server Gasho tidak menyimpannya.
accounts-api-key-show = Tampilkan kunci
accounts-api-key-hide = Sembunyikan kunci
accounts-api-name-wrong = Nama harus terdiri dari 1–{ $max } karakter, tanpa karakter kontrol.
accounts-api-model-wrong = Nama model harus terdiri dari 1–{ $max } karakter, tanpa karakter kontrol.
accounts-api-context-wrong = Konteks harus 1–{ $max } token.
accounts-api-key-wrong = Kunci API harus satu baris sepanjang 1–{ $max } byte, tanpa spasi atau karakter kontrol.
accounts-api-url-wrong = URL tidak valid.
accounts-api-url-scheme = URL harus diawali dengan https:// atau http://.
accounts-api-url-login = URL tidak boleh berisi nama pengguna atau kata sandi.
accounts-api-url-far = URL http hanya dapat digunakan untuk mesin ini, alamat privat, atau alamat Tailscale. Gunakan https untuk yang lain.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Ganti akun
accounts-switch-about = Sesi ini dijeda, lalu percakapan yang sama dilanjutkan dengan akun yang Anda pilih. Cache prompt akan hilang, jadi balasan berikutnya memerlukan waktu lebih lama dan penggunaannya lebih besar.
accounts-switch-about-paused = Sesi ini sedang dijeda. Saat dilanjutkan lagi, sesi akan menggunakan akun yang Anda pilih.
accounts-switch-current = Akun saat ini: { $name }
accounts-switch-run = Ganti
accounts-switch-running = Mengganti…
accounts-switch-failed = Gagal mengganti akun.
accounts-switch-not-claude = Hanya sesi Claude Code yang dapat berganti akun.
accounts-switch-api-stays = Percakapan yang menggunakan koneksi API tidak dapat berpindah ke akun lain (agar isinya tidak terkirim ke layanan lain).
accounts-switch-in-turn = Akun tidak dapat diganti di tengah giliran. Ganti setelah sesi siap menerima prompt.
accounts-switch-input-waits = Ada prompt yang masih mengantre untuk dikirim. Ganti setelah prompt terkirim dan sesi siap menerima prompt.
accounts-switch-background = Ada pekerjaan yang berjalan di latar belakang. Ganti setelah pekerjaan itu selesai atau Anda hentikan.
accounts-switch-no-target = Tidak ada akun lain untuk dipilih. Login di halaman Akun.
