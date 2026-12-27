# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 jam
usage-week = 7 hari
usage-model-week = { $model } 7 hari
usage-limit = Had
usage-span-minutes = { $count } minit
usage-span-hours = { $count } jam
usage-span-days = { $count } hari

## The limits' names where there is room

usage-five-hour-limit = Had 5 jam
usage-week-limit = Had mingguan
usage-week-limit-all = Had mingguan (semua model)
usage-week-limit-of = Had mingguan ({ $name })
usage-five-hour-limit-of = Had 5 jam ({ $name })
usage-plan-limit = Had penggunaan
usage-span-limit = Had { $span }
usage-span-limit-of = Had { $span } ({ $name })

## When a limit starts again

usage-reset-done = Telah ditetapkan semula
usage-reset-at = Ditetapkan semula pada { $time }
usage-reset-on = Ditetapkan semula { $weekday }, { $date } pada { $time }
usage-reset-in = dalam { $time }
usage-reset-until = hingga { $time }
usage-week-day = Kini: hari ke-{ $day } daripada 7

## The footer

usage-reconnecting = Menyambung semula…
usage-connected-tip = Disambungkan ke pelayan Gasho
usage-reconnecting-tip = Menyambung semula ke pelayan Gasho
usage-context = Konteks
usage-machine-memory = Memori { $machine }
usage-memory-unsupported = Tidak disokong

## The details the footer opens on

usage-memory-of = Memori { $machine }
usage-context-tokens = { $used } / { $size } token
usage-from-reply = Setakat balasan terakhir ({ $when })
usage-from-claude = Dibaca daripada Claude.ai ({ $when })
usage-from-agy = Dibaca daripada agy usage ({ $when })
usage-from-codex = Diterima daripada Codex ({ $when })
usage-from-codex-plan = Diterima daripada Codex, pelan { $plan } ({ $when })
usage-offline = Pelayan kerja berada di luar talian. Memaparkan nilai terakhir yang diterima.
usage-reading = Membaca had penggunaan…
usage-reading-models = Membaca had mingguan setiap model…
usage-none-yet = Dengan pelan Claude.ai, had penggunaan muncul selepas balasan pertama.
usage-no-plan = Claude Code pada pelayan kerja ini tidak menggunakan pelan Claude.ai, jadi tiada had penggunaan.
usage-models-by-login = Had mingguan setiap model tidak dapat dibaca dengan log masuk Claude Code pada pelayan kerja ini.
usage-models-outdated = Versi gasho-daemon pada pelayan kerja ini terlalu lama untuk membaca had mingguan setiap model.
usage-models-not-shown = { $problem } Had mingguan setiap model tidak dapat dipaparkan.
usage-read-again = Cuba lagi

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Pangkalan data (hub.db) tidak dapat ditulis selama { $since } (kegagalan terakhir: { $last }). Skrin masih dikemas kini dan boleh digunakan, tetapi peristiwa, pemberitahuan dan tindakan tidak direkodkan sementara itu. Semak ruang cakera kosong pada mesin pelayan Gasho, dan sama ada hub.db boleh ditulis. { $error }
