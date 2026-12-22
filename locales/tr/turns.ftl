# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Tamamlandı
turns-state-ask = Soru
turns-state-wait = Bekliyor
turns-state-working = Çalışıyor
turns-state-progress = Sürüyor
turns-state-post = Gönderi

## What the message box says while it is empty

turns-placeholder-reaction = Ne yapacağını ve ne zaman yapacağını yazın
turns-placeholder-next = Devam etmek için istem gönderin
turns-placeholder-next-number = Gönderince { $turn }. tur başlar ve en son tura geçilir
turns-placeholder-interrupt = Ajan çalışırken istem gönderin
turns-placeholder-interrupt-number = Gönderince { $turn }. turdaki işe eklenir
turns-placeholder-after-work = Bu işten sonra gönderilecek istem
turns-placeholder-after-work-number = Gönderince bu işten sonra { $turn }. tur başlar

## The button to the latest turn, over the message box

turns-latest = En son tura dön ({ $turn }. tur)
turns-latest-working = { $turn }. tur üzerinde çalışıyor · Görüntüle
turns-latest-waiting = { $turn }. tur sizi bekliyor · Görüntüle
turns-latest-ask = { $turn }. turda size bir soru var · Görüntüle
turns-latest-done = { $turn }. tur tamamlandı · Görüntüle

## The row of the turns, and what shows over one the pointer is on

turns-earlier = Önceki { $count } tur
turns-preview = { $turn }. tur · { $from } → { $to }
turns-preview-state = { $turn }. tur · { $state } · { $from } → { $to }
turns-preview-prompt = Siz: { $prompt }

## The list of the turns

turns-list = Liste
turns-list-all = { $count } tur, en yeni başta
turns-list-found = { $count } tur
turns-list-none = Eşleşen tur yok
turns-list-gap = — { $from } ile { $to } arasında tur yok

## A turn's page

turns-heading = { $turn }. tur · Siz
turns-heading-at = { $turn }. tur · Siz · { $time }
turns-heading-post = { $turn }. tur · { $name } çalıştı · { $time }
turns-post-event = Olay: { $event }
turns-post-ran = { $name } çalıştı
turns-answers-ask = { $turn }. turdaki soruyu cevaplar
turns-answered-by = Cevabınız: “{ $prompt }” ({ $turn }. tur)
turns-took = { $time } · { $minutes } dk
turns-added = Eklendi
turns-added-at = Eklendi · alındı: { $time }
turns-stop-hook = Stop hook’u ile sürdürüldü
turns-steps-hidden = Gösterilmeyenler: { $said } ara mesaj ve { $tools } araç çağrısı
turns-steps-show = Göster
turns-steps-hide = Gizle

## A turn just sent, or under way

turns-sent-sending = Gönderiliyor…
turns-sent-starting = İşe başlanıyor…
turns-working-tool = Çalışıyor · { $call }. araç çağrısı
turns-answer-comes = İş bitince yanıt burada görünecek.
turns-waiting = Sizi bekliyor
turns-waiting-tip = Mesaj kutusunda cevaplayın

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = İzin verildi: { $what }
turns-answer-always = Her zaman izin verildi: { $what }
turns-answer-deny = Reddedildi: { $what }
turns-answer-question = Soru cevaplandı: { $what }
turns-answer-approve = Plan onaylandı
turns-answer-revise = Planda değişiklik istendi: { $what }

## Skills

turns-skill = Beceri
turns-skill-started = { $skill } başlatıldı
turns-skills-used = Kullanılan beceriler
turns-skill-by-person = Siz yazdınız
turns-skill-by-claude = Claude kullandı
turns-skill-args = Argümanlar
turns-skill-tools = Çalışırken { $count } araç çağrısı
turns-skill-using = { $skill } kullanılıyor
turns-skill-using-since = { $skill } kullanılıyor · başlangıç: { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Oluşturuluyor
turns-reply-complete = Tamamlandı
turns-reply-error = Hata
turns-reply-cancelled = Yarıda kesildi
turns-working-since = Çalışıyor · başlangıç: { $time }
turns-reply-haiku = Başlığı Haiku yazdı
turns-reply-regenerate = Yeniden oluştur
turns-reply-not-regenerated = Yanıt yeniden oluşturulamadı: { $error }
turns-reply-not-sent = İstem gönderilemedi.
turns-reply-maybe-sent = İstem gönderilmemiş olabilir. Konuşmada yoksa yeniden deneyin.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP, hesap ayarlarında etkin
turns-cvp-on = CVP etkin

## What the agent does while it works

turns-now = Şu anda
turns-awaiting-what = Beklenen
turns-awaiting-then = Ardından
turns-told = Yazdıkları
turns-activity-empty = Henüz bir şey yapılmadı
turns-activity-waiting = Beklemede
turns-activity-more = { $count } adım daha
turns-activity-less = Daha az göster

## Its steps, and the tool calls in them

turns-steps = Adımlar
turns-steps-done = { $done } / { $count } tamamlandı
turns-waiting-steps = Adımlar
turns-waiting-steps-at = Adım { $step } / { $steps }
turns-step-tools = { $count } araç çağrısı
turns-step-errors = { $count } hata
turns-step-running = Çalışıyor
turns-step-success = Başarılı
turns-step-error = Hata
turns-step-stopped = Durdu
turns-step-no-result = Sonuç yok
turns-step-said = Ara mesaj
turns-step-args = Argümanlar
turns-step-no-args = (Yok)

## What runs in the background

turns-background = Arka planda çalışanlar
turns-background-still = Hâlâ çalışanlar
turns-task-monitor = İzleme
turns-task-agent = Alt ajan
turns-task-workflow = İş akışı
turns-task-shell = Kabuk
turns-task-since = { $time } önce başladı
turns-task-stop = Durdur
turns-task-stopping = Durduruluyor…
turns-task-stop-tip = Claude Code’un görev listesinde durdurur ve Claude’a bildirir
