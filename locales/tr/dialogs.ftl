# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = Bunu kullanmak için { $name } üzerindeki gasho-daemon’u 0.9.0 veya sonraki bir sürüme güncelleyin.
dialogs-working-server = İş sunucusu
dialogs-sessions = { $count } oturum
dialogs-rename-run = Yeniden adlandır
dialogs-renaming = Yeniden adlandırılıyor…
dialogs-not-renamed = Yeniden adlandırılamadı
dialogs-not-deleted = Silinemedi
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = Oturum bulunamadı

## Registering repositories

dialogs-repos-title = Depo ekle veya kaldır
dialogs-repos-note = Eklediğiniz bir deponun worktree’leri, Gasho’da konuşma olmasa bile kenar çubuğunda görünür. Her iş sunucusunun kendi depoları vardır.
dialogs-repos-no-server = İş sunucusu yok.
dialogs-repos-old = Bu iş sunucusundaki gasho-daemon, depo ekleyemeyecek kadar eski. gasho-daemon’u güncelleyin.
dialogs-repos-offline = Bağlanınca, eklediğiniz depolar burada görünür.
dialogs-repos-none = Eklenmiş depo yok.
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = Kaldır
dialogs-repos-unregistering = Kaldırılıyor…
dialogs-repos-not-unregistered = Kaldırılamadı.
dialogs-repos-offered = Eklenebilecek depolar
dialogs-repos-search = Depo adına veya yoluna göre filtrele
dialogs-repos-no-match = Eşleşen depo yok.
dialogs-repos-offers-old = Bu iş sunucusundaki gasho-daemon, depo öneremeyecek kadar eski. Önerileri görmek için gasho-daemon’u güncelleyin.
dialogs-repos-none-trusted = Claude Code’un güvendiği klasörlerde Git deposu yok.
dialogs-repos-all-registered = Claude Code’un güvendiği klasörlerdeki tüm depolar zaten ekli.
dialogs-repos-other-folder = Listede olmayan bir klasör ekleyin (bir worktree veya worktree’lerin bulunduğu bir klasör seçerseniz bunların deposu eklenir)
dialogs-repos-register = Ekle
dialogs-repos-not-absolute = Klasörün mutlak yolunu girin.
dialogs-repos-registered = Eklendi: { $path }
dialogs-repos-not-registered = Eklenemedi.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Bu depo kaldırılsın mı?
dialogs-repo-unregister-does = { $name } deposunu, { $server } üzerine eklenen depolar arasından kaldırır. Klasörleri ve dosyaları silinmez.
dialogs-repo-unregister-staying = Oturumu olan { $count } worktree ({ $sessions }) bundan sonra da listede kalır.
dialogs-repo-unregister-leaving = Oturumu olmayan { $count } worktree listeden çıkar.
dialogs-repo-unregister-run = Kaldır
dialogs-repo-unregister-running = Kaldırılıyor…
dialogs-repo-unregister-failed = Depo kaldırılamadı.

## Naming a worktree, and several at once

dialogs-worktree-name-note = Kenar çubuğu, tüm cihazlarda dal adı yerine bu adı gösterir. Dal adına dönmek için adı temizleyin.
dialogs-worktree-name-clear = Adı temizle
dialogs-worktree-names-title = { $count } worktree’yi yeniden adlandır
dialogs-worktree-names-note = Aranan metni, geçerli adlarda (adı olmayanlarda dal adında) geçtiği her yerde değiştirir.
dialogs-worktree-names-search = Aranan
dialogs-worktree-names-replace = Yeni değer
dialogs-worktree-names-cleared = { $branch } (ad temizlendi)
dialogs-worktree-names-unchanged = Değişiklik yok
dialogs-worktree-names-run = Yeniden adlandır ({ $count })

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Bu worktree silinsin mi?
dialogs-worktree-remove-does = Diskteki dosyaları siler (git worktree remove).
dialogs-worktree-remove-ends = İçindeki { $count } oturumu sonlandırır ve diskteki dosyaları siler (git worktree remove).
dialogs-worktree-remove-ends-claude = İçindeki { $count } oturumda Claude Code’u kapatır ve diskteki dosyaları siler (git worktree remove).
dialogs-worktree-remove-stops = { " " }Hâlâ çalışan oturumların işi yarıda kalır.
dialogs-worktree-remove-kept = Konuşmalar { $server } üzerinde kalır.
dialogs-worktree-remove-branch = { $branch } yerel dalını da sil
dialogs-worktree-remove-forced = Değişiklikleri at ve sil
dialogs-worktree-no-branch = (yok)
dialogs-changes-uncommitted = { $count } commit edilmemiş değişiklik
dialogs-changes-unpushed = { $count } push edilmemiş commit
dialogs-worktree-kept = Şunları içerdiğinden silinmedi: { $changes }. Silerseniz bunlar kaybolur.
dialogs-worktree-removing = Siliniyor.
dialogs-worktree-server-gone = İş sunucusu artık listede değil.
dialogs-bulk-remove-title = { $count } worktree silinsin mi?
dialogs-bulk-remove-kept = Konuşmalar kendi iş sunucularında kalır.
dialogs-bulk-remove-left-out = Silinmeyecek worktree’ler
dialogs-bulk-remove-branches = Yerel dallarını da sil
dialogs-bulk-remove-has = { $changes } içeriyor
dialogs-bulk-remove-with-changes = { $count } worktree, commit edilmemiş değişiklikler veya push edilmemiş commit’ler içerdiğinden silinmedi. Silerseniz bunlar kaybolur.
dialogs-bulk-remove-done = Silindi
dialogs-bulk-remove-run = { $count } worktree’yi sil
dialogs-bulk-remove-running = Siliniyor… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Bu worktree’nin konuşmaları Gasho’ya taşınsın mı?
dialogs-end-outside-note = Gasho dışında (Orca’da veya bir terminalde) açık olan şu konuşmalarda Claude Code’u kapatır.
dialogs-end-outside-working = Gasho dışında (Orca’da veya bir terminalde) açık olan şu konuşmalarda Claude Code’u kapatır. Hâlâ çalışan konuşmaların işi yarıda kalır.
dialogs-end-outside-kept = Konuşmalar { $server } üzerinde kalır. Devam etmek istediklerinizi, sekmelerin solundaki geçmiş konuşmalardan Gasho’da yeniden açabilirsiniz.
dialogs-end-outside-run = Claude Code’u kapat
dialogs-end-outside-running = Kapatılıyor…
dialogs-end-outside-failed = Claude Code kapatılamadı
dialogs-end-outside-changed = Konuşmalar veya çalışma durumları değişti. Listeyi gözden geçirip yeniden “Claude Code’u kapat” düğmesine basın.
dialogs-end-outside-none-left = Gasho dışında sonlandırılacak oturum kalmadı.
dialogs-end-outside-no-server = İş sunucusu bulunamadı.
dialogs-end-outside-offline = İş sunucusu çevrimdışı.
dialogs-end-outside-old = Bu iş sunucusu, Gasho dışındaki oturumları sonlandıramıyor.

