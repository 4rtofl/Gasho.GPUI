# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App boleh dikemas kini
machines-can-update-both = Gasho App dan { $count } mesin boleh dikemas kini
machines-can-update = { $count } mesin boleh dikemas kini
machines-update-all = Kemas kini semua
machines-checking = Menyemak versi terkini
machines-all-latest = Semuanya terkini
machines-updating = Mengemas kini
machines-restarting = Memulakan semula
machines-coming = Memasang Daemon

## The page of a machine

machines-not-reached = Jika kuasa dan rangkaian tiada masalah, mulakan semula Daemon.
machines-restart = Mulakan semula Daemon
machines-software = Perisian
machines-screen = Kawalan skrin
machines-connection = Sambungan dan versi
machines-edit = Edit
machines-unregister-title = Nyahdaftar “{ $name }”?

## The devices that are no machine

machines-devices = Peranti lain
machines-device-add = Tambah peranti
machines-devices-none = Tiada peranti berdaftar.
machines-device-add-title = Tambah peranti
machines-device-add-note = Buka Gasho pada peranti baharu, kemudian masukkan alamat pelayan geganti dan kod ini.
machines-device-address = Alamat
machines-device-code = Kod pendaftaran

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Kemas kini kepada { $version }?
machines-update-one = Kemas kini { $name } kepada { $version }?
machines-update-one-close = Kemas kini { $name } kepada { $version }?
machines-update-lock = Gasho tidak boleh digunakan sehingga selesai (1–2 minit).
machines-update-goes-on = Sesi terus berjalan.
machines-update-app-last = Gasho App dibuka semula paling akhir.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = mesin kemas kini Gasho App Daemon Senju ejen log masuk kod pendaftaran
machines-shown-once-connected = Dipaparkan setelah disambungkan ke pelayan geganti.
machines-none = Belum ada mesin
machines-count = { $count } mesin
machines-lost-relay = Tidak dapat menghubungi pelayan geganti
machines-offline = Tidak disambungkan ke pelayan geganti
machines-db-failing = Pelayan geganti tidak dapat menulis ke pangkalan datanya
machines-does-not-check = Pelayan geganti ini tidak menyemak versi terkini
machines-lost-note = Dimulakan semula lebih 2 minit lalu tetapi masih tidak dapat dihubungi. Semak log mesin.
machines-lost-relay-note = Dimulakan semula lebih 2 minit lalu tetapi masih tidak dapat dihubungi. Semak log pada mesin pelayan geganti.
machines-db-failed = Pangkalan data (hub.db) tidak dapat ditulis selama { $elapsed } (kegagalan terakhir: { $ago }). Skrin masih dikemas kini dan boleh digunakan, tetapi peristiwa, pemberitahuan dan tindakan tidak direkodkan sementara itu. Pada mesin pelayan geganti, semak ruang cakera kosong dan sama ada hub.db boleh ditulis.
machines-agy-needs-relay = Kemas kini pelayan geganti kepada { $version } atau lebih baharu untuk menggunakannya
machines-update-relay-title = Kemas kini pelayan geganti kepada { $version }?
machines-revert-relay-title = Kembalikan pelayan geganti kepada { $version }?
machines-restart-note = Sesi terus berjalan. Semasa dimulakan semula (kira-kira 10 saat), Gasho tidak menerima apa-apa daripada mesin ini.

machines-gassho-on = Mod Gassho hidup
machines-gassho-turn-off = Matikan
machines-gassho-switched-on = Mod Gassho dihidupkan. 🙏 ialah satu-satunya emoji dalam balasan.
machines-gassho-switched-off = Mod Gassho dimatikan.
machines-gassho-not-saved = Tidak dapat menyimpan tetapan mod Gassho. { $error }
