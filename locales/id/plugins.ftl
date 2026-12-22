# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugin
plugins-search = Cari nama atau fitur
plugins-tab-installed = Terinstal
plugins-tab-find = Jelajahi
plugins-tab-updates = Pembaruan
plugins-none-match = Tidak ada plugin yang cocok.
plugins-none-to-update = Tidak ada plugin yang perlu diperbarui.
plugins-none-installed = Belum ada plugin yang terinstal.
plugins-no-catalog = Katalog GashoPlugins tidak tersedia.
plugins-catalog-loading = Memuat katalog…
plugins-catalog-empty = GashoPlugins tidak memiliki plugin.
plugins-catalog-not-loaded = Katalog belum dimuat.
plugins-on-server = Plugin yang terinstal di server Gasho.
plugins-catalog-failed = Gagal memuat katalog: { $why }

## Updating them all

plugins-update-all = Perbarui semua ({ $count })
plugins-updating-all = Memperbarui ({ $index }/{ $total }): { $name }
plugins-update-all-ask = Perbarui { $count } plugin?
plugins-update-all-how = Versi baru diunduh dari GashoPlugins dan dipasang satu per satu. Masing-masing langsung berjalan, di halaman yang terbuka dan di gasho-daemon.
plugins-update-all-failed-one = Plugin yang gagal diperbarui dibiarkan apa adanya, dan sisanya dilanjutkan.
plugins-update-all-leaving = Jika Anda meninggalkan halaman ini, plugin yang sedang diperbarui akan diselesaikan, tetapi plugin setelahnya tidak diperbarui.
plugins-confirm-update = Perbarui

## A card and its button

plugins-actions = { $count } tindakan
plugins-asks = Tindakan yang diminta dari Gasho
plugins-install = Instal
plugins-installing = Menginstal…
plugins-installed = Terinstal
plugins-is-installed = Terinstal
plugins-update = Perbarui
plugins-updating = Memperbarui…
plugins-updated = Diperbarui

## What a plugin may do, one to a line

plugins-may-input = Mengirim pesan ke sesi
plugins-may-launch = Memulai sesi
plugins-may-remove-session = Menghapus sesi
plugins-may-remove-worktree = Menghapus worktree
plugins-may-notification = Menerima notifikasi sesi
plugins-may-terminal = Membuka terminal
plugins-permissions = Izin: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Tidak berjalan di server kerja.
plugins-old-daemon = Ada server kerja dengan gasho-daemon usang.
plugins-not-in-catalog = Tidak ada di katalog GashoPlugins.
plugins-absorbed = Kini menjadi bagian dari Gasho. Copot plugin ini.
plugins-two-themes = Dua tema atau lebih sedang aktif, dan yang digunakan adalah { $theme }. Nonaktifkan tema yang tidak Anda gunakan.
plugins-version-needs-api = { $version } memerlukan API { $api }.
plugins-needs-api = Tidak didukung Gasho ini (perlu API plugin { $api }).
plugins-disabled = Dinonaktifkan.
plugins-in-development = Dalam pengembangan (ditautkan dari folder)
plugins-web-part = Bagian tampilannya tidak berjalan di aplikasi desktop Gasho (gunakan Gasho di browser).

## Its detail

plugins-asks-nothing = Tidak melakukan tindakan pada sesi atau worktree
plugins-where = Tempat berjalan
plugins-where-everywhere = Di aplikasi dan semua server kerja
plugins-where-app = Hanya di aplikasi
plugins-open-settings = Buka pengaturan plugin ini
plugins-enabled-at-once = Langsung aktif setelah diinstal.
plugins-detail-installing = Menginstal…
plugins-detail-updating = Memperbarui…
plugins-detail-changing = Mengubah…
plugins-update-to = Perbarui ke v{ $version }
plugins-enable = Aktifkan
plugins-disable = Nonaktifkan
plugins-remove = Copot
plugins-remove-link = Copot (hapus tautan)
plugins-disabled-everywhere = Plugin ini dinonaktifkan, jadi tidak berjalan di server kerja mana pun.
plugins-no-working-servers = Belum ada server kerja yang terdaftar.

## How its part on a working server stands

plugins-state-running = Berjalan
plugins-state-stopped = Memulai
plugins-state-off = Nonaktif
plugins-state-old = gasho-daemon sudah usang
plugins-state-failed = Gagal

## Before it is installed

plugins-install-ask = Instal { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = Plugin langsung aktif setelah diinstal. Plugin berjalan dengan izin yang sama seperti tampilan Gasho sendiri.
plugins-install-servers = Bagian yang berjalan di server kerja akan berjalan di semua server kerja, termasuk yang Anda daftarkan nanti.

## Removing it, with 元に戻す

plugins-removed = { $name } dicopot
plugins-restored = { $name } dikembalikan

## Its settings

plugins-setting-shared = Berlaku di semua perangkat
plugins-not-a-number = Masukkan angka.

## Errors

plugins-not-installed-now = Gagal menginstal.
plugins-not-updated = Gagal memperbarui.
plugins-not-updated-to = Gagal memperbarui ke { $version }.
plugins-not-removed = Gagal mencopot.
plugins-failed-why = { $failed } { $why }
plugins-waiting = Perubahan lain masih berlangsung.
plugins-is-missing = Plugin belum terinstal.
plugins-is-disabled = Plugin dinonaktifkan.
plugins-api-unsupported = Versi API plugin ini tidak didukung.
plugins-result-unknown = Koneksi ke server Gasho terputus, jadi hasilnya tidak diketahui.
