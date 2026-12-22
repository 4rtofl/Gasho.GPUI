# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = อุปกรณ์
devices-machines = เครื่องรันงาน
devices-browsers = เบราว์เซอร์
devices-add-machine = ลงทะเบียนเครื่องรันงาน
devices-add-browser = ลงทะเบียนเบราว์เซอร์
devices-shown-once-connected = จะแสดงเมื่อเชื่อมต่อกับเซิร์ฟเวอร์ Gasho แล้ว
devices-no-machines = ยังไม่มีเครื่องรันงาน
devices-no-senju = ยังไม่มี Senju

## The sentence at the top, and what it offers

devices-see-changes = ดูการเปลี่ยนแปลง
devices-update-all = อัปเดตทั้งหมด ({ $count })
devices-updating-all = กำลังอัปเดต ({ $index }/{ $total })
devices-updating-step = { $name }: { $step }
devices-updating-to = กำลังอัปเดตเป็น { $version }
devices-lost-machine = เชื่อมต่อกับ { $name } ไม่ได้
devices-lost-machine-latin = เชื่อมต่อกับ { $name } ไม่ได้
devices-lost-machine-since = รีสตาร์ตไปนานกว่า 2 นาทีแล้ว
devices-lost-hub = เชื่อมต่อกับเซิร์ฟเวอร์ Gasho ไม่ได้
devices-lost-hub-since = รีสตาร์ตไปนานกว่า 2 นาทีแล้ว
devices-offline = ไม่ได้เชื่อมต่อกับเซิร์ฟเวอร์ Gasho
devices-offline-note = จะแสดงสถานะปัจจุบัน เมื่อกลับมาเชื่อมต่อ
devices-some-not-updated = มีบางรายการที่อัปเดตไม่ได้
devices-some-not-updated-to = มีบางรายการที่อัปเดตเป็น { $version } ไม่ได้
devices-still-previous = { $count } รายการยังเป็นเวอร์ชันก่อนหน้า
devices-not-logged-in = ยังไม่ได้เข้าสู่ระบบ { $agent }
devices-not-logged-in-note = ใช้ { $agent } ใน { $machine } ไม่ได้
devices-db-failing = เซิร์ฟเวอร์ Gasho เขียนฐานข้อมูลไม่ได้
devices-db-failing-note = ระหว่างนี้ จะไม่บันทึกเหตุการณ์ การแจ้งเตือน และการดำเนินการ
devices-checking = กำลังตรวจหาเวอร์ชันล่าสุด
devices-update-out = มีเวอร์ชัน { $version } แล้ว
devices-can-update = อัปเดตได้: { $names }
devices-update-by-command = อัปเดตด้วยคำสั่งในเครื่องนั้นเอง: { $names }
devices-machine-count = เครื่องรันงาน { $count } เครื่อง
devices-updated-to = อัปเดตเป็น { $version } แล้ว
devices-does-not-check = เซิร์ฟเวอร์ Gasho นี้ไม่ได้ตรวจหาเวอร์ชันล่าสุด
devices-check-failed = ตรวจหาเวอร์ชันล่าสุดไม่ได้
devices-latest-unknown = ยังไม่ทราบเวอร์ชันล่าสุด
devices-all-latest = ทุกรายการเป็นเวอร์ชันล่าสุด
devices-checked = ตรวจสอบล่าสุด { $ago }
devices-check-now = ตรวจสอบเลย

## The steps of an update

