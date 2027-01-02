# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = อัปเดต Gasho App ได้
machines-can-update-both = อัปเดต Gasho App และ { $count } เครื่องได้
machines-can-update = อัปเดต { $count } เครื่องได้
machines-update-all = อัปเดตทั้งหมด
machines-checking = กำลังตรวจหาเวอร์ชันล่าสุด
machines-all-latest = ทุกรายการเป็นเวอร์ชันล่าสุด
machines-updating = กำลังอัปเดต
machines-restarting = กำลังเริ่มใหม่
machines-coming = กำลังติดตั้ง Daemon

## The page of a machine

machines-not-reached = ถ้าไฟและเครือข่ายไม่มีปัญหา ให้เริ่ม Daemon ใหม่
machines-restart = เริ่ม Daemon ใหม่
machines-software = ซอฟต์แวร์
machines-screen = การควบคุมหน้าจอ
machines-connection = การเชื่อมต่อและเวอร์ชัน
machines-edit = แก้ไข
machines-unregister-title = ยกเลิกการลงทะเบียน “{ $name }” ไหม

## The devices that are no machine

machines-devices = อุปกรณ์อื่น
machines-device-add = เพิ่มอุปกรณ์
machines-devices-none = ไม่มีอุปกรณ์ที่ลงทะเบียน
machines-device-add-title = เพิ่มอุปกรณ์
machines-device-add-note = เปิด Gasho ในอุปกรณ์ใหม่ แล้วป้อนที่อยู่ของเซิร์ฟเวอร์รีเลย์และรหัสนี้
machines-device-address = ที่อยู่
machines-device-code = รหัสลงทะเบียน

## Updating (src/ui/trial/update_together.rs)

machines-update-to = อัปเดตเป็น { $version } ไหม
machines-update-one = อัปเดต { $name } เป็น { $version } ไหม
machines-update-one-close = อัปเดต { $name } เป็น { $version } ไหม
machines-update-lock = จะใช้งาน Gasho ไม่ได้จนกว่าจะเสร็จ (1–2 นาที)
machines-update-goes-on = เซสชันยังทำงานต่อ
machines-update-app-last = สุดท้ายจะเปิด Gasho App อีกครั้ง

## The category of the settings (src/ui/settings/nav.rs)

machines-words = เครื่อง อัปเดต Gasho App Daemon Senju เอเจนต์ เข้าสู่ระบบ ล็อกอิน รหัสลงทะเบียน
machines-shown-once-connected = จะแสดงเมื่อเชื่อมต่อกับเซิร์ฟเวอร์รีเลย์แล้ว
machines-none = ยังไม่มีเครื่อง
machines-count = { $count } เครื่อง
machines-lost-relay = เชื่อมต่อกับเซิร์ฟเวอร์รีเลย์ไม่ได้
machines-offline = ไม่ได้เชื่อมต่อกับเซิร์ฟเวอร์รีเลย์
machines-db-failing = เซิร์ฟเวอร์รีเลย์เขียนฐานข้อมูลไม่ได้
machines-does-not-check = เซิร์ฟเวอร์รีเลย์นี้ไม่ได้ตรวจหาเวอร์ชันล่าสุด
machines-lost-note = รีสตาร์ตไปนานกว่า 2 นาทีแล้ว แต่ยังเชื่อมต่อไม่ได้ ให้ตรวจสอบ log ของเครื่อง
machines-lost-relay-note = รีสตาร์ตไปนานกว่า 2 นาทีแล้ว แต่ยังเชื่อมต่อไม่ได้ ให้ตรวจสอบ log ในเครื่องของเซิร์ฟเวอร์รีเลย์
machines-db-failed = เขียนฐานข้อมูล (hub.db) ไม่ได้มา { $elapsed } แล้ว (ล้มเหลวล่าสุด { $ago }) หน้าจอยังอัปเดตและใช้งานได้ แต่ระหว่างนี้จะไม่บันทึกเหตุการณ์ การแจ้งเตือน และการดำเนินการ โปรดตรวจสอบพื้นที่ว่างของดิสก์ ในเครื่องของเซิร์ฟเวอร์รีเลย์และตรวจสอบว่าเขียน hub.db ได้ไหม
machines-agy-needs-relay = อัปเดตเซิร์ฟเวอร์รีเลย์เป็น { $version } ขึ้นไป จึงจะใช้ได้
machines-update-relay-title = อัปเดตเซิร์ฟเวอร์รีเลย์เป็น { $version } ไหม
machines-revert-relay-title = ย้อนเซิร์ฟเวอร์รีเลย์กลับเป็น { $version } ไหม
machines-restart-note = เซสชันจะทำงานต่อโดยไม่หยุด ระหว่างรีสตาร์ต (ประมาณ 10 วินาที) Gasho จะไม่ได้รับข้อมูลจากเครื่องนี้

machines-gassho-on = โหมด Gassho เปิดอยู่
machines-gassho-turn-off = ปิด
machines-gassho-switched-on = เปิดโหมด Gassho แล้ว คำตอบจะมีอีโมจิเพียง 🙏 เท่านั้น
machines-gassho-switched-off = ปิดโหมด Gassho แล้ว
machines-gassho-not-saved = บันทึกการตั้งค่าโหมด Gassho ไม่ได้ { $error }
