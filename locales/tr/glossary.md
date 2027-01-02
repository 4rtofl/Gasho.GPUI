<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：トルコ語

[用語集](../glossary.md)の語の、トルコ語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は siz で呼ぶ。説明・エラー・手順の文は siz の形（güncelleyin、yeniden deneyin）、ボタン・メニュー・画面の題は 2 人称単数の命令形（Kopyala、Gönder、Sil）で書く
- 「〜しますか？」は受け身の問い（silinsin mi?、güncellensin mi?）、「〜できませんでした」は受け身の不可能（yüklenemedi、kaydedilemedi）で書く
- 引用符は “ ”、アポストロフィーは ’。固有名詞と、訳さない語（worktree・commit・hook・PR）に付ける語尾は ’ で切る（Gasho’dan、worktree’yi、commit’ler、PR’a）
- 差し込み { $name } には語尾を付けない。後ろに名詞か後置詞を置く（{ $name } oturumundan、{ $server } üzerinde、{ $agent } için、{ $version } sürümüne）。合う語が無いときは「Eklendi: { $path }」のようにコロンで分ける
- 数で形は変わらない。数のあとの名詞は単数（{ $count } oturum）。順番は「{ $turn }. tur」のように点を付ける
- 百分率の記号は数の前（%50）。小数点は「,」、桁の区切りは「.」
- 時刻の前後には語尾が要らない言い方を使う（Yüklendi: 9:05、başlangıç: 9:05）
- 大文字と小文字は i/İ と ı/I を分ける（İptal、İş sunucusu、Işık）。hâlâ と resmî は山形の記号を付ける
- 「確かめる」は denetle と書く。kontrol et は、Senju の画面の操作（control）だけに使う

## 用語

| 英語 | トルコ語 | 注 |
| --- | --- | --- |
| working server | iş sunucusu | 複数は iş sunucuları。iş istasyonu（ワークステーション）と同じ作り。sunucu だけにしない |
| Gasho server | Gasho sunucusu | |
| device | cihaz | この端末は bu cihaz |
| terminal | terminal | 文字の画面だけに使う |
| register this device | bu cihazı kaydet | 登録済みは kayıtlı |
| registration code | kayıt kodu | |
| unregister | kaydı kaldır | |
| update | güncelle | 名詞は güncelleme |
| revert | geri döndür | 「{ $version } sürümüne geri döndür」。Undo の geri al と分ける |
| offline | çevrimdışı | |
| repository | depo | |
| add a repository | depo ekle | |
| remove | kaldır | フォルダーは残る |
| delete | sil | 消える |
| worktree | worktree | worktree’ler、worktree’yi、worktree’de、worktree’nin |
| branch | dal | |
| folder | klasör | |
| viewer | görüntüleyici | |
| trust | güven | 与格を取る（klasöre güven） |
| heading | başlık | |
| your own statuses | kendi durumlarınız | |
| location | konum | |
| session | oturum | ログインには使わない |
| start | başlat | |
| reopen | yeniden aç | |
| pause | duraklat | 休止中は duraklatıldı |
| resume | sürdür | 再開中は Sürdürülüyor |
| fork | çatalla | 名詞は çatal |
| conversation | konuşma | |
| past conversations | geçmiş konuşmalar | |
| chat | sohbet | |
| prompt | istem | |
| message | mesaj | |
| reply | yanıt | エージェントの答え。使う人の答え（answer）は cevap |
| turn | tur | 番号は「3. tur」 |
| message box | mesaj kutusu | |
| attachment | ek | プラグインの eklenti と別の語 |
| attach | ekle | dosya ekle |
| schedule | zamanla | |
| agent | ajan | aracı は araç（ツール）の対格と同じ形なので使わない |
| subagent | alt ajan | |
| tool | araç | |
| tool call | araç çağrısı | |
| skill | beceri | |
| message along the way | ara mesaj | |
| steps | adımlar | |
| running in the background | arka planda çalışıyor | 見出しは Arka planda çalışanlar |
| the official app | resmî uygulama | |
| waiting for you | sizi bekliyor | 狭い所では Bekliyor |
| ready for input | yeni istem için hazır | bekliyor は使わない |
| working | çalışıyor | |
| done | tamamlandı | |
| unknown | bilinmiyor | |
| permission request | izin isteği | |
| allow | izin ver | |
| deny | reddet | |
| question | soru | |
| plan | plan | |
| approve | onayla | |
| view | görüntüle | 名詞は görüntüleme |
| control | kontrol et | 名詞は kontrol |
| interrupted | yarıda kesildi | |
| account | hesap | |
| log in | giriş yap | oturum aç は「セッションを開く」と紛れるので使わない |
| log out | çıkış yap | |
| login | giriş | |
| logout | çıkış | |
| usage | kullanım | |
| limit | sınır | |
| weekly limit | haftalık sınır | |
| model | model | |
| API connection | API bağlantısı | |
| Home | Ana sayfa | |
| Settings | Ayarlar | |
| Devices | Cihazlar | |
| Plugins | Eklentiler | |
| sidebar | kenar çubuğu | |
| footer | alt çubuk | |
| tab | sekme | |
| notification | bildirim | |
| log | günlük | |
| plugin | eklenti | |
| automation | otomasyon | |
| draft | taslak | |
| paused | duraklatıldı | |
| install | yükle | 入っているは yüklü。「読み込む」（load）も yükle なので、何をかを添える |
| enable | etkinleştir | 有効は etkin |
| disable | devre dışı bırak | 無効は devre dışı |
| More tools | Diğer araçlar | |
| default | varsayılan | |
| Reset to default | Varsayılana dön | |
| filter | filtrele | |
| sort | sırala | |
| reorder | yeniden sırala | |
| pin | sabitle | |
| unpin | sabitlemeyi kaldır | |
| high・low・close（株価） | Zirve・Dip・Son | 普通は Yüksek・Düşük・Kapanış。Yüksek と Kapanış は図の欄（36px）に入らず、広げると右の値が入らない。高値と安値は対の語で揃える |
| Cancel | İptal | 「やめる」（Never mind）は Vazgeç |
| Undo | Geri al | |
| Copy | Kopyala | |
| Send | Gönder | |
| orchestration | orkestrasyon | |
| orchestrator | orkestratör | |
| role | rol | |
| candidate | aday | |
| hand over | devret | 名詞は devir、受け取るほうは devral。作業を任せるのは iş ver |
| built-in | yerleşik | 組込の既定は yerleşik varsayılanlar |