devices-step-install = กำลังติดตั้งเวอร์ชันใหม่
devices-step-check = กำลังตรวจสอบว่าเริ่มทำงานได้ไหม
devices-step-wait = กำลังรอส่งพรอมต์ที่ค้างอยู่ให้หมด
devices-step-restart = กำลังสลับและรีสตาร์ต
devices-step-trial = กำลังทดสอบเวอร์ชันใหม่
devices-step-unknown = กำลังดำเนินการ
devices-hub-step-check = กำลังตรวจสอบว่าเริ่มทำงาน และเปิดฐานข้อมูลได้ไหม
devices-hub-step-drain = กำลังรอให้คำสั่งที่ทำอยู่เสร็จ
devices-hub-step-restart = กำลังสลับและรีสตาร์ต
devices-hub-step-trial = กำลังทดสอบเวอร์ชันใหม่ (ประมาณ 1 นาที ถ้าเริ่มไม่ได้ จะกลับไปใช้เวอร์ชันก่อนหน้าโดยอัตโนมัติ)
devices-trial = กำลังทดสอบเวอร์ชันใหม่ (ถ้าเริ่มไม่ได้ จะกลับไปใช้เวอร์ชันก่อนหน้าโดยอัตโนมัติ)
devices-trial-for = กำลังทดสอบเวอร์ชันใหม่ (ประมาณ { $length } ถ้าเริ่มไม่ได้ จะกลับไปใช้เวอร์ชันก่อนหน้าโดยอัตโนมัติ)
devices-minutes = { $count } นาที
devices-seconds = { $count } วินาที

## The cards

devices-hub-version-unknown = gasho-hub · ไม่ทราบเวอร์ชัน
devices-version-unknown = ไม่ทราบเวอร์ชัน
devices-not-connected-yet = ยังไม่ได้เชื่อมต่อ
devices-this-device = อุปกรณ์นี้
devices-last-seen = เชื่อมต่อล่าสุด
devices-queued = รอคิวอยู่

## What a card says when something is to be done about it

devices-lost-machine-note = รีสตาร์ตไปนานกว่า 2 นาทีแล้ว แต่ยังเชื่อมต่อไม่ได้ ให้ตรวจสอบ log ของเครื่องรันงาน
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = รีสตาร์ตไปนานกว่า 2 นาทีแล้ว แต่ยังเชื่อมต่อไม่ได้ ให้ตรวจสอบ log ในเครื่องของเซิร์ฟเวอร์ Gasho
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
devices-machine-install = เวอร์ชันนี้อัปเดตจาก Gasho ไม่ได้ อัปเดตด้วยคำสั่งนี้หนึ่งครั้ง แล้วครั้งต่อไปจะอัปเดตจาก Gasho ได้
devices-machine-install-to = เวอร์ชันนี้อัปเดตเป็น { $version } จาก Gasho ไม่ได้ อัปเดตด้วยคำสั่งนี้หนึ่งครั้ง แล้วครั้งต่อไปจะอัปเดตจาก Gasho ได้
devices-hub-install = เวอร์ชันนี้อัปเดตจาก Gasho ไม่ได้ รันคำสั่งนี้หนึ่งครั้ง แล้วครั้งต่อไปจะอัปเดตจาก Gasho ได้
devices-cannot-update = อัปเดตจาก Gasho ไม่ได้
devices-update-failed = อัปเดตเป็น { $version } ไม่ได้ ({ $ago }) ไม่มีอะไรเปลี่ยนแปลง
devices-rolled-back = { $from } เริ่มไม่ได้ จึงกลับไปใช้ { $to } โดยอัตโนมัติ ({ $ago })
devices-db-failed = เขียนฐานข้อมูล (hub.db) ไม่ได้มา { $elapsed } แล้ว (ล้มเหลวล่าสุด { $ago }) หน้าจอยังอัปเดตและใช้งานได้ แต่ระหว่างนี้จะไม่บันทึกเหตุการณ์ การแจ้งเตือน และการดำเนินการ โปรดตรวจสอบพื้นที่ว่างของดิสก์ ในเครื่องของเซิร์ฟเวอร์ Gasho และตรวจสอบว่าเขียน hub.db ได้ไหม
devices-codex-old = เก่ากว่า { $version } ซึ่งเป็นเวอร์ชันที่ทดสอบกับ Gasho แล้ว
devices-agy-missing = ไม่พบ agy (วางไว้ใน PATH หรือชี้ GASHO_AGY_BIN ไปที่ไฟล์นั้น)
devices-agy-needs-hub = อัปเดตเซิร์ฟเวอร์ Gasho เป็น { $version } ขึ้นไป จึงจะใช้ได้

