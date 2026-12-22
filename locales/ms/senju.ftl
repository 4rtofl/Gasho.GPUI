# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Lihat
senju-level-operate = Kawal
senju-level-use = Guna
senju-level-view-note = Mengambil tangkapan skrin dan mengezumnya
senju-level-operate-note = Mengklik, menaip, menatal dan sebagainya (termasuk melihat)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Kebenaran skrin
senju-ask-view = Lihat skrin { $device }
senju-ask-operate = Kawal skrin { $device }
senju-ask-use = Guna skrin { $device }
senju-ask-operate-note = Kebenaran mengawal termasuk kebenaran melihat.
senju-ask-held = “{ $session }” sedang mengawal skrin ini. Jika anda memindahkan kawalan ke sesi ini, sesi itu tidak lagi boleh mengawal skrin.
senju-answer-once = Kali ini sahaja
senju-answer-once-tip = Dibenarkan untuk kali ini sahaja
senju-answer-session = Sepanjang sesi ini
senju-answer-session-view-tip = Lihat skrin sehingga sesi ini tamat
senju-answer-session-operate-tip = Kawal skrin sehingga sesi ini tamat
senju-answer-session-use-tip = Guna skrin sehingga sesi ini tamat
senju-answer-move = Pindahkan ke sesi ini
senju-answer-move-tip = Memindahkan kawalan ke sesi ini
senju-ask-refuse = Tolak
senju-ask-refuse-tip = Menolaknya dan tidak bertanya lagi dalam sesi ini. { $agent } menerima teks yang anda sertakan.

## What a session is allowed, on its card on the home

senju-revoke = Tarik balik
senju-grant = Benarkan skrin
senju-not-revoked = Tidak dapat menarik baliknya.
senju-connection-lost = Sambungan terputus, jadi hasilnya tidak diketahui.

## The dialog that allows a session a screen

senju-grant-heading = Benarkan skrin
senju-grant-note = Membenarkan sesi ini menggunakan skrin peranti yang anda pilih sehingga sesi tamat. Anda boleh menarik balik kebenaran ini pada bila-bila masa pada kad sesi.
senju-grant-device = Peranti
senju-grant-no-device = Tiada peranti dengan Senju.
senju-grant-device-off = Tetapan peranti ini ialah “{ $policy }”
senju-grant-level = Perkara yang dibenarkan
senju-grant-moves = “{ $session }” sedang mengawal skrin ini. Jika anda membenarkannya, kawalan akan berpindah ke sesi ini.
senju-grant-confirm = Benarkan
senju-grant-move = Pindahkan daripada { $session }
senju-not-granted = Tidak dapat membenarkannya.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Dihentikan
senju-needs-human = Perlu tindakan pada peranti
senju-stopped-note = Suis henti dihidupkan. Semua panggilan kepada alat skrin ditolak, dan kebenaran yang telah diberikan terbatal.
senju-operator = Sesi yang mengawal: { $session }
senju-policy-heading = Perkara yang dibenarkan untuk sesi
senju-policy-off = Jangan benarkan
senju-policy-off-note = Tiada sesi boleh menggunakannya, dan tiada sesi akan bertanya
senju-policy-ask = Sentiasa tanya
senju-policy-ask-note = Bertanya dalam setiap sesi, sama ada untuk melihat atau mengawal
senju-policy-view = Benarkan melihat
senju-policy-view-note = Membenarkan melihat tanpa bertanya, dan bertanya untuk mengawal
senju-policy-operate = Benarkan mengawal
senju-policy-operate-note = Membenarkan melihat dan mengawal tanpa bertanya
