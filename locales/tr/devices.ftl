# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Cihazlar
devices-machines = İş sunucuları
devices-browsers = Tarayıcılar
devices-add-machine = İş sunucusu kaydet
devices-add-browser = Tarayıcı kaydet
devices-shown-once-connected = Gasho sunucusuna bağlanınca gösterilir.
devices-no-machines = Henüz iş sunucusu yok
devices-no-senju = Henüz Senju yok

## The sentence at the top, and what it offers

devices-see-changes = Değişiklikleri gör
devices-update-all = Tümünü güncelle ({ $count })
devices-updating-all = Güncelleniyor ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = { $version } sürümüne güncelleniyor
devices-lost-machine = { $name } ile bağlantı kurulamıyor
devices-lost-machine-latin = { $name } ile bağlantı kurulamıyor
devices-lost-machine-since = Yeniden başlatılalı 2 dakikadan fazla oldu
devices-lost-hub = Gasho sunucusuyla bağlantı kurulamıyor
devices-lost-hub-since = Yeniden başlatılalı 2 dakikadan fazla oldu
devices-offline = Gasho sunucusuna bağlı değil
devices-offline-note = Yeniden bağlanınca güncel durum gösterilir
devices-some-not-updated = Bazıları güncellenemedi
devices-some-not-updated-to = Bazıları { $version } sürümüne güncellenemedi
devices-still-previous = { $count } tanesi hâlâ önceki sürümde
devices-not-logged-in = { $agent } için giriş yapılmadı
devices-not-logged-in-note = { $machine } üzerinde { $agent } kullanılamıyor
devices-db-failing = Gasho sunucusu veritabanına yazamıyor
devices-db-failing-note = Bu sırada olaylar, bildirimler ve işlemler kaydedilmez
devices-checking = En son sürümler denetleniyor
devices-update-out = { $version } sürümü kullanılabilir
devices-can-update = Güncellenebilir: { $names }
devices-update-by-command = Makinenin kendisinde komutla güncelleyin: { $names }
devices-machine-count = { $count } iş sunucusu
devices-updated-to = { $version } sürümüne güncellendi
devices-does-not-check = Bu Gasho sunucusu en son sürümleri denetlemiyor
devices-check-failed = En son sürümler denetlenemedi
devices-latest-unknown = En son sürümler henüz bilinmiyor
devices-all-latest = Her şey güncel
devices-checked = Son denetim: { $ago }
devices-check-now = Şimdi denetle

## The steps of an update

devices-step-install = Yeni sürüm yükleniyor
devices-step-check = Başlatılabildiği denetleniyor
devices-step-wait = Sıradaki istemlerin gönderilmesi bekleniyor
devices-step-restart = Geçiş yapılıp yeniden başlatılıyor
devices-step-trial = Yeni sürüm deneniyor
devices-step-unknown = Sürüyor
devices-hub-step-check = Başlatılabildiği ve veritabanını açabildiği denetleniyor
devices-hub-step-drain = Süren komutların bitmesi bekleniyor
devices-hub-step-restart = Geçiş yapılıp yeniden başlatılıyor
devices-hub-step-trial = Yeni sürüm deneniyor (yaklaşık 1 dakika; başlatılamazsa otomatik olarak önceki sürüme dönülür)
devices-trial = Yeni sürüm deneniyor (başlatılamazsa otomatik olarak önceki sürüme dönülür)
devices-trial-for = Yeni sürüm deneniyor (yaklaşık { $length }; başlatılamazsa otomatik olarak önceki sürüme dönülür)
devices-minutes = { $count } dakika
devices-seconds = { $count } saniye

## The cards

devices-hub-version-unknown = gasho-hub · sürüm bilinmiyor
devices-version-unknown = sürüm bilinmiyor
devices-not-connected-yet = Henüz bağlanmadı
devices-this-device = Bu cihaz
devices-last-seen = Son bağlantı
devices-queued = Sırada

## What a card says when something is to be done about it

