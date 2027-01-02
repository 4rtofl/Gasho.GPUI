# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App güncellenebilir
machines-can-update-both = Gasho App ve { $count } makine güncellenebilir
machines-can-update = { $count } makine güncellenebilir
machines-update-all = Tümünü güncelle
machines-checking = En son sürümler denetleniyor
machines-all-latest = Her şey güncel
machines-updating = Güncelleniyor
machines-restarting = Yeniden başlatılıyor
machines-coming = Daemon yükleniyor

## The page of a machine

machines-not-reached = Güç ve ağ bağlantısında sorun yoksa Daemon’u yeniden başlatın.
machines-restart = Daemon’u yeniden başlat
machines-software = Yazılımlar
machines-screen = Ekran kontrolü
machines-connection = Bağlantı ve sürümler
machines-edit = Düzenle
machines-unregister-title = “{ $name }” kaydı kaldırılsın mı?

## The devices that are no machine

machines-devices = Diğer cihazlar
machines-device-add = Cihaz ekle
machines-devices-none = Kayıtlı cihaz yok.
machines-device-add-title = Cihaz ekle
machines-device-add-note = Yeni cihazda Gasho’yu açıp aktarma sunucusunun adresini ve bu kodu girin.
machines-device-address = Adres
machines-device-code = Kayıt kodu

## Updating (src/ui/trial/update_together.rs)

machines-update-to = { $version } sürümüne güncellensin mi?
machines-update-one = { $name } { $version } sürümüne güncellensin mi?
machines-update-one-close = { $name } { $version } sürümüne güncellensin mi?
machines-update-lock = Bitene kadar (1–2 dakika) Gasho’yu kullanamazsınız.
machines-update-goes-on = Oturumlar çalışmaya devam eder.
machines-update-app-last = Son olarak Gasho App yeniden açılır.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = makineler güncelle güncelleme Gasho App Daemon Senju ajanlar oturum aç giriş kayıt kodu
machines-shown-once-connected = Aktarma sunucusuna bağlanınca gösterilir.
machines-none = Henüz makine yok
machines-count = { $count } makine
machines-lost-relay = Aktarma sunucusuyla bağlantı kurulamıyor
machines-offline = Aktarma sunucusuna bağlı değil
machines-db-failing = Aktarma sunucusu veritabanına yazamıyor
machines-does-not-check = Bu aktarma sunucusu en son sürümleri denetlemiyor
machines-lost-note = Yeniden başlatılalı 2 dakikadan fazla oldu ama hâlâ bağlantı kurulamıyor. Makinenin günlüğüne bakın.
machines-lost-relay-note = Yeniden başlatılalı 2 dakikadan fazla oldu ama hâlâ bağlantı kurulamıyor. Aktarma sunucusunun makinesindeki günlüğe bakın.
machines-db-failed = Veritabanına (hub.db) yazılamıyor ({ $elapsed } önce başladı, son hata: { $ago }). Ekranlar güncellenmeye ve çalışmaya devam eder ama bu sırada olaylar, bildirimler ve işlemler kaydedilmez. Aktarma sunucusunun makinesinde boş disk alanını ve hub.db dosyasına yazılıp yazılamadığını denetleyin.
machines-agy-needs-relay = Kullanmak için aktarma sunucusunu { $version } veya sonraki bir sürüme güncelleyin
machines-update-relay-title = Aktarma sunucusu { $version } sürümüne güncellensin mi?
machines-revert-relay-title = Aktarma sunucusu { $version } sürümüne geri döndürülsün mü?
machines-restart-note = Oturumlar çalışmaya devam eder. Yeniden başlatma sırasında (yaklaşık 10 saniye) Gasho bu makineden bilgi alamaz.

machines-gassho-on = Gassho modu açık
machines-gassho-turn-off = Kapat
machines-gassho-switched-on = Gassho modu açıldı. Yanıtlardaki tek emoji 🙏 olacak.
machines-gassho-switched-off = Gassho modu kapatıldı.
machines-gassho-not-saved = Gassho modu ayarı kaydedilemedi. { $error }
