# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = ออร์เคสเตรชัน

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = เซสชันนี้จะเป็นออร์เคสเตรเตอร์ คอยมอบหมายงานให้เซสชันของเอเจนต์และโมเดลอื่น แล้วรวบรวมผลลัพธ์
orchestration-commander-model = โมเดลของออร์เคสเตรเตอร์
orchestration-launch = เริ่มแบบออร์เคสเตรชัน…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } ของ { $agent }
orchestration-limit-of-account = { $limit } ของ { $agent } ({ $account })
orchestration-limit-of-model = ขีดจำกัด { $model }
orchestration-reached = ถึง{ $limit } แล้ว
orchestration-used = ใช้{ $limit } ไปแล้ว { $percent }%
orchestration-near = ใกล้ถึง{ $limit } แล้ว
orchestration-as-reached = เพราะถึง{ $limit } แล้ว
orchestration-as-used = เพราะใช้{ $limit } ไปแล้ว { $percent }%
orchestration-as-near = เพราะใกล้ถึง{ $limit } แล้ว
orchestration-resets = { " " }จะ{ $reset }
orchestration-reset-done = { " " }ตอนนี้รีเซ็ตแล้ว
orchestration-stays-once-usable = ทำต่อในบทสนทนานี้ได้ เมื่อกลับมาใช้ได้อีกครั้ง
orchestration-stays-after-reset = ทำต่อในบทสนทนานี้ได้ หลังรีเซ็ตแล้ว
orchestration-stays = ทำต่อในบทสนทนานี้ได้ตามเดิม
orchestration-not-switched = “ไม่สลับ”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = การส่งต่อออร์เคสเตรเตอร์
orchestration-handoff-about = เมื่อกด “ส่งต่อ” โมเดลที่เลือกจะเป็นออร์เคสเตรเตอร์ตัวใหม่ โดยรับช่วงความคืบหน้าของขั้นตอน และงานที่กำลังทำอยู่ไปทำต่อ บทสนทนานี้จะยังอยู่
orchestration-handoff-none = ตอนนี้ไม่มีโมเดลที่รับช่วงต่อได้ แต่ละโมเดลใช้ไม่ได้ หรือใกล้ถึงขีดจำกัดการใช้งานแล้ว บทสนทนานี้จะยังอยู่
orchestration-handoff-best = แนะนำ
orchestration-handoff-keep = ไม่สลับ
orchestration-handoff-go = ส่งต่อ
orchestration-handoff-going = กำลังส่งต่อ…
orchestration-handoff-failed = ทำไม่สำเร็จ โปรดลองอีกครั้ง
orchestration-handoff-notice = การส่งต่อ “{ $session }”: { $says }
orchestration-rerouted = สลับจาก { $from } ไปใช้ { $to } แล้ว
orchestration-trust = การเชื่อถือโฟลเดอร์
orchestration-trust-asks = เชื่อถือโฟลเดอร์นี้และเริ่ม “{ $name }” ไหม
orchestration-trust-about = ถ้าเชื่อถือโฟลเดอร์นี้ Claude Code จะอ่านและเขียนไฟล์ในโฟลเดอร์ และรันคำสั่งได้ การตั้งค่าและ hooks ในโฟลเดอร์อาจทำงานโดยไม่ถามคุณก่อน Claude Code จะจำตัวเลือกนี้ไว้ และไม่ถามอีก
orchestration-trust-changed = คำเตือนจาก Claude Code เปลี่ยนไป จึงยังไม่ได้เชื่อถือโฟลเดอร์นี้ ตรวจดูคำเตือนใหม่ แล้วตอบอีกครั้ง
orchestration-trust-refusing = “ไม่เชื่อถือ”: งานนี้จะไม่เริ่ม และจะแจ้งให้ออร์เคสเตรเตอร์ทราบ
orchestration-trust-refuse = ไม่เชื่อถือ
orchestration-trust-go = เชื่อถือและเริ่ม
orchestration-trust-going = กำลังเริ่ม…
orchestration-trust-notice = การเชื่อถือโฟลเดอร์ของ “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = ยังไม่ได้ติดตั้ง { $agent }
orchestration-logged-out = ยังไม่ได้เข้าสู่ระบบ { $agent }
orchestration-untold = ตรวจสอบสถานะของ { $agent } ไม่ได้
orchestration-no-account = ไม่มีการเชื่อมต่อ API นี้

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count } บทบาท · { $changed }
orchestration-value-built-in = ค่าในตัว
orchestration-value-changed = แก้ไขแล้ว
orchestration-needs-update = ต้องอัปเดต
orchestration-old-hub = ต้องใช้เซิร์ฟเวอร์ Gasho (gasho-hub) ที่บันทึกการตั้งค่านี้ได้ อัปเดต gasho-hub แล้วจะเปลี่ยนได้ที่นี่
orchestration-old-daemon = ไม่มีเครื่องรันงานที่ gasho-daemon รองรับการตั้งค่านี้ อัปเดต gasho-daemon แล้วจะเปลี่ยนได้ที่นี่
orchestration-not-saved-yet = สิ่งที่แสดงอยู่นี้ยังไม่ได้บันทึก อุปกรณ์อื่นและ gasho-daemon ยังใช้การตั้งค่าเดิมอยู่
orchestration-not-kept = บันทึกไม่ได้: { $why }
orchestration-discard = ทิ้งการเปลี่ยนแปลง
orchestration-save-again = บันทึกอีกครั้ง
orchestration-reset = คืนค่าเริ่มต้น
orchestration-reset-ask = ล้างการตั้งค่าออร์เคสเตรชันทั้งหมด แล้วกลับไปใช้ค่าเริ่มต้นในตัวไหม บทบาทที่เพิ่มและจุดเด่นที่แก้ไขไว้จะหายไปด้วย
orchestration-reset-confirm = กลับไปใช้ค่าเริ่มต้นในตัว

