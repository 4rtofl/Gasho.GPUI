# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Lihat
senju-level-operate = Kendalikan
senju-level-use = Gunakan
senju-level-view-note = Mengambil tangkapan layar dan memperbesarnya
senju-level-operate-note = Mengeklik, mengetik, menggulir, dan sebagainya (termasuk melihat)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Izin layar
senju-ask-view = Melihat layar { $device }
senju-ask-operate = Mengendalikan layar { $device }
senju-ask-use = Menggunakan layar { $device }
senju-ask-operate-note = Mengendalikan juga mencakup melihat.
senju-ask-held = “{ $session }” sedang memegang kendali. Jika kendali dipindahkan ke sesi ini, sesi itu kehilangan kendali.
senju-answer-once = Sekali ini saja
senju-answer-once-tip = Mengizinkannya hanya kali ini
senju-answer-session = Selama sesi ini
senju-answer-session-view-tip = Melihat layar selama sesi ini berlangsung
senju-answer-session-operate-tip = Mengendalikan layar selama sesi ini berlangsung
senju-answer-session-use-tip = Menggunakan layar selama sesi ini berlangsung
senju-answer-move = Pindahkan ke sesi ini
senju-answer-move-tip = Memindahkan kendali ke sesi ini
senju-ask-refuse = Tolak
senju-ask-refuse-tip = Menolaknya dan tidak bertanya lagi di sesi ini. Teks yang Anda sertakan disampaikan ke { $agent }.

## What a session is allowed, on its card on the home

senju-revoke = Cabut
senju-grant = Izinkan layar
senju-not-revoked = Gagal mencabut izin.
senju-connection-lost = Koneksi terputus, jadi hasilnya tidak diketahui.

## The dialog that allows a session a screen

senju-grant-heading = Izinkan layar
senju-grant-note = Mengizinkan sesi ini menggunakan layar perangkat yang Anda pilih sampai sesi berakhir. Izin ini dapat dicabut kapan saja di kartu sesi.
senju-grant-device = Perangkat
senju-grant-no-device = Tidak ada perangkat dengan Senju.
senju-grant-device-off = Perangkat ini diatur ke “{ $policy }”
senju-grant-level = Yang boleh dilakukan
senju-grant-moves = “{ $session }” sedang memegang kendali. Jika Anda mengizinkan, kendali berpindah ke sesi ini.
senju-grant-confirm = Izinkan
senju-grant-move = Pindahkan dari { $session }
senju-not-granted = Gagal memberi izin.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Berhenti
senju-needs-human = Perlu tindakan Anda di perangkat
senju-stopped-note = Sakelar penghenti aktif. Semua panggilan ke alat layar ditolak, dan izin yang sudah diberikan tidak berlaku lagi.
senju-operator = Sesi yang memegang kendali: { $session }
senju-policy-heading = Yang diizinkan untuk sesi
senju-policy-off = Jangan izinkan
senju-policy-off-note = Tidak ada sesi yang dapat menggunakannya atau meminta izin
senju-policy-ask = Selalu tanya
senju-policy-ask-note = Bertanya di setiap sesi, baik untuk melihat maupun mengendalikan
senju-policy-view = Izinkan melihat
senju-policy-view-note = Mengizinkan melihat tanpa bertanya, dan bertanya untuk mengendalikan
senju-policy-operate = Izinkan mengendalikan
senju-policy-operate-note = Mengizinkan melihat dan mengendalikan tanpa bertanya
