# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = หน้าแรก
home-server-count = เครื่องรันงาน { $count } เครื่อง
home-session-count = { $count } เซสชัน
home-new-session = เซสชันใหม่
home-reset-order = คืนการจัดวางเดิม
home-reset-order-tip = จัดไทล์กลับเป็นลำดับเดิม
home-order-not-saved = บันทึกลำดับของไทล์ไม่ได้ { $error }
home-tile-move = ลากเพื่อย้าย (ใช้ปุ่มลูกศรได้ด้วย)

## The numbers at the top

home-busy = กำลังทำงาน
home-waiting = รอคุณตอบ
home-idle = ว่างอยู่
home-sent = พรอมต์ที่ส่ง
home-tokens = โทเค็น
home-names-more = { $names } และอีก { $count }
home-names-none = ไม่มี
home-last-day = 24 ชม. ล่าสุด
home-last-day-both = 24 ชม. ล่าสุด (Claude Code, Codex)
home-last-day-subagents = 24 ชม. ล่าสุด (รวมเอเจนต์ย่อย)
home-day-before = เทียบกับ 24 ชม. ก่อนหน้า
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = เซสชัน
home-sessions-none = ยังไม่มีเซสชันที่เริ่มจาก Gasho
home-sessions-loading = กำลังรอรายการ…
home-start-session = เริ่มเซสชัน
home-show-less = แสดงน้อยลง
home-show-all = แสดงทั้งหมด ({ $count })
home-queued = รอส่ง { $count }
home-session-tokens = { $total } โทเค็น
home-session-tokens-with = โทเค็นที่เซสชันนี้ใช้ไปจนถึงตอนนี้ (รวมเอเจนต์ย่อย)
home-session-tokens-without = โทเค็นที่เซสชันนี้ใช้ไปจนถึงตอนนี้ (ไม่รวมเอเจนต์ย่อย)
home-cost = ${ $cost }
home-needs-permission = คำขอสิทธิ์
home-needs-answer = รอคำตอบ
home-waits-for-answer = รอให้คุณตอบคำถาม
home-waits-for-plan = รอให้คุณอนุมัติแผน
home-waits = รอคุณตอบ

## The notifications

home-notifications = การแจ้งเตือน
home-notifications-count = { " " }({ $count })
home-notifications-spread = แสดงทั้งหมด
home-notifications-stack = ซ้อน
home-notifications-read = อ่านแล้วทั้งหมด
home-notifications-none = ไม่มีการแจ้งเตือนใหม่

## The tokens

