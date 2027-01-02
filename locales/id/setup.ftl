# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Mulai
setup-method = Cara penyiapan
setup-method-note = Anda dapat menjalankan penyiapan server kapan saja.
setup-quick = Penyiapan cepat
setup-quick-note-mac = Siapkan Gasho di Mac ini.
setup-quick-note-pc = Siapkan Gasho di PC ini.
setup-servers = Penyiapan server
setup-servers-note = Hubungkan ke server melalui SSH dan siapkan Gasho di sana.
setup-have-server = Sudah punya server Gasho?
setup-daemon-stopped = Daemon tidak berjalan
setup-daemon-not-ready = Gagal menyiapkan Daemon.
setup-back = Kembali ke penyiapan

## The machines

setup-step-machines = Mesin
setup-step-software = Software pendukung
setup-machines-title = Mesin untuk menjalankan agen
setup-machines-note = Tambahkan mesin yang akan menjadi ruang kerja agen melalui SSH.
setup-machines-none = Mesin yang pernah terhubung tidak ditemukan.
setup-machine-add = Tambah mesin
setup-os-unknown = OS tidak diketahui
setup-connecting = Menghubungkan
setup-ssh-unreachable = Tidak dapat terhubung ke { $host }. Periksa alamatnya dan pastikan server SSH berjalan.
setup-next = Berikutnya

## Adding a machine

setup-add-title = Tambah mesin
setup-add-name = Nama tampilan
setup-add-host = Nama host
setup-add-more = Pengaturan lanjutan
setup-add-port = Port (opsional)
setup-add = Tambah
setup-add-required = Masukkan nama tampilan dan nama host.
setup-port-invalid = Masukkan nomor port dari 1 sampai 65535.
setup-add-already = { $host } sudah ditambahkan.

## Editing how a machine is connected to

setup-edit = Edit koneksi
setup-edit-user = Nama pengguna
setup-edit-address = Alamat mesin
setup-edit-port = Port
setup-edit-rejoins = Setelah disimpan, koneksi dibuat ulang dengan informasi baru.
setup-edit-required = Masukkan nama pengguna dan alamat mesin.
setup-edit-listed = { $host } sudah ada di daftar.

## Connecting to a machine

setup-connect-title = Hubungkan ke mesin
setup-ssh-going = Menghubungkan melalui SSH…
setup-trust = Anda belum pernah terhubung ke mesin ini. Periksa fingerprint-nya. Lanjutkan koneksi?
setup-trust-yes = Ya
setup-trust-no = Tidak
setup-checking = Memeriksa
setup-print-write = Masukkan fingerprint
setup-print-label = Fingerprint yang dilihat di mesin
setup-print-match = Cocokkan dan hubungkan
setup-print-required = Masukkan fingerprint.
setup-print-differs = Fingerprint tidak cocok.
setup-password = Kata sandi
setup-connect = Hubungkan
setup-password-required = Masukkan kata sandi.
setup-password-wrong = Kata sandi salah. Masukkan lagi.
setup-refused = Gagal terhubung dengan kunci SSH, dan mesin tidak mengizinkan autentikasi kata sandi.
setup-refused-mac = Daftarkan kunci publik Mac ini di mesin tersebut, lalu hubungkan lagi.
setup-refused-pc = Daftarkan kunci publik PC ini di mesin tersebut, lalu hubungkan lagi.

## What is to be installed, before it is

setup-confirm-title = Konfirmasi instalasi
setup-confirm-daemon = Mesin untuk menginstal Daemon
setup-confirm-daemon-note = Daemon adalah aplikasi yang terus berjalan agar Gasho dapat mengendalikan agen.
setup-confirm-windows = Daemon tidak dapat diinstal di mesin Windows melalui SSH.
setup-relay = Server relai
setup-relay-note = Gasho memerlukan server relai yang menghubungkan semua Daemon.
setup-relay-windows = Di mesin Windows, server relai diinstal sendiri. Buka file ini di mesin yang dipilih. Agar mesin lain dapat terhubung, izinkan port TCP 7742 di Windows Firewall pada mesin tersebut.
setup-relay-windows-off = Server relai tidak berjalan di { $machine }. Buka file yang diunduh di mesin tersebut, lalu coba lagi.
setup-relay-best = Disarankan
setup-relay-find = Cari mesin
setup-relay-none = Mesin tidak ditemukan.
setup-install = Instal
setup-terminal-run = Jalankan perintah berikut di terminal { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Instal software pendukung
setup-software-none = Diperlukan minimal satu dari Claude Code, Codex, Antigravity, dan Qwen Code.
setup-install-all = Instal di semua
setup-login = Login
setup-git-set = Atur
setup-choose-machine = Pilih mesin untuk { $product }
setup-do-install = Instal di { $machine }
setup-do-login = Login di { $machine }
setup-do-git = Atur di { $machine }
setup-waiting = Menunggu
setup-installing = Menginstal
setup-failed = Gagal
setup-logged-in = Sudah login
setup-git-done = Sudah diatur
setup-optional = Opsional
setup-left = Sisa { $count } mesin
setup-installing-on = Menginstal di { $machines }
setup-core-installing = Menginstal server relai dan Daemon
setup-not-installed = Gagal menginstal di { $machine }: { $product }
setup-relay-unreachable = Tidak dapat terhubung ke { $host }. Periksa alamatnya dan pastikan server relai berjalan.
setup-relay-shut-out = Server relai di { $host } tidak menerima koneksi dari Tailscale. Tambahkan GASHO_ALLOW_NETS=lan,tailscale ke ~/.config/gasho/hub.env di mesin itu, lalu mulai ulang gasho-hub.
setup-relay-another = { $server } bukan server relai yang dipilih. Periksa alamatnya.
setup-daemon-left = Pendaftaran Daemon di { $machine } tidak dapat dibatalkan. Hentikan Daemon lewat terminal di sana.
setup-open = Buka Gasho
setup-quick-title-mac = Gasho di Mac ini
setup-quick-title-pc = Gasho di PC ini
setup-quick-installing-mac = Menginstal di Mac ini
setup-quick-installing-pc = Menginstal di PC ini
setup-quick-agent = Instal agen
setup-quick-failed = Gagal menginstal { $count } item

## The terms agreed to before a product is installed

setup-terms-title = Instal { $product }
setup-terms-note = Dengan menginstal, Anda menyetujui ketentuan berikut.
setup-terms-on = Instal di: { $machines }
setup-terms-use = Ketentuan penggunaan
setup-terms-commercial = Ketentuan komersial
setup-terms-consumer = Ketentuan konsumen
setup-terms-open = Buka { $terms } ({ $maker })
setup-agree = Setujui dan instal

## Logging in, and Git

setup-login-title = Login ke { $product } di { $machine }
setup-quick-login = Login ke { $product }
setup-login-next = Berikutnya, login di { $machines }.
setup-git-title = Atur Git
setup-git-note = Nama dan alamat email ini dicatat di commit.
setup-git-on = Mesin: { $machines }
setup-git-name = Nama
setup-git-email = Alamat email
setup-git-required = Masukkan nama dan alamat email.
setup-git-email-invalid = Periksa format alamat email.

## The server the person has already

setup-hub-title = Hubungkan ke server relai
setup-hub-address = Alamat server relai
setup-hub-required = Masukkan alamat server relai.
setup-hub-invalid = Periksa format alamat.
