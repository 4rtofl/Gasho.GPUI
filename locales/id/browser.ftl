# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Buka IntegratedBrowser
browser-close = Tutup IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Buka IntegratedBrowser ({ $agent } memegang kendali)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = Tab baru
browser-close-tab = Tutup tab
browser-widen = Perluas menutupi percakapan
browser-put-beside = Kembalikan ke samping percakapan
browser-go-forward = Maju
browser-stop-loading = Hentikan
browser-more-actions = Lainnya
browser-address-hint = URL atau nomor port

## The menu

browser-page-width = Lebar halaman
browser-width-of-panel = Lebar panel
browser-width-of-tablet = Tablet
browser-width-of-phone = Ponsel
browser-open-in-default = Buka di browser default
browser-clear-site-data = Hapus cookie dan data tersimpan

## The pages offered

browser-ports = Port yang digunakan
browser-ports-of = Port yang digunakan di { $server }
browser-recent-pages = Halaman terbaru

## Why there is no page

browser-starting = Membuka browser…
browser-not-opened = Gagal membuka browser
browser-no-chromium = Chromium belum terinstal
browser-needs-chromium = Untuk menggunakan browser, Chromium perlu diunduh ke { $server }.
browser-fetch-chromium = Unduh Chromium
browser-fetching-chromium = Mengunduh Chromium
browser-unreachable = Tidak dapat terhubung ke { $place }
browser-port-unused = Tidak ada program di { $server } yang menunggu koneksi di port ini.
browser-open-place = Buka { $place }
browser-reconnecting = Menghubungkan kembali ke server Gasho…
browser-server-unknown = Tidak ada informasi tentang server kerja ini.
browser-old-daemon = gasho-daemon di server kerja ini sudah usang dan tidak dapat membuka browser. Perbarui gasho-daemon.
browser-session-gone = Sesi ini tidak ada di server kerja.

## Errors

browser-only-web = Hanya alamat http dan https yang dapat dibuka.
browser-address-unreadable = Tidak dapat membaca alamat ini.
browser-address-too-long = Alamat ini terlalu panjang.
browser-not-copied = Gagal menyalin. { $error }
browser-copied-in-part = Teks yang dipilih panjang, jadi hanya 100.000 karakter pertama yang disalin.
browser-paste-too-long = Teks yang akan ditempel terlalu panjang (maksimal 64 KB).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = Hanya menampilkan { $count } opsi pertama

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = Tambahkan komentar
browser-comment-end = Selesai (Esc)
browser-comment-hint = Tulis komentar
browser-comment-post-now = Langsung posting
browser-comment-post = Posting
browser-comment-put = Tambahkan
browser-comment-delete = Hapus
browser-comment-maybe-sent = Mungkin belum terkirim
browser-comments-show = Tampilkan daftar komentar
browser-comments-hide = Tutup daftar komentar
browser-comments-post-all = Posting semua komentar
browser-comments-post-all-now = Posting semua
browser-comments-count = { $count } komentar
browser-comments-none = Tidak ada komentar.
browser-comments-not-sent = Gagal mengirim komentar
browser-comments-not-sent-why = Gagal mengirim komentar. { $why }
browser-session-takes-none = Saat ini tidak dapat mengirim ke sesi ini.
browser-comments-answer-first = Jawab dulu pertanyaan atau permintaan izin, lalu posting.
browser-comments-too-long = Maksimal { $max } karakter dapat dikirim sekaligus. Kurangi atau persingkat komentar.
browser-comment-post-now-not-kept = Gagal menyimpan pengaturan “Langsung posting”. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Lampirkan tangkapan layar ke percakapan
browser-console-attach = Lampirkan ke percakapan
browser-console-errors = Konsol ({ $count } error)
browser-console-empty = Belum ada apa-apa.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } memegang kendali
browser-agent-held = Anda memegang kendali. { $agent } menunggu
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Ambil alih
# The button beside browser-agent-held.
browser-agent-give = Kembalikan ke { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Menunjuk “{ $name }”
browser-cursor-click-of = Mengeklik “{ $name }”
browser-cursor-click = Mengeklik
browser-cursor-type-of = Mengetik di “{ $name }”
browser-cursor-type = Mengetik
browser-cursor-key-of = Menekan tombol di “{ $name }”
browser-cursor-key = Menekan tombol
browser-cursor-scroll-of = Menggulir “{ $name }”
browser-cursor-scroll = Menggulir
browser-cursor-navigate-of = Membuka “{ $name }”
browser-cursor-navigate = Membuka halaman
browser-cursor-read-of = Membaca “{ $name }”
browser-cursor-read = Membaca halaman
browser-cursor-console-of = Membaca konsol di “{ $name }”
browser-cursor-console = Membaca konsol
browser-cursor-screenshot-of = Mengambil gambar “{ $name }”
browser-cursor-screenshot = Mengambil tangkapan layar

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Izin browser
browser-ask = Mengendalikan { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Membuka dan mengendalikan { $site } di browser selama sesi ini berlangsung

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Hapus cookie dan data tersimpan?
browser-data-note = Anda akan logout dari situs yang dibuka di browser sesi “{ $session }”.
browser-data-clear-now = Hapus
browser-data-clearing = Menghapus…
browser-data-not-open = Browser tidak terbuka.
