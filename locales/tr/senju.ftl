# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Görüntüle
senju-level-operate = Kontrol et
senju-level-use = Kullan
senju-level-view-note = Ekran görüntüsü alır ve yakınlaştırır
senju-level-operate-note = Tıklar, yazar, kaydırır vb. (görüntüleme de dahil)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Ekran izni
senju-ask-view = { $device } ekranını görüntüle
senju-ask-operate = { $device } ekranını kontrol et
senju-ask-use = { $device } ekranını kullan
senju-ask-operate-note = Kontrol, görüntülemeyi de içerir.
senju-ask-held = Kontrol şu anda “{ $session }” oturumunda. Kontrolü bu oturuma taşırsanız o oturum kontrolü kaybeder.
senju-answer-once = Yalnızca bu kez
senju-answer-once-tip = Yalnızca bu seferlik izin verir
senju-answer-session = Bu oturum için
senju-answer-session-view-tip = Bu oturum boyunca ekranı görüntüle
senju-answer-session-operate-tip = Bu oturum boyunca ekranı kontrol et
senju-answer-session-use-tip = Bu oturum boyunca ekranı kullan
senju-answer-move = Bu oturuma taşı
senju-answer-move-tip = Kontrolü bu oturuma taşır
senju-ask-refuse = Reddet
senju-ask-refuse-tip = Reddeder ve bu oturumda yeniden sormaz. Eklediğiniz not { $agent } ajanına iletilir.

## What a session is allowed, on its card on the home

senju-revoke = İzni kaldır
senju-grant = Ekran izni ver
senju-not-revoked = İzin kaldırılamadı.
senju-connection-lost = Bağlantı kesildiğinden sonuç bilinmiyor.

## The dialog that allows a session a screen

senju-grant-heading = Ekran izni ver
senju-grant-note = Bu oturumun, seçtiğiniz cihazın ekranını oturum sona erene kadar kullanmasına izin verir. İzni istediğiniz zaman oturumun kartından kaldırabilirsiniz.
senju-grant-device = Cihaz
senju-grant-no-device = Senju bulunan cihaz yok.
senju-grant-device-off = Cihazın ayarı: “{ $policy }”
senju-grant-level = Neler yapabilir
senju-grant-moves = Kontrol şu anda “{ $session }” oturumunda. İzin verirseniz kontrol bu oturuma geçer.
senju-grant-confirm = İzin ver
senju-grant-move = { $session } oturumundan taşı
senju-not-granted = İzin verilemedi.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Durduruldu
senju-needs-human = Cihaz başında işlem gerekiyor
senju-stopped-note = Durdurma anahtarı açık. Ekran araçlarına yapılan tüm çağrılar reddediliyor ve verilmiş izinler kaldırıldı.
senju-operator = Kontrol eden oturum: { $session }
senju-policy-heading = Oturumlara verilen izin
senju-policy-off = İzin verme
senju-policy-off-note = Hiçbir oturum kullanamaz ve izin de istemez
senju-policy-ask = Her zaman sor
senju-policy-ask-note = Hem görüntüleme hem kontrol için her oturumda sorar
senju-policy-view = Görüntülemeye izin ver
senju-policy-view-note = Görüntülemeye sormadan izin verir, kontrol için sorar
senju-policy-operate = Kontrole izin ver
senju-policy-operate-note = Hem görüntülemeye hem kontrole sormadan izin verir