## The menu of a card

devices-menu-update = อัปเดตเป็น { $version }
devices-menu-revert = ย้อนกลับเป็น { $version }
devices-unregister = ยกเลิกการลงทะเบียน

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = อัปเดต gasho-daemon ใน “{ $name }” เป็น { $version } ไหม
devices-revert-machine-title = ย้อน gasho-daemon ใน “{ $name }” กลับเป็น { $version } ไหม
devices-update-hub-title = อัปเดตเซิร์ฟเวอร์ Gasho เป็น { $version } ไหม
devices-revert-hub-title = ย้อนเซิร์ฟเวอร์ Gasho กลับเป็น { $version } ไหม
devices-update-all-title = อัปเดต { $count } รายการไหม
devices-update-all-title-to = อัปเดต { $count } รายการเป็น { $version } ไหม
devices-update-run = อัปเดต
devices-revert-run = ย้อนกลับ
devices-update-starting = กำลังเริ่ม…
devices-changes-since = ดูการเปลี่ยนแปลงตั้งแต่ { $version } ใน GitHub
devices-changes-tip = ดูการเปลี่ยนแปลงใน GitHub
devices-machine-switches = สลับไปใช้ { $version } ที่ติดตั้งไว้แล้ว และรีสตาร์ต gasho-daemon
devices-machine-installs = ติดตั้ง { $version } ตรวจสอบว่าเริ่มทำงานได้ แล้วจึงสลับและรีสตาร์ต gasho-daemon ถ้าไม่สำเร็จ จะไม่มีอะไรเปลี่ยนแปลง
devices-machine-restart = เซสชันจะทำงานต่อโดยไม่หยุด ระหว่างรีสตาร์ต (ประมาณ 10 วินาที) Gasho จะไม่ได้รับข้อมูลจากเครื่องรันงานนี้
devices-machine-goes-back = ถ้าเวอร์ชันใหม่เริ่มไม่ถูกต้อง (หยุดภายใน { $length }) จะกลับไปใช้เวอร์ชันก่อนหน้าโดยอัตโนมัติ
devices-inputs-wait = มี { $count } พรอมต์รอส่งอยู่ จะสลับหลังจากส่งหมดแล้ว ถ้าผ่านไป 5 นาทียังไม่หมด จะยกเลิกการอัปเดต
devices-inputs-wait-one = มี { $count } พรอมต์รอส่งอยู่ จะสลับหลังจากส่งหมดแล้ว ถ้าผ่านไป 5 นาทียังไม่หมด จะยกเลิกการอัปเดตเครื่องรันงานนี้
devices-requests-wait = มีคำขอสิทธิ์รออยู่ { $count } รายการ หลังรีสตาร์ตจะตอบจาก Gasho ไม่ได้ ให้ตอบในเทอร์มินัลหรือแอปทางการ
devices-hub-switches = สลับไปใช้ { $version } ที่ติดตั้งไว้แล้ว และรีสตาร์ตเซิร์ฟเวอร์ Gasho
devices-hub-installs = ติดตั้ง { $version } ตรวจสอบว่าเริ่มทำงาน และเปิดฐานข้อมูลได้ (ใช้สำเนา) แล้วจึงสลับและรีสตาร์ตเซิร์ฟเวอร์ Gasho ถ้าไม่สำเร็จ จะไม่มีอะไรเปลี่ยนแปลง
devices-hub-drains = ก่อนรีสตาร์ต จะรอให้คำสั่งที่ทำอยู่เสร็จก่อน (เช่น การส่งไปยังเซสชัน การเริ่มเซสชัน การเพิ่มปลั๊กอิน) ระหว่างนั้นจะไม่รับคำสั่งใหม่ และจะยกเลิกการอัปเดต ถ้าผ่านไป 2 นาทียังไม่เสร็จ
devices-hub-restart = ระหว่างรีสตาร์ต (ไม่กี่วินาที) จะเชื่อมต่อกับ Gasho ไม่ได้ เซสชันยังทำงานต่อในเครื่องรันงาน
devices-hub-goes-back = ถ้าเวอร์ชันใหม่เริ่มไม่ถูกต้อง (หยุดภายใน 1 นาที) จะกลับไปใช้เวอร์ชันก่อนหน้าโดยอัตโนมัติ
devices-hub-reloads = หน้าที่เปิดอยู่จะโหลดหน้าจอใหม่ เมื่อกลับมาเชื่อมต่อ หน้าที่มีข้อความค้างในช่องข้อความ จะถามก่อนโหลดใหม่
devices-update-all-note = อัปเดตตามลำดับจากบนลงล่าง เซสชันจะไม่หยุด ถ้าออกจากหน้านี้ จะไม่อัปเดตรายการที่เหลือ

