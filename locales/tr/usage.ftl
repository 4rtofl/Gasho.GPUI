# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 saatlik
usage-week = Haftalık
usage-model-week = { $model } haftalık
usage-limit = Sınır
usage-span-minutes = { $count } dakikalık
usage-span-hours = { $count } saatlik
usage-span-days = { $count } günlük

## The limits' names where there is room

usage-five-hour-limit = 5 saatlik sınır
usage-week-limit = Haftalık sınır
usage-week-limit-all = Haftalık sınır (tüm modeller)
usage-week-limit-of = Haftalık sınır ({ $name })
usage-five-hour-limit-of = 5 saatlik sınır ({ $name })
usage-plan-limit = Kullanım sınırı
usage-span-limit = { $span } sınır
usage-span-limit-of = { $span } sınır ({ $name })

## When a limit starts again

usage-reset-done = Sıfırlandı
usage-reset-at = Sıfırlanma: { $time }
usage-reset-on = Sıfırlanma: { $date } { $weekday }, { $time }
usage-reset-in = { $time } sonra
usage-reset-until = bitiş: { $time }
usage-week-day = Şu an: 7 günün { $day }. günü

## The footer

usage-reconnecting = Yeniden bağlanılıyor…
usage-connected-tip = Gasho sunucusuna bağlı
usage-reconnecting-tip = Gasho sunucusuna yeniden bağlanılıyor
usage-context = Bağlam
usage-machine-memory = { $machine } belleği
usage-memory-unsupported = Desteklenmiyor

## The details the footer opens on

usage-memory-of = { $machine } belleği
usage-context-tokens = { $used } / { $size } token
usage-from-reply = Son yanıt itibarıyla ({ $when })
usage-from-claude = Kaynak: Claude.ai ({ $when })
usage-from-agy = Kaynak: agy usage ({ $when })
usage-from-codex = Kaynak: Codex ({ $when })
usage-from-codex-plan = Kaynak: Codex, { $plan } planı ({ $when })
usage-offline = İş sunucusu çevrimdışı. Alınan son değerler gösteriliyor.
usage-reading = Kullanım sınırları okunuyor…
usage-reading-models = Modellerin haftalık sınırları okunuyor…
usage-none-yet = Claude.ai planında kullanım sınırları ilk yanıttan sonra görünür.
usage-no-plan = Bu iş sunucusundaki Claude Code bir Claude.ai planı kullanmadığından kullanım sınırı yok.
usage-models-by-login = Bu iş sunucusundaki Claude Code girişiyle modellerin haftalık sınırları okunamıyor.
usage-models-outdated = Bu iş sunucusundaki gasho-daemon, modellerin haftalık sınırlarını okuyamayacak kadar eski.
usage-models-not-shown = { $problem } Modellerin haftalık sınırları gösterilemiyor.
usage-read-again = Tekrar dene

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Veritabanına (hub.db) yazılamıyor ({ $since } önce başladı, son hata: { $last }). Ekranlar güncellenmeye ve çalışmaya devam eder ama bu sırada olaylar, bildirimler ve işlemler kaydedilmez. Gasho sunucusunun makinesinde boş disk alanını ve hub.db dosyasına yazılıp yazılamadığını denetleyin. { $error }
