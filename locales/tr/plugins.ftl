# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Eklentiler
plugins-search = Ada veya özelliğe göre ara
plugins-tab-installed = Yüklü
plugins-tab-find = Göz at
plugins-tab-updates = Güncellemeler
plugins-none-match = Eşleşen eklenti yok.
plugins-none-to-update = Güncellenecek eklenti yok.
plugins-none-installed = Henüz yüklü eklenti yok.
plugins-no-catalog = GashoPlugins kataloğu yok.
plugins-catalog-loading = Katalog yükleniyor…
plugins-catalog-empty = GashoPlugins içinde eklenti yok.
plugins-catalog-not-loaded = Katalog henüz yüklenmedi.
plugins-on-server = Gasho sunucusunda yüklü eklentiler.
plugins-catalog-failed = Katalog yüklenemedi: { $why }

## Updating them all

plugins-update-all = Tümünü güncelle ({ $count })
plugins-updating-all = Güncelleniyor ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count } eklenti güncellensin mi?
plugins-update-all-how = Yeni sürümler GashoPlugins deposundan indirilir ve sırayla eskilerinin yerine konur. Her yeni sürüm, açık ekranlarda ve gasho-daemon’da hemen çalışmaya başlar.
plugins-update-all-failed-one = Güncellenemeyen eklenti olduğu gibi bırakılır ve kalanlarla devam edilir.
plugins-update-all-leaving = Bu ekrandan ayrılırsanız güncellenmekte olan eklenti tamamlanır ama sonrakiler güncellenmez.
plugins-confirm-update = Güncelle

## A card and its button

plugins-actions = { $count } işlem
plugins-asks = Gasho’dan yapmasını istediği işlemler
plugins-runs = Çalıştırdığı komutlar
plugins-install = Yükle
plugins-installing = Yükleniyor…
plugins-installed = Yüklendi
plugins-is-installed = Yüklü
plugins-update = Güncelle
plugins-updating = Güncelleniyor…
plugins-updated = Güncellendi

## What a plugin may do, one to a line

plugins-may-input = Oturumlara mesaj gönderme
plugins-may-launch = Oturum başlatma
plugins-may-remove-session = Oturum silme
plugins-may-remove-worktree = Worktree silme
plugins-may-notification = Oturum bildirimlerini alma
plugins-may-terminal = Terminal açma
plugins-may-process = Komut çalıştırma
plugins-may-github-read = GitHub’dan okuma
plugins-may-github-write = GitHub’a yazma
plugins-may-files-read = Depolardaki dosyaları okuma
plugins-may-session-read = Oturum konuşmalarını okuma
plugins-may-session-ask = Bir oturumun kopyasında soru sorma
plugins-permissions = İzinler: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Bir iş sunucusunda çalışmıyor.
plugins-old-daemon = Bir iş sunucusundaki gasho-daemon eski.
plugins-not-in-catalog = GashoPlugins kataloğunda yok.
plugins-absorbed = Artık Gasho’nun parçası. Eklentiyi kaldırın.
plugins-two-themes = Birden çok tema etkin, kullanılan tema: { $theme }. Kullanmadıklarınızı devre dışı bırakın.
plugins-version-needs-api = { $version } için API { $api } gerekir.
plugins-needs-api = Bu Gasho’da kullanılamaz (eklenti API { $api } gerekir).
plugins-disabled = Devre dışı.
plugins-in-development = Geliştiriliyor (klasörden bağlandı)
plugins-web-part = Ekranlara ekledikleri masaüstü uygulamasında çalışmaz (bunun için tarayıcıda Gasho’yu kullanın).

## Its detail

plugins-asks-nothing = Oturumlar ve worktree’ler üzerinde işlem yapmaz
plugins-where = Nerede çalışır
plugins-where-everywhere = Uygulamada ve tüm iş sunucularında
plugins-where-app = Yalnızca uygulamada
plugins-where-hub = Uygulamada ve Gasho sunucusunda
plugins-where-hub-and-everywhere = Uygulamada, Gasho sunucusunda ve tüm iş sunucularında
plugins-where-unknown = Uygulamanın dışında da çalışabilir
plugins-open-settings = Bu eklentinin ayarlarını aç
plugins-enabled-at-once = Yüklenir yüklenmez etkinleşir.
plugins-detail-installing = Yükleniyor…
plugins-detail-updating = Güncelleniyor…
plugins-detail-changing = Değiştiriliyor…
plugins-update-to = v{ $version } sürümüne güncelle
plugins-enable = Etkinleştir
plugins-disable = Devre dışı bırak
plugins-remove = Kaldır
plugins-remove-link = Kaldır (bağlantıyı sil)
plugins-disabled-everywhere = Devre dışı olduğundan hiçbir iş sunucusunda çalışmıyor.
plugins-no-working-servers = Henüz kayıtlı iş sunucusu yok.

