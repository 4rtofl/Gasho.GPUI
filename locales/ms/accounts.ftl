# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Akaun
accounts-note = Akaun pada setiap pelayan kerja: Claude Code, Codex, Antigravity dan sambungan API.
accounts-note-two-agents = Akaun Claude Code dan Codex pada setiap pelayan kerja.
accounts-no-machines = Belum ada pelayan kerja.
accounts-awaiting-machines = Menunggu senarai pelayan kerja…
accounts-no-agents = Claude Code dan Codex tidak ditemui.
accounts-agents-untold = gasho-daemon ini tidak melaporkan status ejennya.
accounts-daemon-too-old = gasho-daemon ini tidak menyokong log masuk atau pertukaran akaun pada skrin ini. Kemas kini gasho-daemon untuk menggunakannya.
accounts-log-in-by-command = Untuk log masuk, jalankan perintah ini pada pelayan kerja.
accounts-none = Tiada akaun.
accounts-none-add = Tiada akaun. Tambah akaun dengan +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Sambungan API
accounts-how-claude = Log masuk dalam penyemak imbas, kemudian tampal kod
accounts-how-codex = Masukkan kod peranti dalam penyemak imbas
accounts-how-antigravity = Log masuk dengan Google, kemudian tampal kod
accounts-how-api = Daftarkan URL, model dan kunci API

## An account

accounts-home = Log masuk sedia ada pada mesin ini
accounts-no-address = Akaun dengan alamat tidak diketahui
accounts-this-one = akaun ini
accounts-state-ready = Sedia digunakan
accounts-state-logged-out = Belum log masuk
accounts-state-unchecked = Tidak dapat menyemak statusnya
accounts-state-unknown = Status tidak diketahui
accounts-no-limits = Bukan pelan Claude.ai, jadi tiada had penggunaan
accounts-reading-usage = Memuatkan penggunaan…

## The buttons of the list

accounts-add = Tambah akaun
accounts-log-in = Log masuk
accounts-log-out = Log keluar
accounts-make-default = Jadikan lalai

## What is asked before it is done

accounts-ask-switch = { $count } giliran Codex sedang berjalan. Pertukaran akan memulakan semula Codex dan menghentikan giliran itu. Tukar juga?
accounts-ask-log-out = Log keluar daripada { $name }?
accounts-ask-log-out-default = Log keluar daripada { $name }? Ini akaun lalai, jadi akaun lalai akan kembali kepada log masuk sedia ada pada mesin ini.
accounts-ask-log-out-of = Log keluar daripada { $name } ({ $provider })?
accounts-ask-log-out-in-use = Sesi di bawah menggunakan { $name }. Jika anda log keluar, sesi itu tidak dapat diteruskan dengan akaun ini. Log keluar juga?
accounts-ask-remove-api = Alih keluar sambungan API “{ $name }”? Kuncinya turut dipadamkan daripada mesin ini.
accounts-ask-remove-api-in-use = Sesi di bawah menggunakan sambungan API “{ $name }”. Jika anda mengalih keluar sambungan ini, sesi itu tidak dapat diteruskan dengannya. Alih keluar juga?
accounts-switch-now = Hentikan dan tukar
accounts-log-out-now = Log keluar
accounts-remove-now = Alih keluar

## What was done, under the accounts

accounts-logged-in = Anda telah log masuk.
accounts-logged-out = Anda telah log keluar daripada { $name }.
accounts-removed = { $name } telah dialih keluar.
accounts-added = { $name } telah ditambah.
accounts-cvp-on = CVP telah dihidupkan untuk { $name }. Sesi Opus, Sonnet dan Mythos bagi akaun ini memaparkan “CVP” di sebelah nama model.
accounts-cvp-off = CVP telah dimatikan untuk { $name }.
accounts-switched = Akaun ditukar kepada { $name }. Sesi baharu akan menggunakannya.
accounts-switched-stopped = Akaun ditukar kepada { $name }. { $count } giliran Codex telah dihentikan.
accounts-default-set = { $name } kini menjadi lalai untuk { $provider }. Sesi baharu akan menggunakannya.
accounts-default-set-stopped = { $name } kini menjadi lalai untuk { $provider }. { $count } giliran Codex telah dihentikan.
accounts-failed = Tindakan itu tidak berjaya.

