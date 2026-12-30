# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Buka IntegratedBrowser
browser-close = Tutup IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Tab baharu
browser-close-tab = Tutup tab
browser-widen = Kembangkan menutupi perbualan
browser-put-beside = Letak semula di sebelah perbualan
browser-go-forward = Maju
browser-stop-loading = Hentikan
browser-more-actions = Lagi
browser-address-hint = URL atau nombor port

## The menu

browser-page-width = Lebar halaman
browser-width-of-panel = Lebar panel
browser-width-of-tablet = Tablet
browser-width-of-phone = Telefon
browser-open-in-default = Buka dalam penyemak imbas lalai
browser-clear-site-data = Kosongkan kuki dan data yang disimpan

## The pages offered

browser-ports = Port yang digunakan
browser-ports-of = Port yang digunakan pada { $server }
browser-recent-pages = Halaman terbaharu

## Why there is no page

browser-starting = Membuka penyemak imbas…
browser-not-opened = Tidak dapat membuka penyemak imbas
browser-no-chromium = Chromium tidak dipasang
browser-needs-chromium = Untuk menggunakan penyemak imbas, Chromium perlu dimuat turun ke { $server }.
browser-fetch-chromium = Muat turun Chromium
browser-fetching-chromium = Memuat turun Chromium
browser-unreachable = Tidak dapat menyambung ke { $place }
browser-port-unused = Tiada program pada { $server } yang menunggu sambungan pada port ini.
browser-open-place = Buka { $place }
browser-reconnecting = Menyambung semula ke pelayan Gasho…
browser-server-unknown = Tiada maklumat tentang pelayan kerja ini.
browser-old-daemon = gasho-daemon pada pelayan kerja ini terlalu lama untuk membuka penyemak imbas. Kemas kini gasho-daemon.
browser-session-gone = Sesi ini tiada pada pelayan kerja.

## Errors

browser-only-web = Hanya alamat http dan https boleh dibuka.
browser-address-unreadable = Tidak dapat membaca alamat ini.
browser-address-too-long = Alamat ini terlalu panjang.
browser-not-copied = Tidak dapat menyalin. { $error }
browser-copied-in-part = Teks yang dipilih panjang, jadi hanya 100,000 aksara pertama disalin.
browser-paste-too-long = Teks yang hendak ditampal terlalu panjang (maksimum 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = Hanya { $count } pilihan pertama dipaparkan

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Kosongkan kuki dan data yang disimpan?
browser-data-note = Anda akan dilog keluar daripada laman yang dibuka dalam penyemak imbas sesi “{ $session }”.
browser-data-clear-now = Kosongkan
browser-data-clearing = Mengosongkan…
browser-data-not-open = Penyemak imbas tidak dibuka.
