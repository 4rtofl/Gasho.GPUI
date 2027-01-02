# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orkestrasyon

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Bu oturum orkestratör olur: diğer ajanların ve modellerin oturumlarına iş verir, sonuçlarını bir araya getirir.
orchestration-commander-model = Orkestratörün modeli
orchestration-launch = Orkestrasyonla başlat…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } ({ $agent })
orchestration-limit-of-account = { $limit } ({ $agent }, { $account })
orchestration-limit-of-model = { $model } sınırı
orchestration-reached = { $limit } doldu.
orchestration-used = { $limit }: %{ $percent } kullanıldı.
orchestration-near = { $limit } dolmak üzere.
orchestration-as-reached = { $limit } dolduğu için
orchestration-as-used = { $limit } %{ $percent } oranında kullanıldığı için
orchestration-as-near = { $limit } dolmak üzere olduğu için
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Sınır zaten sıfırlandı.
orchestration-stays-once-usable = Model yeniden kullanılabilir olduğunda bu konuşmada devam edebilirsiniz
orchestration-stays-after-reset = Sınır sıfırlandıktan sonra bu konuşmada devam edebilirsiniz
orchestration-stays = Bu konuşmada olduğu gibi devam edebilirsiniz
orchestration-not-switched = “Bu modelde kal”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Orkestratör devri
orchestration-handoff-about = “Devret” düğmesine bastığınızda seçtiğiniz model yeni orkestratör olur. Adımların ne kadar ilerlediğini ve sürmekte olan işi devralıp devam eder. Bu konuşma silinmez.
orchestration-handoff-none = Şu anda devralabilecek model yok: hepsi ya kullanılamıyor ya da kullanım sınırına yaklaştı. Bu konuşma silinmez.
orchestration-handoff-best = Önerilen
orchestration-handoff-keep = Bu modelde kal
orchestration-handoff-go = Devret
orchestration-handoff-going = Devrediliyor…
orchestration-handoff-failed = İşlem tamamlanamadı. Yeniden deneyin.
orchestration-handoff-notice = “{ $session }” oturumunun devri: { $says }
orchestration-rerouted = { $from } yerine { $to } modeline geçildi
orchestration-trust = Klasöre güven
orchestration-trust-asks = Bu klasöre güvenilsin ve “{ $name }” başlatılsın mı?
orchestration-trust-about = Güvenirseniz Claude Code bu klasördeki dosyaları okuyup yazabilir ve komut çalıştırabilir. Klasördeki ayarlar ve hook’lar size sorulmadan çalışabilir. Claude Code seçiminizi hatırlar ve bu size bir daha sorulmaz.
orchestration-trust-changed = Claude Code’un uyarıları değişti, bu yüzden klasöre henüz güvenilmiyor. Yeni uyarıları kontrol edip yeniden yanıtlayın.
orchestration-trust-refusing = “Güvenme”: görev başlatılmaz ve orkestratöre bildirilir
orchestration-trust-refuse = Güvenme
orchestration-trust-go = Güven ve başlat
orchestration-trust-going = Başlatılıyor…
orchestration-trust-notice = “{ $name }” için klasöre güven: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } yüklü değil
orchestration-logged-out = { $agent } için giriş yapılmadı
orchestration-untold = { $agent } durumu denetlenemedi
orchestration-no-account = Böyle bir API bağlantısı yok

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count } rol · { $changed }
orchestration-value-built-in = yerleşik
orchestration-value-changed = değiştirildi
orchestration-needs-update = Güncelleme gerekiyor
orchestration-old-hub = Bunun için bu ayarları kaydedebilen bir Gasho sunucusu (gasho-hub) gerekir. Ayarları buradan değiştirmek için gasho-hub’ı güncelleyin.
orchestration-old-daemon = Hiçbir iş sunucusunda bu ayarları destekleyen bir gasho-daemon yok. Ayarları buradan değiştirmek için gasho-daemon’u güncelleyin.
orchestration-not-saved-yet = Burada gösterilenler henüz kaydedilmedi. Diğer cihazlarınız ve gasho-daemon hâlâ önceki ayarları kullanıyor.
orchestration-not-kept = Kaydedilemedi: { $why }
orchestration-discard = Değişiklikleri at
orchestration-save-again = Yeniden kaydet
orchestration-reset = Varsayılana dön
orchestration-reset-ask = Tüm orkestrasyon ayarları silinip yerleşik varsayılanlara dönülsün mü? Eklediğiniz roller ve düzenlediğiniz güçlü yönler de silinir.
orchestration-reset-confirm = Yerleşik varsayılanlara dön

