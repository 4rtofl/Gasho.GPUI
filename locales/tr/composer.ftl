# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Varsayılan ({ $model })
composer-model-default-note = Claude Code’un varsayılan (önerilen) modeli
composer-model-opus-note = Karmaşık işler ve günlük görevler için
composer-model-fable-note = En zor sorunlar için
composer-model-sonnet-note = Basit işlerde verimli
composer-model-haiku-note = Kısa sorulara en hızlı yanıtlar
composer-model-now = Geçerli model
composer-model-api-note = API bağlantısının modeli (değiştirilemez)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Diğer modeller
composer-switches-on-send = Gönderdiğinizde değişir
composer-switches-on-send-simplify = Gönderdiğinizde değişir (Yanıtları sadeleştir: açık)
composer-switches-on-send-to = Gönderdiğinizde { $names } kullanılmaya başlar
composer-effort-low = Hıza öncelik verir
composer-effort-medium = Standart
composer-effort-high = Dikkatle düşünür
composer-effort-xhigh = Daha da dikkatle düşünür
composer-effort-max = Olabildiğince dikkatle düşünür
composer-effort-and-ultracode = Effort ve Ultracode
composer-tools-heading = Araçlar
composer-tools-both = Ultracode ve Fast
composer-tools-simplify = Yanıtları sadeleştir
composer-tools-simplify-on = Yanıtları sadeleştir (açık)
composer-tools-goal = Hedef
composer-tools-goal-about = Sonraki mesajı hedef yapar

## The message box

composer-placeholder = Ajan için bir istem yazın…
composer-chat-placeholder = Bir mesaj yazın…
composer-read-only = Bu oturuma Gasho’dan yazılamaz
composer-shell = Kabuk
composer-shell-tip = “!” ile başlayan metin, Claude Code’un kabuk modunda doğrudan kabuk komutu olarak çalıştırılır
composer-send = Gönder
composer-send-run = Çalıştır
composer-send-schedule = Zamanla
composer-send-stop = Durdur (Esc)
composer-session-starting = Oturumun başlaması bekleniyor…
composer-session-ended = Bu oturum sona erdi

## The line under the message box

composer-hint-send = { $keys } ile gönder
composer-hint-run = { $keys } ile kabuk komutunu çalıştır
composer-hint-break = { $keys } ile yeni satır
composer-hint-not-started-here = Bu oturum Gasho’dan başlatılmadığından buradan istem gönderilemez
composer-too-long = Mesajınız çok uzun. En fazla 20.000 karakter olabilir.
composer-waiting-to-send = { $count } mesaj bekliyor. İş bitince sırayla gönderilecek.
composer-waiting-elsewhere = Bu, Gasho’dan cevaplanamaz. Terminalde veya resmî uygulamada cevaplayın.
composer-unsent = Bağlantı kesildiğinden son isteminiz ulaşmamış olabilir.
composer-unsent-put-back = Mesaj kutusuna geri koy
composer-unsent-put-back-of = Mesaj kutusuna geri koy ({ $count } kaldı)
composer-session-no-model = Bu oturumda model değiştirilemez.
composer-session-no-effort = Bu oturumda Effort düzeyi değiştirilemez.
composer-session-no-ultracode = Bu oturumda Ultracode kullanılamaz.
composer-session-no-fast = Bu oturumda Fast kullanılamaz.
composer-model-no-model = Geçerli model kullanılırken başka modele geçilemez.
composer-model-no-effort = Geçerli modelde Effort düzeyi değiştirilemez.
composer-model-no-ultracode = Geçerli modelde Ultracode kullanılamaz.
composer-model-no-fast = Geçerli modelde Fast kullanılamaz.

## Attachments (src/attachment.rs)

composer-attach = Dosya ekle
composer-plus-tip = Dosya ekleme ve daha fazlası
composer-drop = Eklemek için bırakın
composer-attach-not-to-shell = Kabuk komutuna dosya eklenemez
composer-attach-shell = Kabuk komutuna dosya eklenemez.
composer-attach-shell-remove = Kabuk komutuna dosya eklenemez. Ekleri kaldırın.
composer-attach-too-many = En fazla { $count } dosya ekleyebilirsiniz
composer-attach-too-large = { $name } { $size } MB sınırını aşıyor
composer-attach-too-large-together = Ekler toplamda en fazla { $size } MB olabilir
composer-attach-too-large-to-send = Ekler toplamda en fazla { $size } MB olabilir.
composer-attach-unreadable = { $name } okunamadı: { $error }
composer-attach-folder = { $name } bir klasör olduğundan eklenemez
composer-attach-not-a-file = { $name } normal bir dosya olmadığından eklenemez
composer-attach-problems = { $first } (ve { $count } tane daha)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count } istem gönderildi
composer-waiting-cancel = İptal
composer-waiting-sending = Gönderiliyor…
composer-waiting-until-done = İş bitince gönderilecek
composer-waiting-until-done-turn = İş bitince gönderilecek · { $turn }. tur olacak
composer-waiting-for-step = Şu anki adımdan sonra ulaşacak · iptal edilemez
composer-waiting-until-step = Şu anki adımdan sonra ulaşacak
composer-waiting-for-answer = İsteği cevapladığınızda ulaşacak
composer-waiting-to-join = Önceki istemin işine katılacak

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = Mesaj zamanla
composer-schedule-at = { $date } { $hour }:{ $minute }
composer-schedule-sending = Gönderilme: { $time } ({ $left })
composer-schedule-soon = birazdan
composer-schedule-in-minutes = { $count } dk sonra
composer-schedule-in-hours = { $count } sa sonra
composer-schedule-in-hours-minutes = { $hours } sa { $minutes } dk sonra
composer-schedule-in-days = { $count } gün sonra
composer-schedule-in-days-hours = { $days } gün { $hours } sa sonra
composer-schedule-sends-note = { $sending }. Gasho kapalı olsa bile gönderilir.
composer-schedule-failed = { $time } için zamanlanan mesaj gönderilemedi
composer-schedule-change = Değiştir
composer-schedule-cancel = İptal
composer-schedule-dismiss = Kaldır
composer-schedule-no-files = Ekli mesajlar zamanlanamaz. Ekleri kaldırın veya zamanlamadan vazgeçin.
composer-schedule-no-goal = Hedef zamanlanamaz. Hedef’i kapatın veya zamanlamadan vazgeçin.
composer-schedule-past = Gönderilme zamanı geçti. Başka bir zaman seçin.
composer-schedule-not-kept = Zamanlanamadı.
composer-schedule-not-canceled = İptal edilemedi.
composer-schedule-heading = Mesaj zamanla
composer-schedule-edit-heading = Gönderilme zamanını değiştir
composer-schedule-time = Saat
composer-schedule-pick-later = Geçmiş bir zaman seçilemez.
composer-schedule-confirm = Onayla
composer-schedule-not-changed = Zaman değiştirilemedi.

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = { $turn }. tur · { $heading }
composer-next-if-stopped = Cevaplamadan durdurursanız gönderdiğiniz ilk istemle devam edilir
composer-next-if-denied = Reddederseniz gönderdiğiniz ilk istemle devam edilir