home-breakdown = โทเค็นแยกตามประเภท (24 ชม. ล่าสุด)
home-breakdown-none = ไม่มีการใช้โทเค็นใน 24 ชม. ล่าสุด
home-tokens-input = อินพุต
home-tokens-output = เอาต์พุต
home-tokens-cache-write = เขียนแคช
home-tokens-cache-read = อ่านแคช
home-tokens-cache-read-note = การอ่านแคช คือการอ่านบทสนทนาก่อนหน้าซ้ำทุกครั้ง
home-heatmap = ฮีตแมปโทเค็น
home-heatmap-loading = กำลังโหลด…
home-heatmap-none = ยังไม่มีการใช้โทเค็น เมื่อเซสชันที่เริ่มจาก Gasho ใช้โทเค็น จำนวนของแต่ละวันจะแสดงที่นี่
home-heatmap-outdated = ไม่มี gasho-daemon ที่ส่งจำนวนโทเค็นรายวัน อัปเดต gasho-daemon แล้วจะแสดงที่นี่
home-heatmap-note = แบ่งวันตามเวลาญี่ปุ่น รวมเอเจนต์ย่อย
home-heatmap-note-both = แบ่งวันตามเวลาญี่ปุ่น Claude Code รวมเอเจนต์ย่อย แต่ Codex ไม่รวม

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = โทเค็น
home-heatmap-less = น้อย
home-heatmap-more = มาก
home-heatmap-best = สูงสุด { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } ใน 1 ปีที่ผ่านมา
home-heatmap-months = { $total } { $unit } ใน { $count } เดือนที่ผ่านมา
home-heatmap-weeks = { $total } { $unit } ใน { $count } สัปดาห์ที่ผ่านมา

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = ส่ง { $count } ไฟล์
home-did-send-prompt = ส่งพรอมต์
home-did-what = { $did }: { $what }
home-did-allow = อนุญาต
home-did-allow-always = อนุญาตเสมอ
home-did-deny = ปฏิเสธ
home-did-answer = ตอบคำถาม
home-did-approve = อนุมัติแผน
home-did-revise = ขอให้แก้แผน
home-did-answer-permission = ตอบคำขอสิทธิ์
home-did-stop-at-question = หยุดโดยไม่ตอบคำถาม
home-did-stop-at-plan = หยุดโดยไม่อนุมัติแผน
home-did-screen = ควบคุมหน้าจอ
home-did-screen-times = ควบคุมหน้าจอ { $count } ครั้ง
home-did-screen-times-on = ควบคุมหน้าจอ { $count } ครั้ง · { $device }
home-did-screen-times-on-others = ควบคุมหน้าจอ { $count } ครั้ง · { $device } และอื่นๆ
home-did-enable-plugin = เปิดใช้ปลั๊กอิน
home-did-disable-plugin = ปิดใช้ปลั๊กอิน
home-did-move-plugin = เปลี่ยนเครื่องรันงานของปลั๊กอิน
home-did-set-plugin = เปลี่ยนการตั้งค่าปลั๊กอิน
home-did-add-plugin = เพิ่มปลั๊กอิน
home-did-update-plugin = อัปเดตปลั๊กอิน
home-did-remove-plugin = นำปลั๊กอินออก
home-did-update-daemon = อัปเดต gasho-daemon
home-did-open-terminal = เปิดเทอร์มินัล
home-did-close-terminal = ปิดเทอร์มินัล
home-did-end-terminal = จบการทำงานของเทอร์มินัล
home-did-create-folder = สร้างโฟลเดอร์
home-did-start = เริ่ม
home-did-trust-and-start = เชื่อถือและเริ่ม
home-did-clone = โคลน
home-did-add-repo = เพิ่มรีโพ
home-did-remove-repo = นำรีโพออก
home-did-create-file = สร้างไฟล์
home-did-save-file = บันทึกไฟล์
home-did-interrupt = หยุดงาน
home-did-stop-task = หยุดงานเบื้องหลัง
home-did-stop-tasks = หยุดงานเบื้องหลังทั้งหมด
home-did-rename = เปลี่ยนชื่อ
home-did-rename-unnamed = เปลี่ยนชื่อเซสชัน
home-did-fork = ฟอร์ก
home-did-fork-unnamed = ฟอร์กเซสชัน
home-did-delete = ลบ
home-did-delete-unnamed = ลบเซสชัน
home-did-pin = ปักหมุดแท็บ
home-did-unpin = เลิกปักหมุดแท็บ
home-did-end-outside = ปิดบทสนทนานอก Gasho
home-did-delete-worktree = ลบ worktree
home-did-delete-worktree-force = ลบ worktree (ทิ้งการเปลี่ยนแปลง)
home-operations = การดำเนินการล่าสุด
home-operations-none = ยังไม่มีการดำเนินการ
home-operation-of-plugin = ปลั๊กอิน
home-operation-of-ended = เซสชันที่สิ้นสุดแล้ว

## The working servers

home-machines = เครื่องรันงาน
home-machines-none = ยังไม่ได้ลงทะเบียนเครื่องรันงาน
home-machine-sessions = { $count } เซสชัน
home-machine-can-update = { $facts } (มีอัปเดต)
home-machine-offline = ออฟไลน์ · เชื่อมต่อล่าสุด { $when }

## The memory

home-memory = หน่วยความจำ
home-memory-caution = ควรระวัง
home-memory-warning = คำเตือน
home-memory-unsupported = ไม่รองรับ
