# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Pemalam
plugins-search = Cari mengikut nama atau ciri
plugins-tab-installed = Dipasang
plugins-tab-find = Terokai
plugins-tab-updates = Kemas kini
plugins-none-match = Tiada pemalam yang sepadan.
plugins-none-to-update = Tiada pemalam untuk dikemas kini.
plugins-none-installed = Belum ada pemalam yang dipasang.
plugins-no-catalog = Tiada katalog GashoPlugins.
plugins-catalog-loading = Memuatkan katalog…
plugins-catalog-empty = GashoPlugins tiada pemalam.
plugins-catalog-not-loaded = Katalog belum dimuatkan.
plugins-on-server = Pemalam yang dipasang pada pelayan Gasho.
plugins-catalog-failed = Tidak dapat memuatkan katalog: { $why }

## Updating them all

plugins-update-all = Kemas kini semua ({ $count })
plugins-updating-all = Mengemas kini ({ $index }/{ $total }): { $name }
plugins-update-all-ask = Kemas kini { $count } pemalam?
plugins-update-all-how = Versi baharu dimuat turun daripada GashoPlugins dan menggantikan versi lama satu demi satu. Setiap versi baharu mula berjalan serta-merta, pada skrin yang terbuka dan dalam gasho-daemon.
plugins-update-all-failed-one = Pemalam yang tidak dapat dikemas kini dibiarkan seperti sedia ada, dan yang lain diteruskan.
plugins-update-all-leaving = Jika anda meninggalkan skrin ini, pemalam yang sedang dikemas kini akan diselesaikan, tetapi pemalam selepasnya tidak dikemas kini.
plugins-confirm-update = Kemas kini

## A card and its button

plugins-actions = { $count } tindakan
plugins-asks = Perkara yang diminta daripada Gasho
plugins-install = Pasang
plugins-installing = Memasang…
plugins-installed = Telah dipasang
plugins-is-installed = Dipasang
plugins-update = Kemas kini
plugins-updating = Mengemas kini…
plugins-updated = Dikemas kini

## What a plugin may do, one to a line

plugins-may-input = Menghantar mesej kepada sesi
plugins-may-launch = Memulakan sesi
plugins-may-remove-session = Memadamkan sesi
plugins-may-remove-worktree = Memadamkan worktree
plugins-may-notification = Menerima pemberitahuan sesi
plugins-may-terminal = Membuka terminal
plugins-permissions = Kebenaran: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Tidak berjalan pada pelayan kerja.
plugins-old-daemon = Ada pelayan kerja dengan gasho-daemon usang.
plugins-not-in-catalog = Tiada dalam katalog GashoPlugins.
plugins-absorbed = Sudah ada dalam Gasho. Alih keluar pemalam ini.
plugins-two-themes = Dua tema atau lebih didayakan, dan { $theme } ialah tema yang digunakan. Lumpuhkan tema yang anda tidak gunakan.
plugins-version-needs-api = { $version } memerlukan API { $api }.
plugins-needs-api = Tidak serasi (perlu API pemalam { $api }).
plugins-disabled = Dilumpuhkan.
plugins-in-development = Dalam pembangunan (dipaut dari folder)
plugins-web-part = Bahagian skrinnya tidak berjalan dalam aplikasi desktop (guna Gasho dalam penyemak imbas).

## Its detail

plugins-asks-nothing = Tidak mengendalikan sesi atau worktree
plugins-where = Tempat pemalam berjalan
plugins-where-everywhere = Dalam aplikasi dan pada setiap pelayan kerja
plugins-where-app = Dalam aplikasi sahaja
plugins-open-settings = Buka tetapan pemalam ini
plugins-enabled-at-once = Didayakan sebaik sahaja dipasang.
plugins-detail-installing = Memasang…
plugins-detail-updating = Mengemas kini…
plugins-detail-changing = Menukar…
plugins-update-to = Kemas kini kepada v{ $version }
plugins-enable = Dayakan
plugins-disable = Lumpuhkan
plugins-remove = Alih keluar
plugins-remove-link = Alih keluar (padam pautan)
plugins-disabled-everywhere = Pemalam ini dilumpuhkan, jadi tidak berjalan pada mana-mana pelayan kerja.
plugins-no-working-servers = Belum ada pelayan kerja yang didaftarkan.

## How its part on a working server stands

plugins-state-running = Berjalan
plugins-state-stopped = Sedang dimulakan
plugins-state-off = Dimatikan
plugins-state-old = gasho-daemon usang
plugins-state-failed = Gagal

## Before it is installed

plugins-install-ask = Pasang { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Pemalam didayakan sebaik sahaja dipasang, dan berjalan dengan kebenaran yang sama seperti skrin Gasho sendiri.
plugins-install-servers = Bahagian yang berjalan pada pelayan kerja akan berjalan pada semuanya, termasuk yang anda daftarkan kemudian.

## Removing it, with 元に戻す

plugins-removed = { $name } telah dialih keluar
plugins-restored = { $name } telah dipulihkan

## Its settings

plugins-setting-shared = Dikongsi oleh semua peranti
plugins-not-a-number = Masukkan nombor.

## Errors

plugins-not-installed-now = Tidak dapat memasangnya.
plugins-not-updated = Tidak dapat mengemas kininya.
plugins-not-updated-to = Tidak dapat mengemas kini kepada { $version }.
plugins-not-removed = Tidak dapat mengalih keluarnya.
plugins-failed-why = { $failed } { $why }
plugins-waiting = Perubahan lain masih berjalan.
plugins-is-missing = Pemalam ini tidak dipasang.
plugins-is-disabled = Pemalam ini dilumpuhkan.
plugins-api-unsupported = Versi API pemalam ini tidak disokong.
plugins-result-unknown = Sambungan ke pelayan Gasho terputus, jadi hasilnya tidak diketahui.