## Its orchestrator

orchestration-commander = Orkestratör
orchestration-commander-about = Yeni oturum başlatırken “Orkestrasyon” seçeneğini açtığınızda önceden seçili gelen model
orchestration-commander-none = Belirlenmedi (oturum başlatılırken seçilir)
orchestration-own-model = Varsayılan model
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API bağlantısı)
orchestration-api-of = { $agent } API bağlantısı

## Its roles

orchestration-roles = Rollere göre modeller
orchestration-roles-about = Orkestratörün verdiği işlerin rolleri. Her rolü, yukarıdan aşağıya kullanılabilen ilk aday üstlenir. Tüm cihazlarda aynıdır.
orchestration-role = Rol
orchestration-role-model = Model
orchestration-role-and-model = Rol ve model
orchestration-role-own = Özel
orchestration-role-changed = Değiştirildi
orchestration-role-no-model = Şu anda kullanılabilecek model yok
orchestration-role-others = +{ $count } aday
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon, { $agent } modellerinin listesini bu ajana ilk kez iş verirken okur
orchestration-unread-short = Kullanılıp kullanılamayacağı henüz bilinmiyor
orchestration-role-reset = Bu rolü sıfırla
orchestration-role-delete = Bu rolü sil
orchestration-candidate-add = Model ekle…
orchestration-candidate-remove = Adaylardan kaldır
orchestration-role-new = Rol ekle
orchestration-role-new-name = Rol adı (ör. Çeviri)
orchestration-role-new-model = Model…
orchestration-role-new-add = Ekle
orchestration-role-no-name = Rol için bir ad girin.
orchestration-role-there = “{ $name }” zaten var.
orchestration-role-pick-model = Rol için bir model seçin.
orchestration-role-too-many = Toplamda en fazla { $max } rol değiştirebilir veya ekleyebilirsiniz.

## The Effort of a role

orchestration-effort-recommended = Önerilen
orchestration-effort-recommended-of = Önerilen ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Sabit
orchestration-effort-as-role = Rolle aynı
orchestration-effort-fixed-about = Orkestratör ne karar verirse versin bu düzeyde çalışır. Modelde bu düzey yoksa yakın bir düzey kullanılır.
orchestration-effort-about = Orkestratör, işin zorluğuna göre karar verir.
orchestration-effort-usual-about = Genellikle { $usual }. Orkestratör bunu işe göre değiştirebilir.
orchestration-effort-range-about = Genellikle { $usual }, zor işlerde { $hard }. Orkestratör bunu değiştirebilir.

## What the models are good at

orchestration-models = Modellerin güçlü yönleri
orchestration-models-about = Orkestratör, iş için model seçerken bunu okur. Tüm cihazlarda aynıdır.
orchestration-models-others = Diğer modeller ({ $count })
orchestration-models-none = Henüz bir şey yazılmadı
orchestration-tags = Güçlü yönleri (virgülle ayırın)
orchestration-tags-example = ör. hız, araştırma
orchestration-tags-too-many = En fazla { $max } güçlü yön girebilirsiniz.
orchestration-tag-too-long = Her güçlü yön en fazla { $max } karakter olabilir.
orchestration-note = Notlar
orchestration-note-example = ör. Rust kodu incelemede iyi
orchestration-model-reset = Yerleşik olana dön
orchestration-model-clear = Temizle

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Kullanım sınırına yaklaşıldığında
orchestration-limits-about = İşin durmaması için, sınırın ne kadarı kullanılınca başka bir modele geçileceği. Verilen işler otomatik olarak geçer, orkestratör içinse önce size sorulur. Tüm cihazlarda aynıdır.
orchestration-limits-worker = Verilen işler
orchestration-limits-worker-about = Bu orana ulaşılınca iş, otomatik olarak rolün sonraki adayına geçer
orchestration-limits-commander-about = Bu orana ulaşılınca başka bir modele devredilip devredilmeyeceği konuşmada size sorulur
orchestration-limits-default = %{ $share } (varsayılan)
