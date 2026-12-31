# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = เซิร์ฟเวอร์ Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = เครื่องรันงาน { $count } เครื่อง
together-names-senju = Senju { $count } เครื่อง
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = มีเวอร์ชัน { $version } แล้ว
# { $names }: the list above, which ends in Latin letters…
together-summary-can = อัปเดตได้: { $names }
# …or does not.
together-summary-can-close = อัปเดตได้: { $names }

## The dialog that asks before the updates start

together-ask-all-to = อัปเดต { $count } รายการเป็น { $version } ไหม
# Where they do not all go to one version.
together-ask-all = อัปเดต { $count } รายการไหม
together-ask-together = จะอัปเดตพร้อมกัน จะใช้งาน Gasho ไม่ได้จนกว่าจะเสร็จ (1–2 นาที) เซสชันยังทำงานต่อ
together-ask-back = รายการที่เริ่มทำงานไม่สำเร็จ จะกลับไปใช้เวอร์ชันก่อนหน้าโดยอัตโนมัติ
# Only when this app is one of them.
together-ask-app-last = สุดท้ายจะเปิดแอปนี้อีกครั้ง ถ้ามีข้อความที่ยังไม่ได้ส่ง จะถามก่อน
# The last line of the dialog of one card's update.
together-ask-lock = จะใช้งาน Gasho ไม่ได้จนกว่าจะเสร็จ
together-ask-senju = อัปเดต gasho-senju ใน “{ $name }” เป็น { $version } ไหม
together-ask-senju-does = ติดตั้ง { $version } แล้วสลับและรีสตาร์ต gasho-senju ถ้าไม่สำเร็จ จะไม่มีอะไรเปลี่ยนแปลง
together-ask-senju-meanwhile = ระหว่างรีสตาร์ต (ไม่กี่วินาที) เซสชันจะควบคุม Senju นี้ไม่ได้
# Under a working server in the list, where something waits on it.
together-ask-inputs = มี { $count } พรอมต์รอส่งอยู่ จะสลับหลังจากส่งหมดแล้ว ถ้าผ่านไป 5 นาทียังไม่หมด จะยกเลิกการอัปเดตเครื่องรันงานนี้
together-ask-requests = มีคำขอสิทธิ์รออยู่ { $count } รายการ หลังรีสตาร์ตจะตอบจาก Gasho ไม่ได้ ให้ตอบในเทอร์มินัลหรือแอปทางการ
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = ดูการเปลี่ยนแปลงใน GitHub
together-ask-run = อัปเดต

## The panel over the whole window while the updates run

together-lock-title = กำลังอัปเดต { $count } รายการ
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = กำลังอัปเดต { $name }
# …or does not.
together-lock-title-one-close = กำลังอัปเดต { $name }
together-lock-sub = จะใช้งาน Gasho ไม่ได้จนกว่าจะเสร็จ เซสชันยังทำงานต่อ
together-lock-leaving = กำลังเปิดอีกครั้งด้วยเวอร์ชัน { $version }…
together-lock-failed = มีบางรายการที่อัปเดตเป็น { $version } ไม่ได้
together-lock-failed-sub = { $count } รายการยังเป็นเวอร์ชันก่อนหน้า
together-lock-ready = เวอร์ชัน { $version } พร้อมแล้ว
together-lock-ready-sub = ถ้าเปิดแอปอีกครั้ง ข้อความที่ยังไม่ได้ส่งจะหายไป
together-lock-ready-sub-files = ถ้าเปิดแอปอีกครั้ง ข้อความที่ยังไม่ได้ส่ง และการแก้ไขไฟล์ที่ยังไม่ได้บันทึก จะหายไป
together-lock-done = อัปเดตเป็น { $version } แล้ว
together-lock-later = ไว้ทีหลัง
together-lock-reopen = เปิดอีกครั้ง
together-lock-close = ปิด

## A line of the panel: the step one update is at

together-step-starting = กำลังเริ่มอัปเดต
together-step-install = กำลังติดตั้งเวอร์ชันใหม่
together-step-check = กำลังตรวจสอบว่าเริ่มทำงานได้ไหม
together-step-check-hub = กำลังตรวจสอบว่าเริ่มทำงาน และเปิดฐานข้อมูลได้ไหม
together-step-wait = กำลังรอส่งพรอมต์ที่ค้างอยู่ให้หมด
together-step-drain = กำลังรอให้คำสั่งที่ทำอยู่เสร็จ
together-step-restart = กำลังสลับและรีสตาร์ต
together-step-restart-hub = กำลังสลับและรีสตาร์ต
together-step-trial = กำลังทดสอบเวอร์ชันใหม่
# A step this version of the app does not know.
together-step-other = กำลังดำเนินการ
together-step-download = กำลังดาวน์โหลดเวอร์ชัน { $version } ({ $percent }%)
together-step-checking = กำลังตรวจสอบเวอร์ชัน { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = กำลังรอให้การอัปเดตอื่นเสร็จ
together-step-ready = เวอร์ชัน { $version } พร้อมแล้ว
together-step-leaving = กำลังเปิดอีกครั้งด้วยเวอร์ชัน { $version }…
together-step-done = อัปเดตแล้ว

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = อัปเดตเป็น { $version } ไม่ได้ ({ $error }) ไม่มีอะไรเปลี่ยนแปลง
together-failed-plain = อัปเดตเป็น { $version } ไม่ได้ ไม่มีอะไรเปลี่ยนแปลง
together-rolled-back = { $from } เริ่มไม่ได้ จึงกลับไปใช้ { $to } โดยอัตโนมัติ
together-timed-out = การอัปเดตเป็น { $version } ไม่เสร็จภายใน 10 นาที จึงเลิกรอ
# { $error }: why, a sentence of its own, or nothing.
together-not-started = เริ่มอัปเดตเป็น { $version } ไม่ได้ { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = มีเวอร์ชัน { $version } แล้ว โปรดอัปเดตอีกครั้ง
together-not-answered = ไม่มีการตอบกลับ
together-gone = อัปเดตไม่ได้ เพราะการลงทะเบียนถูกยกเลิกแล้ว

## A Senju's card

# In its 「…」.
together-senju-update = อัปเดตเป็น { $version }
together-senju-cannot = อัปเดตจาก Gasho ไม่ได้