## Forking a session

dialogs-fork-title = Çatalla
dialogs-fork-note = Konuşmanın şimdiye kadarki kısmıyla aynı klasörde yeni bir oturum başlatır. Özgün oturumu kullanmaya devam edebilirsiniz.
dialogs-fork-name = Yeni oturumun adı (resmî uygulamada da gösterilir)
dialogs-fork-name-codex = Yeni oturumun adı (Codex’te de gösterilir)
dialogs-fork-name-of = { $name } (çatal)
dialogs-fork-name-empty = Bir ad girin.
dialogs-fork-name-long = Ad en fazla 60 karakter olabilir.
dialogs-fork-name-control = Adda satır sonu veya denetim karakteri kullanılamaz.
dialogs-fork-account-own = { $name } (özgün oturumla aynı)
dialogs-fork-run = Çatalla
dialogs-fork-running = Başlatılıyor…
dialogs-fork-failed = Oturum çatallanamadı.
dialogs-fork-opened = Çatallanan oturum açıldı.

## Renaming a session

dialogs-session-rename-claude = Gasho’daki ve resmî uygulamadaki adı değiştirir. Claude Code’a /rename ile bildirilir (çalışıyorsa iş bitince).
dialogs-session-rename-codex = Gasho’daki ve Codex’teki adı değiştirir.
dialogs-session-rename-antigravity = Gasho’daki adı değiştirir. Konuşmanın Antigravity’deki adı olduğu gibi kalır.
dialogs-session-rename-qwen = Gasho’daki adı değiştirir. Konuşmanın Qwen Code’daki adı olduğu gibi kalır.
dialogs-session-renamed = Ad değiştirildi.
dialogs-session-not-renamed = Ad değiştirilemedi.

## Deleting a session

dialogs-session-remove-title = Bu oturum silinsin mi?
dialogs-session-remove-does = “{ $name }” oturumunu Gasho’nun listesinden kaldırır.
dialogs-session-remove-does-claude = “{ $name }” oturumundaki Claude Code’u kapatır ve oturumu Gasho’nun listesinden kaldırır.
dialogs-session-remove-stops = { " " }Süren iş yarıda kalır.
dialogs-session-remove-unsent = { " " }Gönderilmeyi bekleyen { $count } mesaj gönderilmez.
dialogs-session-remove-kept = Konuşma { $server } üzerinde kalır. Sekmelerin solundaki geçmiş konuşmalardan yeniden açabilirsiniz.
dialogs-session-remove-kept-terminal = Konuşma { $server } üzerinde kalır. Bir terminalde { $command } ile yeniden açabilirsiniz.
dialogs-session-remove-kept-codex = Konuşma Codex’te kalır. { $server } üzerinde codex resume ile açabilirsiniz.
dialogs-session-remove-kept-agent = Konuşma, { $server } üzerindeki { $agent } içinde kalır. Sekmelerin solundaki geçmiş konuşmalardan yeniden açabilirsiniz (gönderdiğiniz görseller geri gelmez).

## The menus a right click opens

dialogs-menu-rename = Yeniden adlandır…
dialogs-menu-delete = Sil…
dialogs-menu-unregister = Kaldır…
dialogs-menu-unregister-named = { $name } deposunu kaldır…
dialogs-menu-worktrees = { $count } worktree seçildi
dialogs-menu-worktrees-kept = Seçilen worktree’lerin hiçbiri silinemez.
dialogs-menu-fork = Çatalla…
dialogs-menu-pin = Sekmeyi sabitle
dialogs-menu-unpin = Sabitlemeyi kaldır
dialogs-menu-account-add = { $server } üzerine ekle
dialogs-menu-account-add-old = Bunun için gasho-daemon’u güncelleyin
dialogs-menu-account-default = { $provider } için varsayılan yap
dialogs-menu-account-cvp = CVP etkin
dialogs-menu-account-cvp-note = Opus, Sonnet ve Mythos oturumlarında model adının yanında “CVP” göster
dialogs-menu-account-remove = Kaldır…
dialogs-menu-account-logout = Çıkış yap…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = Onayla
dialogs-plugin-button-yes = Devam et