## A permission request

composer-permission-heading = İzin isteği
composer-permission-input = Girdi
composer-permission-allow = İzin ver
composer-permission-always = Her zaman izin ver ({ $what })
composer-permission-always-tip = Bundan sonra sormadan izin verir: { $what }
composer-permission-deny = Reddet
composer-permission-deny-claude = Claude çalışmayı durdurur ve sonraki isteminizi bekler
composer-permission-deny-agent = Reddettiğiniz { $agent } ajanına bildirilir, ajan da buna göre yanıt verir
composer-permission-old-daemon = Bu iş sunucusundaki gasho-daemon çok eski olduğundan Gasho’dan cevaplanamıyor. Terminalde veya resmî uygulamada cevaplayın.

## A question

composer-question-from = { $agent } soruyor
composer-question-many = İstediğiniz kadar seçin
composer-question-as-message = Bu soru doğrudan Gasho’dan cevaplanamaz. Cevapladığınızda terminaldeki soru kapatılır ve cevabınız Claude’a sonraki mesaj olarak gönderilir.
composer-question-answered = { $answered } / { $total } cevaplandı
composer-question-sent = Gönderildi
composer-question-answer = Cevapla
composer-question-answer-all = Tüm soruları cevaplayın
composer-question-stop = Cevaplamadan durdur
composer-question-stop-claude = Claude’u cevap vermeden durdurur. Claude sonraki isteminizi bekler.
composer-question-stop-agent = Cevap vermeden { $agent } ajanına döner
composer-question-bubble = ✋ Soru

## A question to answer in the terminal

composer-terminal-badge = Terminalde cevaplayın
composer-terminal-expired = Sorunun süresi dolduğundan artık Gasho’dan cevaplanamaz. Terminalde cevaplayın.
composer-terminal-undelivered = Bu soru Gasho’ya ulaşmadığından buradan cevaplanamaz. Terminalde cevaplayın.
composer-terminal-unanswerable = Bu soru artık Gasho’dan cevaplanamaz. Terminalde cevaplayın.
composer-terminal-attach = Bu oturumun terminalini açmak için iş sunucusunda bu komutu çalıştırın (çıkmak için Ctrl+]).
composer-terminal-list = Oturumların terminallerini listelemek için iş sunucusunda bu komutu çalıştırın.
composer-terminal-pick = Listede bu oturumun klasörüne ({ $folder }) ait adı bulun ve { $command } ile açın (çıkmak için Ctrl+]).
composer-terminal-pick-command = gasho-daemon attach <ad>
composer-open-official-app = Resmî uygulamada aç

## A plan to approve

composer-plan-heading = Plan onayı
composer-plan-question = { $agent } bir plan hazırladı. Bu planla devam edilsin mi?
composer-plan-auto = Evet, auto modunda
composer-plan-edits = Evet, her düzenlemeyi ben onaylayayım
composer-plan-edits-tip = Her dosya düzenlemesinde izin ister
composer-plan-revise = Neyin değişeceğini yaz
composer-plan-send = Gönder
composer-plan-stop = Durdur
composer-plan-stop-tip = Planı onaylamadan Claude’u durdurur. Claude sonraki isteminizi bekler.

## The work running in the background

composer-background-heading = Arka planda çalışanlar
composer-background-show = Arka planda çalışanları göster
composer-background-hide = Arka planda çalışanları gizle
composer-background-stop = Durdur
composer-background-stop-tip = Claude Code’un görev listesinde durdurur. Durdurulduğu Claude’a bildirilir.
composer-background-stop-all = Tümünü durdur
composer-background-stop-all-tip = Arka planda çalışan her şeyi durdurur
composer-background-stopping = Durduruluyor…

## A paused session coming back

composer-resuming = { $agent } sürdürülüyor.
composer-not-resumed = Sürdürülemedi: { $error }
composer-resume-again = Tekrar dene