## A login under way

accounts-open-login-page = Buka halaman log masuk
accounts-copy-url = Salin URL
accounts-login-page = 1. Buka halaman log masuk, kemudian log masuk.
accounts-login-enter-code = 2. Masukkan kod ini pada halaman itu.
accounts-login-paste-code = 2. Tampal kod yang dipaparkan pada halaman itu selepas anda log masuk.
accounts-code = Kod
accounts-send-code = Hantar
accounts-login-waiting = Menunggu log masuk selesai…
accounts-cancel-login = Batalkan

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Tambah akaun untuk { $provider }
accounts-add-api-title = Daftarkan sambungan API
accounts-add-saved-on = Akan disimpan pada { $machine }
accounts-add-done = { $detail } telah ditambah
accounts-step-page = Buka halaman log masuk, kemudian log masuk
accounts-step-google = Log masuk dengan akaun Google anda
accounts-step-enter-code = Masukkan kod ini pada halaman itu
accounts-step-paste-code = Tampal kod yang dipaparkan pada halaman itu selepas anda log masuk
accounts-step-paste-code-google = Tampal kod kebenaran yang dipaparkan pada halaman itu
accounts-step-wait = Tunggu log masuk selesai
accounts-login-starting = Memulakan log masuk…
accounts-login-again = Mula semula
accounts-login-not-started = Tidak dapat memulakan log masuk.
accounts-code-refused = Kod itu tidak diterima.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL API yang serasi dengan Anthropic
accounts-api-model = Nama model
accounts-api-context = Konteks (pilihan)
accounts-api-key = Kunci API
accounts-api-key-note = Disimpan pada pelayan kerja ini sahaja. Pelayan Gasho tidak menyimpannya.
accounts-api-key-show = Tunjukkan kunci
accounts-api-key-hide = Sembunyikan kunci
accounts-api-name-wrong = Nama mestilah 1–{ $max } aksara, tanpa aksara kawalan.
accounts-api-model-wrong = Nama model mestilah 1–{ $max } aksara, tanpa aksara kawalan.
accounts-api-context-wrong = Konteks mestilah 1–{ $max } token.
accounts-api-key-wrong = Kunci API mestilah satu baris sepanjang 1–{ $max } bait, tanpa ruang atau aksara kawalan.
accounts-api-url-wrong = URL itu tidak sah.
accounts-api-url-scheme = URL mesti bermula dengan https:// atau http://.
accounts-api-url-login = URL tidak boleh mengandungi nama pengguna atau kata laluan.
accounts-api-url-far = URL http hanya boleh digunakan untuk mesin ini, alamat persendirian atau alamat Tailscale. Gunakan https untuk yang lain.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Tukar akaun
accounts-switch-about = Menjeda sesi ini dan meneruskan perbualan yang sama dengan akaun yang anda pilih. Cache gesaan akan hilang, jadi balasan seterusnya mengambil masa lebih lama dan menggunakan lebih banyak had anda.
accounts-switch-about-paused = Sesi ini dijeda. Apabila diteruskan nanti, sesi ini akan menggunakan akaun yang anda pilih.
accounts-switch-current = Akaun semasa: { $name }
accounts-switch-run = Tukar
accounts-switch-running = Menukar…
accounts-switch-failed = Tidak dapat menukar akaun.
accounts-switch-not-claude = Hanya sesi Claude Code boleh menukar akaun.
accounts-switch-api-stays = Perbualan pada sambungan API tidak boleh ditukar kepada akaun lain (supaya kandungannya tidak dihantar kepada perkhidmatan lain).
accounts-switch-in-turn = Anda tidak boleh menukar akaun semasa giliran sedang berjalan. Tukar setelah sesi sedia untuk input.
accounts-switch-input-waits = Ada gesaan yang menunggu untuk dihantar. Tukar setelah gesaan itu dihantar dan sesi sedia untuk input.
accounts-switch-background = Ada kerja yang berjalan di latar belakang. Tukar setelah kerja itu selesai atau anda menghentikannya.
accounts-switch-no-target = Tiada akaun lain untuk digunakan. Log masuk pada skrin Akaun.