devices-lost-machine-note = Yeniden başlatılalı 2 dakikadan fazla oldu ama hâlâ bağlantı kurulamıyor. İş sunucusunun günlüğüne bakın.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = Yeniden başlatılalı 2 dakikadan fazla oldu ama hâlâ bağlantı kurulamıyor. Gasho sunucusunun makinesindeki günlüğe bakın.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = Bu sürüm Gasho’dan güncellenemiyor. Bu komutla bir kez güncelleyin, sonrasında Gasho’dan güncelleyebilirsiniz.
devices-machine-install-to = Bu sürüm Gasho’dan { $version } sürümüne güncellenemiyor. Bu komutla bir kez güncelleyin, sonrasında Gasho’dan güncelleyebilirsiniz.
devices-hub-install = Bu sürüm Gasho’dan güncellenemiyor. Bu komutu bir kez çalıştırın, sonrasında Gasho’dan güncelleyebilirsiniz.
devices-cannot-update = Gasho’dan güncellenemez.
devices-update-failed = { $version } sürümüne güncellenemedi ({ $ago }). Hiçbir şey değiştirilmedi.
devices-rolled-back = { $from } başlatılamadığından otomatik olarak { $to } sürümüne dönüldü ({ $ago }).
devices-db-failed = Veritabanına (hub.db) yazılamıyor ({ $elapsed } önce başladı, son hata: { $ago }). Ekranlar güncellenmeye ve çalışmaya devam eder ama bu sırada olaylar, bildirimler ve işlemler kaydedilmez. Gasho sunucusunun makinesinde boş disk alanını ve hub.db dosyasına yazılıp yazılamadığını denetleyin.
devices-codex-old = Gasho ile test edilen { $version } sürümünden eski
devices-agy-missing = agy bulunamıyor (PATH’e koyun veya GASHO_AGY_BIN ile gösterin)
devices-agy-needs-hub = Kullanmak için Gasho sunucusunu { $version } veya sonraki bir sürüme güncelleyin

## The menu of a card

devices-menu-update = { $version } sürümüne güncelle
devices-menu-revert = { $version } sürümüne geri döndür
devices-unregister = Kaydı kaldır

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = “{ $name }” üzerindeki gasho-daemon { $version } sürümüne güncellensin mi?
devices-revert-machine-title = “{ $name }” üzerindeki gasho-daemon { $version } sürümüne geri döndürülsün mü?
devices-update-hub-title = Gasho sunucusu { $version } sürümüne güncellensin mi?
devices-revert-hub-title = Gasho sunucusu { $version } sürümüne geri döndürülsün mü?
devices-update-all-title = { $count } öğe güncellensin mi?
devices-update-all-title-to = { $count } öğe { $version } sürümüne güncellensin mi?
devices-update-run = Güncelle
devices-revert-run = Geri döndür
devices-update-starting = Başlatılıyor…
devices-changes-since = { $version } sonrasındaki değişiklikleri GitHub’da gör
devices-changes-tip = Değişiklikleri GitHub’da gör
devices-machine-switches = Zaten yüklü olan { $version } sürümüne geçer ve gasho-daemon’u yeniden başlatır.
devices-machine-installs = { $version } sürümünü yükler, başlatılabildiğini denetler, ardından bu sürüme geçip gasho-daemon’u yeniden başlatır. Bu başarısız olursa hiçbir şey değiştirilmez.
devices-machine-restart = Oturumlar çalışmaya devam eder. Yeniden başlatma sırasında (yaklaşık 10 saniye) Gasho bu iş sunucusundan bilgi alamaz.
devices-machine-goes-back = Yeni sürüm düzgün başlamazsa ({ $length } içinde durursa) otomatik olarak önceki sürüme dönülür.
devices-inputs-wait = { $count } istem gönderilmeyi bekliyor. Geçiş, gönderme bitince yapılır. 5 dakika sonra hâlâ bekleyen istem varsa güncelleme iptal edilir.
devices-inputs-wait-one = { $count } istem gönderilmeyi bekliyor. Geçiş, gönderme bitince yapılır. 5 dakika sonra hâlâ bekleyen istem varsa bu iş sunucusunun güncellemesi iptal edilir.
devices-requests-wait = { $count } izin isteği cevap bekliyor. Yeniden başlatma sonrasında Gasho’dan cevaplanamayacağından terminalde veya resmî uygulamada cevaplayın.
devices-hub-switches = Zaten yüklü olan { $version } sürümüne geçer ve Gasho sunucusunu yeniden başlatır.
devices-hub-installs = { $version } sürümünü yükler, başlatılabildiğini ve veritabanını (bir kopyasını) açabildiğini denetler, ardından bu sürüme geçip Gasho sunucusunu yeniden başlatır. Bu başarısız olursa hiçbir şey değiştirilmez.
devices-hub-drains = Yeniden başlatmadan önce, süren komutların bitmesi beklenir (oturuma gönderme, oturum başlatma, eklenti ekleme vb.). Bu sırada yeni komut alınmaz; komutlar 2 dakika sonra hâlâ bitmemişse güncelleme iptal edilir.
devices-hub-restart = Yeniden başlatma sırasında (birkaç saniye) Gasho’ya bağlanamazsınız. Oturumlar iş sunucularında çalışmaya devam eder.
devices-hub-goes-back = Yeni sürüm düzgün başlamazsa (1 dakika içinde durursa) otomatik olarak önceki sürüme dönülür.
devices-hub-reloads = Açık sayfalar, yeniden bağlanınca yeni ekranlarla yeniden yüklenir. Mesaj kutusunda gönderilmemiş taslak olan sayfa, yeniden yüklemeden önce sorar.
devices-update-all-note = Yukarıdan aşağıya sırayla güncellenir. Oturumlar çalışmaya devam eder. Bu ekrandan ayrılırsanız kalanlar güncellenmez.

