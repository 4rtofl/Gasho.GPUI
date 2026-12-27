# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 ชม.
usage-week = สัปดาห์
usage-model-week = { $model } สัปดาห์
usage-limit = ขีดจำกัด
usage-span-minutes = { $count } นาที
usage-span-hours = { $count } ชั่วโมง
usage-span-days = { $count } วัน

## The limits' names where there is room

usage-five-hour-limit = ขีดจำกัด 5 ชั่วโมง
usage-week-limit = ขีดจำกัดรายสัปดาห์
usage-week-limit-all = ขีดจำกัดรายสัปดาห์ (ทุกโมเดล)
usage-week-limit-of = ขีดจำกัดรายสัปดาห์ ({ $name })
usage-five-hour-limit-of = ขีดจำกัด 5 ชั่วโมง ({ $name })
usage-plan-limit = ขีดจำกัดการใช้งาน
usage-span-limit = ขีดจำกัด { $span }
usage-span-limit-of = ขีดจำกัด { $span } ({ $name })

## When a limit starts again

usage-reset-done = รีเซ็ตแล้ว
usage-reset-at = รีเซ็ตเวลา { $time }
usage-reset-on = รีเซ็ต { $weekday } { $date } เวลา { $time }
usage-reset-in = อีก { $time }
usage-reset-until = ถึง { $time }
usage-week-day = ตอนนี้: วันที่ { $day } จาก 7 วัน

## The footer

usage-reconnecting = กำลังเชื่อมต่อใหม่…
usage-connected-tip = เชื่อมต่อกับเซิร์ฟเวอร์ Gasho อยู่
usage-reconnecting-tip = กำลังเชื่อมต่อกับเซิร์ฟเวอร์ Gasho อีกครั้ง
usage-context = บริบท
usage-machine-memory = หน่วยความจำ { $machine }
usage-memory-unsupported = ไม่รองรับ

## The details the footer opens on

usage-memory-of = หน่วยความจำของ { $machine }
usage-context-tokens = { $used } / { $size } โทเค็น
usage-from-reply = ข้อมูลจากคำตอบล่าสุด ({ $when })
usage-from-claude = อ่านจาก Claude.ai ({ $when })
usage-from-agy = อ่านจาก agy usage ({ $when })
usage-from-codex = ได้รับจาก Codex ({ $when })
usage-from-codex-plan = ได้รับจาก Codex แพ็กเกจ { $plan } ({ $when })
usage-offline = เครื่องรันงานออฟไลน์อยู่ แสดงค่าล่าสุดที่ได้รับ
usage-reading = กำลังอ่านขีดจำกัดการใช้งาน…
usage-reading-models = กำลังอ่านขีดจำกัดรายสัปดาห์ ของแต่ละโมเดล…
usage-none-yet = ถ้าใช้แพ็กเกจ Claude.ai ขีดจำกัดการใช้งานจะแสดง หลังคำตอบแรก
usage-no-plan = Claude Code ในเครื่องรันงานนี้ไม่ได้ใช้แพ็กเกจ Claude.ai จึงไม่มีขีดจำกัดการใช้งาน
usage-models-by-login = การเข้าสู่ระบบ Claude Code ในเครื่องรันงานนี้ ใช้อ่านขีดจำกัดรายสัปดาห์ ของแต่ละโมเดลไม่ได้
usage-models-outdated = gasho-daemon ในเครื่องรันงานนี้เก่าเกินไป จึงอ่านขีดจำกัดรายสัปดาห์ ของแต่ละโมเดลไม่ได้
usage-models-not-shown = { $problem } จึงแสดงขีดจำกัดรายสัปดาห์ ของแต่ละโมเดลไม่ได้
usage-read-again = ลองอีกครั้ง

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = เขียนฐานข้อมูล (hub.db) ไม่ได้มา { $since } แล้ว (ล้มเหลวล่าสุด { $last }) หน้าจอยังอัปเดตและใช้งานได้ แต่ระหว่างนี้จะไม่บันทึกเหตุการณ์ การแจ้งเตือน และการดำเนินการ โปรดตรวจสอบพื้นที่ว่างของดิสก์ ในเครื่องของเซิร์ฟเวอร์ Gasho และตรวจสอบว่าเขียน hub.db ได้ไหม { $error }
