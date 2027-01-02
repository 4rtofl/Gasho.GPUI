# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Buka IntegratedBrowser
browser-close = Tutup IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Buka IntegratedBrowser ({ $agent } sedang mengawal)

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

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Tambah komen
browser-comment-end = Tamat (Esc)
browser-comment-hint = Tulis komen
browser-comment-post-now = Siar serta-merta
browser-comment-post = Siar
browser-comment-put = Tambah
browser-comment-delete = Padam
browser-comment-maybe-sent = Mungkin belum dihantar
browser-comments-show = Tunjukkan senarai komen
browser-comments-hide = Tutup senarai komen
browser-comments-post-all = Siar semua komen
browser-comments-post-all-now = Siar semua
browser-comments-count = { $count } komen
browser-comments-none = Tiada komen.
browser-comments-not-sent = Tidak dapat menghantar komen
browser-comments-not-sent-why = Tidak dapat menghantar komen. { $why }
browser-session-takes-none = Buat masa ini tiada apa-apa boleh dihantar ke sesi ini.
browser-comments-answer-first = Jawab soalan atau permintaan kebenaran dahulu, kemudian siarkan.
browser-comments-too-long = Paling banyak { $max } aksara boleh dihantar sekali gus. Kurangkan atau pendekkan komen.
browser-comment-post-now-not-kept = Tidak dapat menyimpan tetapan “Siar serta-merta”. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Lampirkan tangkapan skrin pada perbualan
browser-console-attach = Lampirkan pada perbualan
browser-console-errors = Konsol ({ $count } ralat)
browser-console-empty = Belum ada apa-apa.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } sedang mengawal
browser-agent-held = Anda sedang mengawal. { $agent } menunggu
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Ambil alih
# The button beside browser-agent-held.
browser-agent-give = Kembalikan kepada { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Menunjuk “{ $name }”
browser-cursor-click-of = Mengklik “{ $name }”
browser-cursor-click = Mengklik
browser-cursor-type-of = Menaip dalam “{ $name }”
browser-cursor-type = Menaip
browser-cursor-key-of = Menekan kekunci dalam “{ $name }”
browser-cursor-key = Menekan kekunci
browser-cursor-scroll-of = Menatal “{ $name }”
browser-cursor-scroll = Menatal
browser-cursor-navigate-of = Membuka “{ $name }”
browser-cursor-navigate = Membuka halaman
browser-cursor-read-of = Membaca “{ $name }”
browser-cursor-read = Membaca halaman
browser-cursor-console-of = Membaca konsol dalam “{ $name }”
browser-cursor-console = Membaca konsol
browser-cursor-screenshot-of = Mengambil gambar “{ $name }”
browser-cursor-screenshot = Mengambil tangkapan skrin

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Kebenaran penyemak imbas
browser-ask = Kawal { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Buka dan kawal { $site } dalam penyemak imbas sehingga sesi ini tamat

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Kosongkan kuki dan data yang disimpan?
browser-data-note = Anda akan dilog keluar daripada laman yang dibuka dalam penyemak imbas sesi “{ $session }”.
browser-data-clear-now = Kosongkan
browser-data-clearing = Mengosongkan…
browser-data-not-open = Penyemak imbas tidak dibuka.