## Why an update did not go

devices-already-starting = Güncelleme zaten başlatılıyor
devices-start-unconfirmed = Güncellemenin başladığı doğrulanamadı.
devices-start-failed = Güncelleme başlatılamadı.
devices-start-failed-why = Güncelleme başlatılamadı
devices-not-started = { $version } sürümüne güncelleme başlatılamadı. { $why }
devices-gave-up = { $version } sürümüne güncelleme 10 dakika sonra hâlâ bitmediğinden beklenmeden sonrakine geçildi.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Cihaz listesinde ve kenar çubuğunda gösterilen adı değiştirir. Tüm cihazlarda aynı ad gösterilir.
devices-rename-note = Cihaz listesinde gösterilen adı değiştirir. Tüm cihazlarda aynı ad gösterilir.
devices-unregistering = Kayıt kaldırılıyor…
devices-unregister-this-title = Bu cihazın kaydı kaldırılsın mı?
devices-unregister-this-note = Bu, şu anda kullandığınız cihaz (“{ $name }”). Kaydını kaldırırsanız kayıt ekranına dönersiniz ve cihazı yeniden kaydedene kadar Gasho’yu burada kullanamazsınız.
devices-unregister-title = { $device } kaydı kaldırılsın mı?
devices-unregister-note = Yeniden kaydedilene kadar kullanılamaz.
devices-named = “{ $name }” { $kind }
devices-kind-machine = iş sunucusu
devices-kind-browser = tarayıcı

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Cihaz kaydet
devices-tab-browser = Tarayıcı
devices-tab-machine = İş sunucusu
devices-code-new = Kod al
devices-code-issuing = Kod alınıyor…
devices-code-failed = Kod alınamadı.
devices-code-left = { $time } kaldı
devices-code-expired = Süresi doldu
devices-code-again = Yeni kod al
devices-register-browser = Yeni cihazda Gasho’yu açıp bu kodu girin.
devices-register-machine = Kaydetmek istediğiniz makinede bu komutu çalıştırın.
devices-register-copy = Kayıt kodunu kopyala

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count } konuşmadaki Claude Code kapatıldı. Bunları, sekmelerin solundaki geçmiş konuşmalardan Gasho’da yeniden açabilirsiniz.