## Why an update did not go

devices-already-starting = กำลังเริ่มอัปเดตอยู่แล้ว
devices-start-unconfirmed = ยืนยันไม่ได้ว่าเริ่มอัปเดตแล้ว
devices-start-failed = เริ่มอัปเดตไม่ได้
devices-start-failed-why = เริ่มอัปเดตไม่ได้
devices-not-started = เริ่มอัปเดตเป็น { $version } ไม่ได้ { $why }
devices-gave-up = การอัปเดตเป็น { $version } ไม่เสร็จภายใน 10 นาที จึงทำรายการถัดไปโดยไม่รอ

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = เปลี่ยนชื่อที่แสดงในรายการอุปกรณ์ และแถบข้าง ทุกอุปกรณ์จะแสดงชื่อเดียวกัน
devices-rename-note = เปลี่ยนชื่อที่แสดงในรายการอุปกรณ์ ทุกอุปกรณ์จะแสดงชื่อเดียวกัน
devices-unregistering = กำลังยกเลิก…
devices-unregister-this-title = ยกเลิกการลงทะเบียนอุปกรณ์นี้ไหม
devices-unregister-this-note = นี่คืออุปกรณ์ที่คุณใช้อยู่ (“{ $name }”) ถ้ายกเลิก จะกลับไปหน้าลงทะเบียน และใช้ Gasho ที่นี่ไม่ได้จนกว่าจะลงทะเบียนใหม่
devices-unregister-title = ยกเลิกการลงทะเบียน { $device } ไหม
devices-unregister-note = ถ้ายกเลิก จะใช้ไม่ได้จนกว่าจะลงทะเบียนใหม่
devices-named = { $kind } “{ $name }”
devices-kind-machine = เครื่องรันงาน
devices-kind-browser = เบราว์เซอร์

## Registering a device (src/ui/devices/register.rs)

devices-register-title = ลงทะเบียนอุปกรณ์
devices-tab-browser = เบราว์เซอร์
devices-tab-machine = เครื่องรันงาน
devices-code-new = ขอรหัส
devices-code-issuing = กำลังขอรหัส…
devices-code-failed = ขอรหัสไม่ได้
devices-code-left = เหลือ { $time }
devices-code-expired = หมดอายุ
devices-code-again = ขอรหัสใหม่
devices-register-browser = เปิด Gasho ในอุปกรณ์ใหม่ แล้วป้อนรหัสนี้
devices-register-machine = รันคำสั่งนี้ในเครื่องที่จะลงทะเบียน
devices-register-copy = คัดลอกรหัสลงทะเบียน

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = ปิด Claude Code ใน { $count } บทสนทนาแล้ว เปิดใน Gasho อีกครั้งได้ จากบทสนทนาที่ผ่านมาทางซ้ายของแท็บ
