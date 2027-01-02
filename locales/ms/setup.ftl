# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Mulakan
setup-method = Cara persediaan
setup-method-note = Anda boleh menjalankan persediaan pelayan pada bila-bila masa.
setup-quick = Persediaan pantas
setup-quick-note-mac = Sediakan Gasho pada Mac ini.
setup-quick-note-pc = Sediakan Gasho pada PC ini.
setup-servers = Persediaan pelayan
setup-servers-note = Sambung ke pelayan melalui SSH dan sediakan Gasho di situ.
setup-have-server = Sudah ada pelayan Gasho?
setup-daemon-stopped = Daemon tidak berjalan
setup-daemon-not-ready = Tidak dapat menyediakan Daemon.
setup-back = Kembali ke persediaan

## The machines

setup-step-machines = Mesin
setup-step-software = Perisian sokongan
setup-machines-title = Mesin untuk menjalankan ejen
setup-machines-note = Tambah mesin yang akan menjadi ruang kerja ejen melalui SSH.
setup-machines-none = Mesin yang pernah disambungkan tidak ditemui.
setup-machine-add = Tambah mesin
setup-os-unknown = OS tidak diketahui
setup-connecting = Menyambung
setup-ssh-unreachable = Tidak dapat menyambung ke { $host }. Semak alamatnya dan pastikan pelayan SSH sedang berjalan.
setup-next = Seterusnya

## Adding a machine

setup-add-title = Tambah mesin
setup-add-name = Nama paparan
setup-add-host = Nama hos
setup-add-more = Tetapan lanjutan
setup-add-port = Port (pilihan)
setup-add = Tambah
setup-add-required = Masukkan nama paparan dan nama hos.
setup-port-invalid = Masukkan nombor port dari 1 hingga 65535.
setup-add-already = { $host } sudah ditambah.

## Editing how a machine is connected to

setup-edit = Edit sambungan
setup-edit-user = Nama pengguna
setup-edit-address = Alamat mesin
setup-edit-port = Port
setup-edit-rejoins = Selepas disimpan, sambungan dibuat semula dengan maklumat baharu.
setup-edit-required = Masukkan nama pengguna dan alamat mesin.
setup-edit-listed = { $host } sudah ada dalam senarai.

## Connecting to a machine

setup-connect-title = Sambung ke mesin
setup-ssh-going = Menyambung melalui SSH…
setup-trust = Anda belum pernah menyambung ke mesin ini. Semak cap jari kuncinya. Teruskan sambungan?
setup-trust-yes = Ya
setup-trust-no = Tidak
setup-checking = Menyemak
setup-print-write = Masukkan cap jari kunci
setup-print-label = Cap jari kunci yang dilihat pada mesin
setup-print-match = Padankan dan sambung
setup-print-required = Masukkan cap jari kunci.
setup-print-differs = Cap jari kunci tidak sepadan.
setup-password = Kata laluan
setup-connect = Sambung
setup-password-required = Masukkan kata laluan.
setup-password-wrong = Kata laluan salah. Masukkan semula.
setup-refused = Tidak dapat menyambung dengan kunci SSH, dan mesin itu tidak membenarkan pengesahan kata laluan.
setup-refused-mac = Daftarkan kunci awam Mac ini pada mesin itu, kemudian sambung semula.
setup-refused-pc = Daftarkan kunci awam PC ini pada mesin itu, kemudian sambung semula.

## What is to be installed, before it is