## How its part on a working server stands

plugins-state-running = Çalışıyor
plugins-state-stopped = Başlatılıyor
plugins-state-off = Kapalı
plugins-state-old = gasho-daemon eski
plugins-state-failed = Başarısız

## Before it is installed

plugins-install-ask = { $name } yüklensin mi?
plugins-version-description = { $version } · { $description }
plugins-install-note = Yüklenir yüklenmez etkinleşir. Eklentiler, Gasho’nun kendi ekranlarıyla aynı izinlerle çalışır.
plugins-install-servers = İş sunucularında çalışan bölümü, sonradan kaydedecekleriniz de dahil tüm iş sunucularında çalışır.

## Removing it, with 元に戻す

plugins-removed = { $name } kaldırıldı
plugins-restored = { $name } geri getirildi

## Its settings

plugins-setting-shared = Tüm cihazlarda ortak
plugins-not-a-number = Bir sayı girin.

## Errors

plugins-not-installed-now = Yüklenemedi.
plugins-not-updated = Güncellenemedi.
plugins-not-updated-to = { $version } sürümüne güncellenemedi.
plugins-not-removed = Kaldırılamadı.
plugins-failed-why = { $failed } { $why }
plugins-is-missing = Eklenti yüklü değil.
plugins-is-disabled = Eklenti devre dışı.
plugins-api-unsupported = Eklenti API’sinin bu sürümü desteklenmiyor.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = Bu eklentinin uygulamada çalışan bir bileşeni (app) yok.
plugins-part-newer-api = Bu Gasho, eklenti API { $api } ve önceki sürümler için hazırlanmış uygulama bölümlerini çalıştırabilir (bu eklentininki { $wanted } için).
plugins-part-disabled = { $name } devre dışı.
plugins-part-unavailable = Uygulama bölümleri bu makinede çalıştırılamıyor.
plugins-part-not-here = Eklentilerin uygulama bölümleri bu ekranda çalıştırılamıyor.
plugins-part-no-wasmtime = wasmtime hazırlanamadı: { $error }
plugins-part-no-thread = Eklentinin iş parçacığı başlatılamıyor: { $error }
plugins-part-no-runtime = Eklentinin çalışma ortamı hazırlanamıyor: { $error }
plugins-part-stopped = Eklenti durdu.
plugins-part-panicked = Gasho eklentiyi çalıştırırken bir sorun oluştuğundan eklenti durduruldu.
plugins-part-failed = Bir sorun oluştu. Ayrıntılar için Gasho’nun günlüğüne bakın.
plugins-component-not-started = Bileşen başlatılamadı: { $error }
plugins-component-wrong-shape = Bileşenin biçimi doğru değil: { $error }
plugins-component-too-large = Bileşen çok büyük ({ $size } bayt).
plugins-component-unread = Bileşen okunamadı: { $error }
plugins-call-no-answer = Gasho sunucusu yanıt vermedi.
plugins-call-not-sent = Gasho sunucusuna gönderilemedi.
plugins-call-bad-json = Değer JSON değil.
plugins-log-call = { $name }: { $method }
plugins-view-missing = Bu görünüm artık yok. Yeniden açın.
plugins-view-unknown-part = Gasho’nun bu sürümü bu öğeyi gösteremiyor
plugins-view-bad-tree = Görünümün ağaç yapısı doğru biçimde değil.
plugins-view-no-part = Eklentinin bu görünümü gösteren bölümü şu anda çalışmıyor.
plugins-view-server-missing = Bu görünümün iş sunucusu bulunamıyor.
plugins-view-server-offline = { $server } ile bağlantı olmadığından bu görünüm gösterilemiyor.
plugins-view-unusable = { $server } üzerinde { $plugin } kullanılamadığından bu görünüm gösterilemiyor ({ $why }).
plugins-view-why-old = orada çalışan sürüm bunu gösteremiyor
plugins-view-why-not-there = orada yüklü değil
plugins-view-too-many = Çok fazla eklenti görünümü açık. Diğerlerini kapatın.
plugins-view-timed-out = Çok uzun sürdüğünden durduruldu.
plugins-view-session = Oturum { $id }
