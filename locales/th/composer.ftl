# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = ค่าเริ่มต้น ({ $model })
composer-model-default-note = โมเดลเริ่มต้นของ Claude Code (แนะนำ)
composer-model-opus-note = สำหรับงานซับซ้อนและงานประจำวัน
composer-model-fable-note = สำหรับโจทย์ที่ยากที่สุด
composer-model-sonnet-note = ทำงานง่ายๆ ได้อย่างมีประสิทธิภาพ
composer-model-haiku-note = ตอบคำถามสั้นๆ ได้เร็วที่สุด
composer-model-now = โมเดลปัจจุบัน
composer-model-api-note = โมเดลของการเชื่อมต่อ API (สลับไม่ได้)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = โมเดลอื่นๆ
composer-switches-on-send = จะสลับเมื่อส่ง
composer-switches-on-send-simplify = จะสลับเมื่อส่ง (ทำให้คำตอบกระชับ: เปิด)
composer-switches-on-send-to = จะสลับไปใช้ { $names } เมื่อส่ง
composer-effort-low = เน้นความเร็ว
composer-effort-medium = มาตรฐาน
composer-effort-high = คิดอย่างรอบคอบ
composer-effort-xhigh = คิดรอบคอบยิ่งขึ้น
composer-effort-max = คิดรอบคอบที่สุด
composer-effort-and-ultracode = Effort และ Ultracode
composer-tools-heading = เครื่องมือ
composer-tools-both = Ultracode และ Fast
composer-tools-simplify = ทำให้คำตอบกระชับ
composer-tools-simplify-on = ทำให้คำตอบกระชับ (เปิด)
composer-tools-goal = เป้าหมาย
composer-tools-goal-about = ใช้ข้อความถัดไปเป็นเป้าหมาย

## The message box

composer-placeholder = เขียนพรอมต์ถึงเอเจนต์…
composer-chat-placeholder = เขียนข้อความ…
composer-read-only = พิมพ์จาก Gasho ในเซสชันนี้ไม่ได้
composer-shell = เชลล์
composer-shell-tip = ข้อความที่ขึ้นต้นด้วย “!” จะรันเป็นคำสั่งเชลล์โดยตรง ในโหมดเชลล์ของ Claude Code
composer-send = ส่ง
composer-send-run = รัน
composer-send-schedule = ตั้งเวลา
composer-send-stop = หยุด (Esc)
composer-session-starting = กำลังรอให้เซสชันเริ่ม…
composer-session-ended = เซสชันนี้สิ้นสุดแล้ว

## The line under the message box

composer-hint-send = { $keys } ส่ง
composer-hint-run = { $keys } รันคำสั่งเชลล์
composer-hint-break = { $keys } ขึ้นบรรทัดใหม่
composer-hint-not-started-here = เซสชันนี้ไม่ได้เริ่มจาก Gasho จึงส่งข้อความไม่ได้
composer-too-long = ข้อความยาวเกินไป ให้ยาวไม่เกิน 20,000 อักขระ
composer-waiting-to-send = มี { $count } ข้อความรอส่ง จะส่งตามลำดับเมื่อทำงานเสร็จ
composer-waiting-elsewhere = ตอบคำขอนี้จาก Gasho ไม่ได้ ให้ตอบในเทอร์มินัลหรือแอปทางการ
composer-unsent = การเชื่อมต่อขาดหาย พรอมต์ล่าสุดจึงอาจยังไปไม่ถึง
composer-unsent-put-back = นำกลับมาใส่ช่องข้อความ
composer-unsent-put-back-of = นำกลับมาใส่ช่องข้อความ (เหลือ { $count })
composer-session-no-model = สลับโมเดลในเซสชันนี้ไม่ได้
composer-session-no-effort = เปลี่ยน Effort ในเซสชันนี้ไม่ได้
composer-session-no-ultracode = ใช้ Ultracode ในเซสชันนี้ไม่ได้
composer-session-no-fast = ใช้ Fast ในเซสชันนี้ไม่ได้
composer-model-no-model = สลับจากโมเดลปัจจุบันไปใช้โมเดลอื่นไม่ได้
composer-model-no-effort = เปลี่ยน Effort ของโมเดลปัจจุบันไม่ได้
composer-model-no-ultracode = ใช้ Ultracode กับโมเดลปัจจุบันไม่ได้
composer-model-no-fast = ใช้ Fast กับโมเดลปัจจุบันไม่ได้

## Attachments (src/attachment.rs)

