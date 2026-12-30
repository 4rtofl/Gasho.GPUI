# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 jam
usage-week = Mingguan
usage-model-week = { $model } mingguan
usage-limit = Batas
usage-span-minutes = { $count } menit
usage-span-hours = { $count } jam
usage-span-days = { $count } hari

## The limits' names where there is room

usage-five-hour-limit = Batas 5 jam
usage-week-limit = Batas mingguan
usage-week-limit-all = Batas mingguan (semua model)
usage-week-limit-of = Batas mingguan ({ $name })
usage-five-hour-limit-of = Batas 5 jam ({ $name })
usage-plan-limit = Batas penggunaan
usage-span-limit = Batas { $span }
usage-span-limit-of = Batas { $span } ({ $name })

## When a limit starts again

usage-reset-done = Sudah direset
usage-reset-at = Direset pukul { $time }
usage-reset-on = Direset { $weekday }, { $date } pukul { $time }
usage-reset-in = { $time } lagi
usage-reset-until = hingga { $time }
usage-week-day = Sekarang: hari ke-{ $day } dari 7

## The footer

usage-reconnecting = Menghubungkan ulang…
usage-connected-tip = Terhubung ke server Gasho
usage-reconnecting-tip = Menghubungkan ulang ke server Gasho
usage-context = Konteks
usage-machine-memory = Memori { $machine }
usage-memory-unsupported = Tidak didukung

## The details the footer opens on

usage-memory-of = Memori { $machine }
usage-context-tokens = { $used } / { $size } token
usage-from-reply = Per balasan terakhir ({ $when })
usage-from-claude = Dibaca dari Claude.ai ({ $when })
usage-from-agy = Dibaca dari agy usage ({ $when })
usage-from-codex = Diterima dari Codex ({ $when })
usage-from-codex-plan = Diterima dari Codex, paket { $plan } ({ $when })
usage-offline = Server kerja sedang offline. Menampilkan nilai yang terakhir diterima.
usage-reading = Membaca batas penggunaan…
usage-reading-models = Membaca batas mingguan setiap model…
usage-none-yet = Pada paket Claude.ai, batas penggunaan muncul setelah balasan pertama.
usage-no-plan = Claude Code di server kerja ini tidak menggunakan paket Claude.ai, jadi tidak ada batas penggunaan.
usage-models-by-login = Batas mingguan setiap model tidak dapat dibaca dengan login Claude Code di server kerja ini.
usage-models-outdated = gasho-daemon di server kerja ini sudah usang, jadi tidak dapat membaca batas mingguan setiap model.
usage-models-not-shown = { $problem } Batas mingguan setiap model tidak dapat ditampilkan.
usage-read-again = Coba lagi

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Gagal menulis ke database (hub.db) selama { $since } (terakhir gagal { $last }). Tampilan tetap diperbarui dan Anda dapat terus bekerja, tetapi peristiwa, notifikasi, dan tindakan selama itu tidak dicatat. Periksa sisa ruang disk di mesin server Gasho, dan apakah hub.db dapat ditulisi. { $error }
