# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = Otomasyonlar
reactions-automations-list = Tüm otomasyonlar
reactions-automations-none = Otomasyon yok. Oluşturmak için bir oturumda isteyin; örneğin “Bir PR incelendiğinde /auto-review-triage çalıştır.”
reactions-with-chrome = Chrome ile
reactions-with-chrome-tip = Başlattığı oturumlarda Claude in Chrome kullanılabilir
reactions-draft = Taslak (ne yapacağı ve ne zaman yapacağı henüz belirlenmedi)
reactions-conditions = Koşullar: { $conditions }
reactions-folder-undecided = Henüz belirlenmedi
reactions-prompt = İstem
reactions-working-server = İş sunucusu
reactions-last-run = En son
reactions-never-ran = Hiç çalışmadı

## The list of the Reactions

reactions-new = Yeni Reaction
reactions-group-draft = Taslaklar
reactions-group-enabled = Etkin
reactions-group-paused = Duraklatıldı
reactions-enabled = Etkin
reactions-paused = Duraklatıldı
reactions-none-yet = Henüz Reaction yok
reactions-none-yet-how = Bir emoji ve ad seçip oluşturun, ardından ne yapacağını ve ne zaman yapacağını konuşmasında belirleyin.
reactions-older-daemon = { $names } üzerindeki gasho-daemon eski olduğundan oradaki otomasyonlar burada gösterilmiyor. Bunları Reaction olarak görmek için gasho-daemon’u güncelleyin.

## A Reaction and its conversation

reactions-not-found = Bu Reaction bulunamıyor. Reaction silinmiş veya iş sunucusu çevrimdışı.
reactions-chat-preparing = Konuşma hazırlanıyor…
reactions-chat-failed = Konuşma hazırlanamadı.
reactions-offline = { $server } çevrimdışı. Yeniden bağlanınca konuşmaya kaldığınız yerden devam edebilirsiniz.
reactions-intro-draft = Ne yapacağını ve ne zaman yapacağını bu konuşmada belirleyin. Örneğin şunu yazın: “4rtofl/Gasho.Epic deposundaki bir PR için incelemede değişiklik istendiğinde, PR’ın worktree’sinde /auto-review-triage çalıştır.”
reactions-intro = Bu konuşmada Reaction’ın olayını, koşullarını ve istemini değiştirebilir veya Reaction’ı duraklatabilirsiniz. Her çalıştığında ne yaptığı buraya yazılır.
reactions-pause = Duraklat
reactions-resume = Sürdür
reactions-resume-undecided = Ne yapacağı ve ne zaman yapacağı belirlenince açabilirsiniz
reactions-run-now = Şimdi çalıştır
reactions-run-undecided = Ne yapacağı ve ne zaman yapacağı belirlenince çalıştırabilirsiniz
reactions-run-needs-pr = Bu Reaction bir PR dalının worktree’sinde çalıştığından PR olmadan şimdi çalıştırılamaz
reactions-run-needs-session = Bu Reaction, duran bir oturumun klasöründe çalıştığından böyle bir oturum olmadan şimdi çalıştırılamaz
reactions-edit = Adı ve emojiyi değiştir
reactions-delete-note = Konuşması da silinir.

## Its dialog

reactions-new-note = Kenar çubuğunda ve listede gösterilecek emojiyi ve adı seçin. Ne yapacağını ve ne zaman yapacağını, oluşturduktan sonra konuşmasında belirlersiniz.
reactions-edit-note = Kenar çubuğunda ve listede gösterilen emojiyi ve adı değiştirin.
reactions-emoji = Simge emojisi
reactions-no-emoji = Emoji yok (adın baş harfleri)
reactions-create = Oluştur
reactions-creating = Oluşturuluyor…
reactions-name-empty = Bir ad girin.
reactions-name-long = Ad en fazla { $max } karakter olabilir.
reactions-name-taken = Bu iş sunucusunda aynı adda bir Reaction zaten var.
reactions-not-created = Oluşturulamadı.
reactions-not-run = Çalıştırılamadı.

## What starts it (src/automation.rs)