## Its orchestrator

orchestration-commander = ออร์เคสเตรเตอร์
orchestration-commander-about = โมเดลที่เลือกไว้ให้ก่อน เมื่อเปิด “ออร์เคสเตรชัน” ในหน้าเริ่มเซสชัน
orchestration-commander-none = ไม่กำหนด (เลือกในหน้าเริ่มเซสชัน)
orchestration-own-model = โมเดลเริ่มต้น
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (การเชื่อมต่อ API)
orchestration-api-of = การเชื่อมต่อ API ของ { $agent }

## Its roles

orchestration-roles = โมเดลของแต่ละบทบาท
orchestration-roles-about = บทบาทของงานที่ออร์เคสเตรเตอร์มอบหมาย ตัวเลือกแรกที่ใช้ได้เมื่อไล่จากบนลงล่าง จะรับบทบาทนั้น การตั้งค่านี้เหมือนกันทุกอุปกรณ์
orchestration-role = บทบาท
orchestration-role-model = โมเดล
orchestration-role-and-model = บทบาทและโมเดล
orchestration-role-own = กำหนดเอง
orchestration-role-changed = แก้ไขแล้ว
orchestration-role-no-model = ตอนนี้ไม่มีโมเดลที่ใช้ได้
orchestration-role-others = อีก { $count } ตัวเลือก
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon จะอ่านรายการโมเดลของ { $agent } เมื่อมอบหมายงานให้ครั้งแรก
orchestration-unread-short = ยังไม่ทราบว่าใช้ได้หรือไม่
orchestration-role-reset = คืนบทบาทนี้เป็นค่าในตัว
orchestration-role-delete = ลบบทบาทนี้
orchestration-candidate-add = เพิ่มโมเดล…
orchestration-candidate-remove = นำออกจากตัวเลือก
orchestration-role-new = เพิ่มบทบาท
orchestration-role-new-name = ชื่อบทบาท (ตัวอย่าง: แปลภาษา)
orchestration-role-new-model = โมเดล…
orchestration-role-new-add = เพิ่ม
orchestration-role-no-name = ป้อนชื่อบทบาท
orchestration-role-there = มี “{ $name }” อยู่แล้ว
orchestration-role-pick-model = เลือกโมเดลสำหรับบทบาทนี้
orchestration-role-too-many = บทบาทที่แก้ไขและที่เพิ่ม รวมกันต้องไม่เกิน { $max } บทบาท

## The Effort of a role

orchestration-effort-recommended = แนะนำ
orchestration-effort-recommended-of = แนะนำ ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = คงที่
orchestration-effort-as-role = เหมือนกับบทบาท
orchestration-effort-fixed-about = ใช้ระดับนี้เสมอ ไม่ว่าออร์เคสเตรเตอร์จะตัดสินใจอย่างไร ถ้าโมเดลไม่มีระดับนี้ จะใช้ระดับที่ใกล้เคียง
orchestration-effort-about = ออร์เคสเตรเตอร์จะเลือกตามความยากของงาน
orchestration-effort-usual-about = ปกติใช้ { $usual } แต่ออร์เคสเตรเตอร์อาจเปลี่ยนให้เหมาะกับงาน
orchestration-effort-range-about = ปกติใช้ { $usual } ส่วนงานยากใช้ { $hard } แต่ออร์เคสเตรเตอร์อาจเปลี่ยนได้

## What the models are good at

orchestration-models = จุดเด่นของโมเดล
orchestration-models-about = ออร์เคสเตรเตอร์จะอ่านข้อมูลนี้ เมื่อเลือกโมเดลที่จะมอบหมายงานให้ การตั้งค่านี้เหมือนกันทุกอุปกรณ์
orchestration-models-others = โมเดลอื่นๆ ({ $count })
orchestration-models-none = ยังไม่ได้เขียนจุดเด่น
orchestration-tags = สิ่งที่ถนัด (คั่นด้วยเครื่องหมายจุลภาค)
orchestration-tags-example = ตัวอย่าง: เร็ว, ค้นคว้า
orchestration-tags-too-many = ใส่สิ่งที่ถนัดได้ไม่เกิน { $max } อย่าง
orchestration-tag-too-long = สิ่งที่ถนัดแต่ละอย่าง ยาวได้ไม่เกิน { $max } อักขระ
orchestration-note = โน้ต
orchestration-note-example = ตัวอย่าง: ถนัดรีวิวโค้ด Rust
orchestration-model-reset = กลับไปใช้ค่าในตัว
orchestration-model-clear = ล้างจุดเด่น

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = เมื่อใกล้ถึงขีดจำกัดการใช้งาน
orchestration-limits-about = สัดส่วนการใช้งานที่จะสลับไปใช้โมเดลอื่น ก่อนที่งานจะหยุดเพราะถึงขีดจำกัด งานที่มอบหมายจะสลับโดยอัตโนมัติ ส่วนออร์เคสเตรเตอร์จะถามคุณก่อนสลับ การตั้งค่านี้เหมือนกันทุกอุปกรณ์
orchestration-limits-worker = งานที่มอบหมาย
orchestration-limits-worker-about = เมื่อใช้ถึงสัดส่วนนี้ งานจะสลับไปใช้ตัวเลือกถัดไปของบทบาทโดยอัตโนมัติ
orchestration-limits-commander-about = เมื่อใช้ถึงสัดส่วนนี้ จะถามคุณในบทสนทนาว่าจะส่งต่อให้โมเดลอื่นไหม
orchestration-limits-default = { $share }% (ค่าเริ่มต้น)
