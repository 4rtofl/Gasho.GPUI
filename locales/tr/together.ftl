# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho sunucusu
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count } iş sunucusu
together-names-senju = { $count } Senju
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } sürümü kullanılabilir
# { $names }: the list above, which ends in Latin letters…
together-summary-can = Güncellenebilir: { $names }
# …or does not.
together-summary-can-close = Güncellenebilir: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count } öğe { $version } sürümüne güncellensin mi?
# Where they do not all go to one version.
together-ask-all = { $count } öğe güncellensin mi?
together-ask-together = Hepsi aynı anda güncellenir. Bitene kadar (1–2 dakika) Gasho’yu kullanamazsınız. Oturumlar çalışmaya devam eder.
together-ask-back = Düzgün başlatılamayanlar otomatik olarak önceki sürüme geri döndürülür.
# Only when this app is one of them.
together-ask-app-last = Son olarak bu uygulama yeniden açılır. Göndermediğiniz metin varsa önce size sorulur.
# The last line of the dialog of one card's update.
together-ask-lock = Bitene kadar Gasho’yu kullanamazsınız.
together-ask-senju = “{ $name }” üzerindeki gasho-senju { $version } sürümüne güncellensin mi?
together-ask-senju-does = { $version } sürümünü yükler, bu sürüme geçip gasho-senju’yu yeniden başlatır. Bu başarısız olursa hiçbir şey değiştirilmez.
together-ask-senju-meanwhile = Yeniden başlatma sırasında (birkaç saniye) oturumlar bu Senju’yu kontrol edemez.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count } istem gönderilmeyi bekliyor. Geçiş, gönderme bitince yapılır. 5 dakika sonra hâlâ bekleyen istem varsa bu iş sunucusunun güncellemesi iptal edilir.
together-ask-requests = { $count } izin isteği cevap bekliyor. Yeniden başlatma sonrasında Gasho’dan cevaplanamayacağından terminalde veya resmî uygulamada cevaplayın.
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = Değişiklikleri GitHub’da gör
together-ask-run = Güncelle

## The panel over the whole window while the updates run

together-lock-title = { $count } öğe güncelleniyor
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = { $name } güncelleniyor
# …or does not.
together-lock-title-one-close = { $name } güncelleniyor
together-lock-sub = Bitene kadar Gasho’yu kullanamazsınız. Oturumlar çalışmaya devam eder.
together-lock-leaving = { $version } sürümüyle yeniden açılıyor…
together-lock-failed = Bazıları { $version } sürümüne güncellenemedi
together-lock-failed-sub = { $count } tanesi hâlâ önceki sürümde
together-lock-ready = { $version } sürümü hazır
together-lock-ready-sub = Uygulamayı yeniden açarsanız göndermediğiniz metinler kaybolur.
together-lock-ready-sub-files = Uygulamayı yeniden açarsanız göndermediğiniz metinler ve kaydetmediğiniz dosya değişiklikleri kaybolur.
together-lock-done = { $version } sürümüne güncellendi
together-lock-later = Sonra
together-lock-reopen = Yeniden aç
together-lock-close = Kapat

## A line of the panel: the step one update is at

together-step-starting = Güncelleme başlatılıyor
together-step-install = Yeni sürüm yükleniyor
together-step-check = Başlatılabildiği denetleniyor
together-step-check-hub = Başlatılabildiği ve veritabanını açabildiği denetleniyor
together-step-wait = Sıradaki istemlerin gönderilmesi bekleniyor
together-step-drain = Süren komutların bitmesi bekleniyor
together-step-restart = Geçiş yapılıp yeniden başlatılıyor
together-step-restart-hub = Geçiş yapılıp yeniden başlatılıyor
together-step-trial = Yeni sürüm deneniyor
# A step this version of the app does not know.
together-step-other = Sürüyor
together-step-download = { $version } sürümü indiriliyor (%{ $percent })
together-step-checking = { $version } sürümü denetleniyor…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Diğer güncellemelerin bitmesi bekleniyor
together-step-ready = { $version } sürümü hazır
together-step-leaving = { $version } sürümüyle yeniden açılıyor…
together-step-done = Güncellendi

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = { $version } sürümüne güncellenemedi ({ $error }). Hiçbir şey değiştirilmedi.
together-failed-plain = { $version } sürümüne güncellenemedi. Hiçbir şey değiştirilmedi.
together-rolled-back = { $from } başlatılamadığından otomatik olarak { $to } sürümüne dönüldü.
together-timed-out = { $version } sürümüne güncelleme 10 dakika sonra hâlâ bitmediğinden beklemekten vazgeçildi.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = { $version } sürümüne güncelleme başlatılamadı. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } sürümü kullanılabilir. Yeniden güncelleyin.
together-not-answered = Yanıt gelmedi.
together-gone = Kaydı kaldırıldığından güncellenemedi.

## A Senju's card

# In its 「…」.
together-senju-update = { $version } sürümüne güncelle
together-senju-cannot = Gasho’dan güncellenemez.