composer-attach = แนบไฟล์
composer-plus-tip = แนบไฟล์และอื่นๆ
composer-drop = วางเพื่อแนบ
composer-attach-not-to-shell = แนบไฟล์กับคำสั่งเชลล์ไม่ได้
composer-attach-shell = แนบไฟล์กับคำสั่งเชลล์ไม่ได้
composer-attach-shell-remove = แนบไฟล์กับคำสั่งเชลล์ไม่ได้ ให้นำไฟล์แนบออก
composer-attach-too-many = แนบได้ไม่เกิน { $count } ไฟล์
composer-attach-too-large = { $name } ใหญ่กว่า { $size } MB
composer-attach-too-large-together = ไฟล์แนบรวมกันต้องไม่เกิน { $size } MB
composer-attach-too-large-to-send = ไฟล์แนบรวมกันต้องไม่เกิน { $size } MB
composer-attach-unreadable = อ่าน { $name } ไม่ได้: { $error }
composer-attach-folder = แนบ { $name } ไม่ได้ เพราะเป็นโฟลเดอร์
composer-attach-not-a-file = แนบ { $name } ไม่ได้ เพราะไม่ใช่ไฟล์ปกติ
composer-attach-problems = { $first } (และอีก { $count } รายการ)

## What was sent and waits, at the top of the message box

composer-waiting-heading = ส่งแล้ว { $count } พรอมต์
composer-waiting-cancel = ยกเลิก
composer-waiting-sending = กำลังส่ง…
composer-waiting-until-done = จะส่งเมื่อทำงานเสร็จ
composer-waiting-until-done-turn = จะส่งเมื่อทำงานเสร็จ · เป็นรอบที่ { $turn }
composer-waiting-for-step = จะไปถึงหลังขั้นตอนปัจจุบัน · ยกเลิกไม่ได้
composer-waiting-until-step = จะไปถึงหลังขั้นตอนปัจจุบัน
composer-waiting-for-answer = จะไปถึงเมื่อคุณตอบคำขอ
composer-waiting-to-join = จะรวมเข้ากับงานของพรอมต์ก่อนหน้า

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = ตั้งเวลาส่งข้อความ
composer-schedule-at = { $date } เวลา { $hour }:{ $minute }
composer-schedule-sending = จะส่ง { $time } ({ $left })
composer-schedule-soon = อีกสักครู่
composer-schedule-in-minutes = อีก { $count } นาที
composer-schedule-in-hours = อีก { $count } ชม.
composer-schedule-in-hours-minutes = อีก { $hours } ชม. { $minutes } นาที
composer-schedule-in-days = อีก { $count } วัน
composer-schedule-in-days-hours = อีก { $days } วัน { $hours } ชม.
composer-schedule-sends-note = { $sending } แม้ปิดหน้าจอนี้อยู่
composer-schedule-failed = ข้อความที่ตั้งเวลาไว้ { $time } ส่งไม่สำเร็จ
composer-schedule-change = เปลี่ยน
composer-schedule-cancel = ยกเลิก
composer-schedule-dismiss = ปิด
composer-schedule-no-files = ตั้งเวลาข้อความที่มีไฟล์แนบไม่ได้ ให้นำไฟล์แนบออก หรือไม่ตั้งเวลา
composer-schedule-no-goal = ตั้งเวลาเป้าหมายไม่ได้ ให้ปิดเป้าหมาย หรือไม่ตั้งเวลา
composer-schedule-past = เลยเวลาที่จะส่งแล้ว ให้เลือกเวลาใหม่
composer-schedule-not-kept = ตั้งเวลาไม่ได้
composer-schedule-not-canceled = ยกเลิกไม่ได้
composer-schedule-heading = ตั้งเวลาส่งข้อความ
composer-schedule-edit-heading = เปลี่ยนเวลาส่ง
composer-schedule-time = เวลา
composer-schedule-pick-later = เลือกเวลาที่ผ่านไปแล้วไม่ได้
composer-schedule-confirm = ยืนยัน
composer-schedule-not-changed = เปลี่ยนเวลาไม่ได้

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = รอบที่ { $turn } · { $heading }
composer-next-if-stopped = ถ้าหยุดโดยไม่ตอบ พรอมต์แรกที่ส่งไว้จะเป็นพรอมต์ถัดไป
composer-next-if-denied = ถ้าปฏิเสธ พรอมต์แรกที่ส่งไว้จะเป็นพรอมต์ถัดไป

## A permission request