setup-confirm-title = Sahkan pemasangan
setup-confirm-daemon = Mesin untuk memasang Daemon
setup-confirm-daemon-note = Daemon ialah aplikasi yang sentiasa berjalan supaya Gasho dapat mengawal ejen.
setup-confirm-windows = Daemon tidak boleh dipasang pada mesin Windows melalui SSH.
setup-relay = Pelayan geganti
setup-relay-note = Gasho memerlukan pelayan geganti yang menghubungkan semua Daemon.
setup-relay-windows = Pada mesin Windows, anda perlu memasang pelayan geganti sendiri. Buka fail ini pada mesin yang dipilih. Supaya mesin lain dapat menyambung, benarkan port TCP 7742 dalam Windows Firewall pada mesin itu.
setup-relay-windows-off = Pelayan geganti tidak berjalan pada { $machine }. Buka fail yang dimuat turun pada mesin itu, kemudian cuba lagi.
setup-relay-best = Disyorkan
setup-relay-find = Cari mesin
setup-relay-none = Mesin tidak ditemui.
setup-install = Pasang
setup-terminal-run = Jalankan perintah berikut dalam terminal pada { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Pasang perisian sokongan
setup-software-none = Sekurang-kurangnya satu daripada Claude Code, Codex, Antigravity dan Qwen Code diperlukan.
setup-install-all = Pasang pada semua
setup-login = Log masuk
setup-git-set = Tetapkan
setup-choose-machine = Pilih mesin untuk { $product }
setup-do-install = Pasang pada { $machine }
setup-do-login = Log masuk pada { $machine }
setup-do-git = Tetapkan pada { $machine }
setup-waiting = Menunggu
setup-installing = Memasang
setup-failed = Gagal
setup-logged-in = Sudah log masuk
setup-git-done = Sudah ditetapkan
setup-optional = Pilihan
setup-left = Baki { $count } mesin
setup-installing-on = Memasang pada { $machines }
setup-core-installing = Memasang pelayan geganti dan Daemon
setup-not-installed = Tidak dapat memasang pada { $machine }: { $product }
setup-relay-unreachable = Tidak dapat menyambung ke { $host }. Semak alamatnya dan pastikan pelayan geganti sedang berjalan.
setup-relay-shut-out = Pelayan geganti di { $host } tidak menerima sambungan daripada Tailscale. Tambahkan GASHO_ALLOW_NETS=lan,tailscale pada ~/.config/gasho/hub.env di mesin itu, kemudian mulakan semula gasho-hub.
setup-relay-another = { $server } bukan pelayan geganti yang dipilih. Semak alamatnya.
setup-daemon-left = Daemon pada { $machine } tidak dapat dinyahdaftar. Hentikan Daemon melalui terminal di sana.
setup-open = Buka Gasho
setup-quick-title-mac = Gasho pada Mac ini
setup-quick-title-pc = Gasho pada PC ini
setup-quick-installing-mac = Memasang pada Mac ini
setup-quick-installing-pc = Memasang pada PC ini
setup-quick-agent = Pasang ejen
setup-quick-failed = Tidak dapat memasang { $count } item

## The terms agreed to before a product is installed

setup-terms-title = Pasang { $product }
setup-terms-note = Dengan memasangnya, anda bersetuju dengan terma berikut.
setup-terms-on = Pasang pada: { $machines }
setup-terms-use = Terma penggunaan
setup-terms-commercial = Terma komersial
setup-terms-consumer = Terma pengguna individu
setup-terms-open = Buka { $terms } ({ $maker })
setup-agree = Setuju dan pasang

## Logging in, and Git

setup-login-title = Log masuk ke { $product } pada { $machine }
setup-quick-login = Log masuk ke { $product }
setup-login-next = Seterusnya, log masuk pada { $machines }.
setup-git-title = Tetapkan Git
setup-git-note = Nama dan alamat e-mel ini direkodkan dalam commit.
setup-git-on = Mesin: { $machines }
setup-git-name = Nama
setup-git-email = Alamat e-mel
setup-git-required = Masukkan nama dan alamat e-mel.
setup-git-email-invalid = Semak format alamat e-mel.

## The server the person has already

setup-hub-title = Sambung ke pelayan geganti
setup-hub-address = Alamat pelayan geganti
setup-hub-required = Masukkan alamat pelayan geganti.
setup-hub-invalid = Semak format alamat.
