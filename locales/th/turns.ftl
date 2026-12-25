# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = เสร็จแล้ว
turns-state-ask = คำถาม
turns-state-wait = รอคุณ
turns-state-working = กำลังทำงาน
turns-state-progress = ยังไม่จบ
turns-state-post = โพสต์

## What the message box says while it is empty

turns-placeholder-reaction = เขียนว่าจะให้ทำอะไรเมื่อไร
turns-placeholder-next = ส่งพรอมต์ต่อ
turns-placeholder-next-number = ส่งเพื่อเริ่มรอบที่ { $turn } และไปที่รอบล่าสุด
turns-placeholder-interrupt = ส่งพรอมต์แทรกระหว่างทำงาน
turns-placeholder-interrupt-number = ส่งเพื่อเพิ่มในงานของรอบที่ { $turn }
turns-placeholder-after-work = พรอมต์ที่จะส่งหลังงานนี้
turns-placeholder-after-work-number = ส่งเพื่อเริ่มรอบที่ { $turn } หลังงานนี้

## The button to the latest turn, over the message box

turns-latest = กลับไปที่รอบล่าสุด (รอบที่ { $turn })
turns-latest-working = กำลังทำรอบที่ { $turn } · ดู
turns-latest-waiting = รอบที่ { $turn } รอคุณตอบ · ดู
turns-latest-ask = รอบที่ { $turn } มีคำถามถึงคุณ · ดู
turns-latest-done = รอบที่ { $turn } เสร็จแล้ว · ดู

## The row of the turns, and what shows over one the pointer is on

turns-earlier = ก่อนหน้า { $count } รอบ
turns-preview = รอบที่ { $turn } · { $from } → { $to }
turns-preview-state = รอบที่ { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = คุณ: { $prompt }

## The list of the turns

turns-list = รายการ
turns-list-all = { $count } รอบ เรียงจากใหม่สุด
turns-list-found = { $count } รอบ
turns-list-none = ไม่มีรอบที่ตรงกัน
turns-list-gap = — เว้นช่วงตั้งแต่ { $from } ถึง { $to }

## A turn's page

turns-heading = รอบที่ { $turn } · คุณ
turns-heading-at = รอบที่ { $turn } · คุณ · { $time }
turns-heading-post = รอบที่ { $turn } · { $name } รัน · { $time }
turns-post-event = เหตุการณ์: { $event }
turns-post-ran = { $name } รันแล้ว
turns-answers-ask = ตอบคำถามของรอบที่ { $turn }
turns-answered-by = คำตอบของคุณ: “{ $prompt }” (รอบที่ { $turn })
turns-took = { $time } · { $minutes } นาที
turns-added = เพิ่มเติม
turns-added-at = เพิ่มเติม · ได้รับเมื่อ { $time }
turns-stop-hook = ทำต่อด้วย Stop hook
turns-steps-hidden = ไม่ได้แสดง: ข้อความระหว่างทาง { $said } ข้อความ และการเรียกเครื่องมือ { $tools } ครั้ง
turns-steps-show = แสดงข้อความระหว่างทาง
turns-steps-hide = ซ่อน

## A turn just sent, or under way

turns-sent-sending = กำลังส่ง…
turns-sent-starting = กำลังเริ่มทำงาน…
turns-working-tool = กำลังทำงาน · เรียกเครื่องมือครั้งที่ { $call }
turns-answer-comes = คำตอบจะแสดงที่นี่เมื่อทำงานเสร็จ
turns-waiting = รอคุณตอบ
turns-waiting-tip = ตอบในช่องข้อความ

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = อนุญาต { $what }
turns-answer-always = อนุญาต { $what } เสมอ
turns-answer-deny = ปฏิเสธ { $what }
turns-answer-question = ตอบคำถาม: { $what }
turns-answer-approve = อนุมัติแผน
turns-answer-revise = ขอให้แก้แผน: { $what }

## Skills

turns-skill = สกิล
turns-skill-started = เริ่ม { $skill } แล้ว
turns-skills-used = สกิลที่ใช้
turns-skill-by-person = คุณพิมพ์
turns-skill-by-claude = Claude ใช้
turns-skill-args = อาร์กิวเมนต์
turns-skill-tools = เรียกเครื่องมือ { $count } ครั้งระหว่างใช้
turns-skill-using = กำลังใช้ { $skill }
turns-skill-using-since = กำลังใช้ { $skill } · ตั้งแต่ { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = กำลังสร้าง
turns-reply-complete = เสร็จแล้ว
turns-reply-error = ข้อผิดพลาด
turns-reply-cancelled = หยุดกลางคัน
turns-working-since = กำลังทำงาน · ตั้งแต่ { $time }
turns-reply-haiku = หัวข้อที่ Haiku เขียน
turns-reply-regenerate = สร้างใหม่
turns-reply-not-regenerated = สร้างคำตอบใหม่ไม่ได้: { $error }
turns-reply-not-sent = ส่งพรอมต์ไม่ได้
turns-reply-maybe-sent = พรอมต์อาจยังไม่ได้ส่ง ถ้าไม่มีในบทสนทนา ให้ลองอีกครั้ง
turns-cvp = CVP ({ $tier })
turns-cvp-account = เปิดใช้ CVP ในการตั้งค่าบัญชี
turns-cvp-on = เปิดใช้ CVP อยู่

## What the agent does while it works

turns-now = ตอนนี้
turns-awaiting-what = กำลังรอ
turns-awaiting-then = หลังจากนั้น
turns-told = ข้อความที่เขียน
turns-activity-empty = ยังไม่ได้ทำอะไร
turns-activity-waiting = กำลังรอ
turns-activity-more = อีก { $count } ขั้นตอน
turns-activity-less = แสดงน้อยลง

## Its steps, and the tool calls in them

turns-steps = ขั้นตอน
turns-steps-done = เสร็จ { $done } จาก { $count }
turns-waiting-steps = ขั้นตอน
turns-waiting-steps-at = ขั้นตอน { $step } / { $steps }
turns-step-tools = เรียกเครื่องมือ { $count } ครั้ง
turns-step-errors = ผิดพลาด { $count } ครั้ง
turns-step-running = กำลังรัน
turns-step-success = สำเร็จ
turns-step-error = ผิดพลาด
turns-step-stopped = หยุดแล้ว
turns-step-no-result = ไม่มีผลลัพธ์
turns-step-said = ข้อความระหว่างทาง
turns-step-args = อาร์กิวเมนต์
turns-step-no-args = (ไม่มี)

## What runs in the background

turns-background = กำลังรันเบื้องหลัง
turns-background-still = ยังรันอยู่
turns-task-monitor = เฝ้าดู
turns-task-agent = เอเจนต์ย่อย
turns-task-workflow = เวิร์กโฟลว์
turns-task-shell = เชลล์
turns-task-since = รันมาแล้ว { $time }
turns-task-stop = หยุด
turns-task-stopping = กำลังหยุด…
turns-task-stop-tip = หยุดในรายการงานของ Claude Code และแจ้งให้ Claude ทราบ
