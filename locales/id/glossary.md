<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：インドネシア語

[用語集](../glossary.md)の語の、インドネシア語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は Anda（大文字で始める）。丁寧だが短く書き、harap・mohon・silakan は付けない
- ボタンとメニューは動詞の基本形か命令形（Salin・Kirim・Hapus）。進行中は meN- 形に … を付ける（Menghapus…）。大文字は文の始めだけ
- 引用符は “ ”。数の小数点は `,`、桁の区切りは `.`（`0,1%`）。時刻はアプリが `9:05` と出すので、文の中でも `:` を使う
- 数や複数で形は変わらない。`{ $count }` のあとに名詞をそのまま置く（`{ $count } sesi`）。名詞を重ねた複数形（sesi-sesi）は使わない
- 「〜できませんでした（Couldn’t …）」は `Gagal …`、「〜できません（Can’t …）」は `Tidak dapat …`。能力の「できる」は dapat に揃え、bisa は使わない
- 「古い」は usang か versi lama。terlalu lama は「時間がかかりすぎる」とも読めるので使わない
- 英語のままの動詞には、ハイフンで接辞を付ける（meng-clone・di-push・di-merge）
- 名前の差し込みは、前に種類の名詞か前置詞を置く（`akun { $name }`・`di { $server }`）
- アプリの中の画面（Devices screen など）は halaman。layar は、機械の実際の画面（Senju が見る・操作する画面、狭い画面）にだけ使う

## 用語

| 英語 | インドネシア語 | 注 |
| --- | --- | --- |
| working server | server kerja | 必ず kerja を付け、server Gasho と区別する |
| Gasho server | server Gasho | |
| device | perangkat | |
| this device | perangkat ini | |
| terminal | terminal | 文字の画面。device は perangkat |
| register this device | daftarkan perangkat ini | |
| registration code | kode pendaftaran | |
| unregister | batalkan pendaftaran | |
| update | perbarui | 名詞は pembaruan |
| revert | kembalikan | 「{ $version } に戻す」は Kembalikan ke … |
| offline | offline | 文では sedang offline |
| repository | repositori | |
| add a repository | tambah repositori | 文では tambahkan |
| remove | keluarkan | 一覧から除く。消える delete の hapus と使い分ける。プラグインは copot。API 接続は、キーも消えるので hapus |
| delete | hapus | |
| worktree | worktree | 複数も同じ形 |
| branch | branch | cabang とは訳さない |
| folder | folder | |
| viewer | penampil | |
| trust | percayai | 「信頼している」は tepercaya・dipercayai |
| heading | grup | judul worktree だと「worktree の題」と読めるので、grup にする |
| your own statuses | status buatan sendiri | |
| location | lokasi | |
| session | sesi | |
| start | mulai | セッション・チャットに使う。コマンド・エージェント・新しいバージョンは jalankan |
| reopen | buka kembali | |
| pause | jeda | |
| resume | lanjutkan | 「再開中」は Melanjutkan |
| fork | fork | 動詞は membuat fork |
| conversation | percakapan | |
| past conversations | percakapan sebelumnya | |
| chat | chat | Just Chat の会話だけ |
| prompt | prompt | |
| message | pesan | |
| reply | balasan | |
| turn | giliran | |
| message box | kotak pesan | |
| attachment | lampiran | |
| attach | lampirkan | |
| schedule | jadwalkan | |
| agent | agen | |
| subagent | subagen | |
| tool | alat | |
| tool call | panggilan alat | |
| skill | skill | |
| message along the way | pesan di tengah pekerjaan | |
| steps | langkah | |
| running in the background | berjalan di latar belakang | |
| the official app | aplikasi resmi | |
| waiting for you | menunggu Anda | 狭い所では Menunggu |
| ready for input | siap menerima prompt | menunggu を使わず、waiting for you と区別する |
| working | bekerja | |
| done | selesai | |
| unknown | tidak diketahui | |
| permission request | permintaan izin | |
| allow | izinkan | |
| deny | tolak | |
| question | pertanyaan | |
| plan | rencana | 料金のプラン（Pro など）は paket |
| approve | setujui | |
| view | lihat | |
| control | kendalikan | 名詞は kendali |
| interrupted | dihentikan | 使う人が止めたという意味なので、stop の hentikan と同じ語。休止は jeda |
| account | akun | |
| log in | login | keluar が keluarkan（remove）と紛れるので、masuk・keluar は使わない |
| log out | logout | |
| login | login | |
| logout | logout | |
| usage | penggunaan | |
| limit | batas | |
| weekly limit | batas mingguan | |
| model | model | |
| API connection | koneksi API | |
| Home | Beranda | |
| Settings | Pengaturan | |
| Devices | Perangkat | |
| Plugins | Plugin | |
| sidebar | bar samping | |
| footer | footer | |
| tab | tab | |
| notification | notifikasi | |
| log | log | |
| plugin | plugin | |
| automation | otomatisasi | |
| draft | draf | |
| paused | dijeda | |
| install | instal | 文では menginstal・terinstal |
| remove（プラグイン） | copot | |
| enable | aktifkan | 状態は aktif |
| disable | nonaktifkan | 状態は nonaktif |
| More tools | Alat lainnya | |
| default | default | |
| Reset to default | Kembalikan ke default | |
| filter | filter | |
| sort | urutkan | |
| reorder | ubah urutan | |
| pin | sematkan | |
| unpin | lepas sematan | |
| Cancel | Batal | 予約やログインなど、進んでいるものを取り消すボタンは Batalkan。「やめる（Never mind）」は Tidak jadi |
| Undo | Urungkan | |
| Copy | Salin | |
| Send | Kirim | |
| orchestration | orkestrasi | |
| orchestrator | orkestrator | |
| role | peran | |
| candidate | kandidat | |
| hand over | alihkan | 名詞は pengalihan、文の中では mengalihkan。ただ別のモデルに替えるだけのときは ganti か berpindah |
| built-in | bawaan | built-in defaults は default bawaan |