composer-permission-heading = คำขอสิทธิ์
composer-permission-input = อินพุต
composer-permission-allow = อนุญาต
composer-permission-always = อนุญาตเสมอ ({ $what })
composer-permission-always-tip = ต่อจากนี้จะอนุญาตโดยไม่ถาม: { $what }
composer-permission-deny = ปฏิเสธ
composer-permission-deny-claude = Claude จะหยุดทำงาน และรอพรอมต์ถัดไป
composer-permission-deny-agent = แจ้ง { $agent } ว่าคุณปฏิเสธ แล้ว { $agent } จะตอบกลับตามนั้น
composer-permission-old-daemon = ตอบจาก Gasho ไม่ได้ เพราะ gasho-daemon ในเครื่องรันงานนี้เก่าเกินไป ให้ตอบในเทอร์มินัลหรือแอปทางการ

## A question

composer-question-from = คำถามจาก { $agent }
composer-question-many = เลือกได้หลายข้อ
composer-question-as-message = ตอบคำถามนี้จาก Gasho โดยตรงไม่ได้ เมื่อตอบ คำถามในเทอร์มินัลจะปิด แล้วคำตอบจะส่งถึง Claude เป็นข้อความถัดไป
composer-question-answered = ตอบแล้ว { $answered } จาก { $total }
composer-question-sent = ส่งแล้ว
composer-question-answer = ตอบ
composer-question-answer-all = ตอบให้ครบทุกข้อ
composer-question-stop = หยุดโดยไม่ตอบ
composer-question-stop-claude = หยุดงานของ Claude โดยไม่ตอบคำถาม แล้ว Claude จะรอพรอมต์ถัดไป
composer-question-stop-agent = ส่งกลับให้ { $agent } โดยไม่ตอบคำถาม
composer-question-bubble = ✋ คำถาม

## A question to answer in the terminal

composer-terminal-badge = ตอบในเทอร์มินัล
composer-terminal-expired = คำถามหมดเวลาแล้ว จึงตอบจาก Gasho ไม่ได้อีก ให้ตอบในเทอร์มินัล
composer-terminal-undelivered = คำถามนี้มาไม่ถึง Gasho จึงตอบจากที่นี่ไม่ได้ ให้ตอบในเทอร์มินัล
composer-terminal-unanswerable = ตอบคำถามนี้จาก Gasho ไม่ได้อีกแล้ว ให้ตอบในเทอร์มินัล
composer-terminal-attach = รันคำสั่งนี้ในเครื่องรันงาน เพื่อเปิดเทอร์มินัลของเซสชันนี้ (Ctrl+] เพื่อออก)
composer-terminal-list = รันคำสั่งนี้ในเครื่องรันงาน เพื่อดูรายการเทอร์มินัลของเซสชัน
composer-terminal-pick = หาชื่อที่ตรงกับโฟลเดอร์ของเซสชันนี้ ({ $folder }) ในรายการ แล้วเปิดด้วย { $command } (Ctrl+] เพื่อออก)
composer-terminal-pick-command = gasho-daemon attach <ชื่อ>
composer-open-official-app = เปิดในแอปทางการ

## A plan to approve

composer-plan-heading = การอนุมัติแผน
composer-plan-question = { $agent } วางแผนแล้ว ทำตามแผนนี้เลยไหม
composer-plan-auto = ใช่ ทำในโหมด auto
composer-plan-edits = ใช่ และอนุมัติการแก้ไขทีละครั้ง
composer-plan-edits-tip = ขอสิทธิ์ทุกครั้งที่แก้ไขไฟล์
composer-plan-revise = บอกสิ่งที่ควรแก้
composer-plan-send = ส่ง
composer-plan-stop = หยุด
composer-plan-stop-tip = หยุดงานของ Claude โดยไม่อนุมัติแผน แล้ว Claude จะรอพรอมต์ถัดไป

## The work running in the background

composer-background-heading = กำลังรันเบื้องหลัง
composer-background-show = แสดงรายการที่รันเบื้องหลัง
composer-background-hide = ซ่อนรายการที่รันเบื้องหลัง
composer-background-stop = หยุด
composer-background-stop-tip = หยุดในรายการงานของ Claude Code และแจ้งให้ Claude ทราบว่าหยุดแล้ว
composer-background-stop-all = หยุดทั้งหมด
composer-background-stop-all-tip = หยุดทุกอย่างที่รันเบื้องหลัง
composer-background-stopping = กำลังหยุด…

## A paused session coming back

composer-resuming = กำลังให้ { $agent } ทำต่อ
composer-not-resumed = ทำต่อไม่ได้: { $error }
composer-resume-again = ลองอีกครั้ง