reactions-when-review = { $repo } deposundaki bir PR incelendiğinde
reactions-when-checks = { $repo } deposundaki bir PR’da CI bittiğinde
reactions-when-comment-issue = { $repo } deposundaki bir issue’ya yorum yapıldığında
reactions-when-comment-pr = { $repo } deposundaki bir PR’a yorum yapıldığında
reactions-when-comment = { $repo } deposundaki bir issue’ya veya PR’a yorum yapıldığında
reactions-when-review-request = { $repo } deposundaki bir PR için inceleme istendiğinde
reactions-when-days = Her { $days } saat { $time }
reactions-when-every-day = Her gün saat { $time }
reactions-when-stopped-question = Bir oturum soru sorup durduğunda
reactions-when-stopped-ended = Bir oturum turunu bitirdiğinde
reactions-when-stopped-either = Bir oturum soru sorup durduğunda veya turunu bitirdiğinde
reactions-when-stopped = Bir oturum durduğunda
reactions-when-unknown = Gasho’nun bu sürümünün okuyamadığı bir tetikleyici
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = PR dalının worktree’si
reactions-folder-of-stopped = Duran oturumun klasörü

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = inceleyen: { $author }
reactions-if-approved = onaylandı
reactions-if-changes-requested = değişiklik istendi
reactions-if-commented = yorum yapıldı
reactions-if-verdict = karar: { $state }
reactions-if-body = metinde “{ $body }” geçiyor
reactions-if-success = denetimler başarılı
reactions-if-failure = denetimler başarısız
reactions-if-result = sonuç: { $state }
reactions-if-comment-by = yorum yapan: { $author }
reactions-requested-of = inceleme istenen: { $reviewer }
reactions-requested-of-me = inceleme istenen: siz
reactions-pr-of = PR sahibi: { $author }
reactions-if-session-in = { $folder } içindeki oturum
reactions-if-question = soruda “{ $body }” geçiyor
reactions-if-last-reply = son yanıtta “{ $body }” geçiyor
reactions-if-question-or-reply = soruda veya son yanıtta “{ $body }” geçiyor

## The event that ran it

reactions-event-review = İnceleme
reactions-event-checks = CI bitti
reactions-event-comment = Yorum
reactions-event-review-request = İnceleme isteği
reactions-event-question = Oturumdan gelen soru
reactions-event-turn-ended = Tur bitti
reactions-event-stopped = Oturum durdu
reactions-event-schedule = Zamanlama: { $time }
reactions-event-manual = Elle çalıştırıldı
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = onaylandı
reactions-verdict-changes-requested = değişiklik istendi
reactions-verdict-commented = yorum yapıldı
reactions-result-success = başarılı
reactions-result-failure = başarısız

## What came of a run

reactions-skipped-no-worktree = Worktree olmadığından atlandı
reactions-skipped-daily-limit = Günlük sınıra ulaşıldığından atlandı
reactions-not-started = Başlatılamadı
reactions-running = Çalışıyor
reactions-no-reply = Yanıt metni yok
reactions-open-session = Oturumu aç
reactions-session-ended = Oturum sona erdi

## The records of the runs

reactions-history = Geçmiş
reactions-history-note = Reactions çalıştırmalarının kayıtları
reactions-filter-automations = Ada veya olaya göre filtrele
reactions-filter = Ada veya olaya göre filtrele
reactions-runs = { $count } çalıştırma
reactions-no-runs = Henüz çalıştırma yok.
reactions-runs-shown = { $shown } / { $total } gösteriliyor
reactions-runs-more = { $count } tane daha göster
reactions-column-time = Zaman
reactions-column-automation = Otomasyon
reactions-column-event = Olay
reactions-column-result = Sonuç
reactions-sort-none = Sıralama: Varsayılan sıra
reactions-sort-time = Sıralama: Zaman
reactions-sort-automation = Sıralama: Otomasyon
reactions-sort-reaction = Sıralama: Reaction
reactions-name-deleted = { $name } (silindi)
reactions-history-not-loaded = Geçmiş yüklenemedi.
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = Olay:{ " " }
reactions-post-skipped = Atlandı
reactions-post-done = Tamamlandı
reactions-post-working = Çalışıyor…
reactions-post-no-reply = Yanıt metni yok.
