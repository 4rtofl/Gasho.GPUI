# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = งานอัตโนมัติ
reactions-automations-list = งานอัตโนมัติทั้งหมด
reactions-automations-none = ไม่มีงานอัตโนมัติ สร้างได้โดยขอในเซสชัน เช่น “เมื่อ PR ได้รับรีวิว ให้รัน /auto-review-triage”
reactions-with-chrome = พร้อม Chrome
reactions-with-chrome-tip = เซสชันที่เริ่มจะมี Claude in Chrome ให้ใช้
reactions-draft = แบบร่าง (ยังไม่ได้กำหนดว่าจะทำอะไรเมื่อไร)
reactions-conditions = เงื่อนไข: { $conditions }
reactions-folder-undecided = ยังไม่ได้กำหนด
reactions-prompt = พรอมต์
reactions-working-server = เครื่องรันงาน
reactions-last-run = รันล่าสุด
reactions-never-ran = ยังไม่เคย

## The list of the Reactions

reactions-new = Reaction ใหม่
reactions-group-draft = แบบร่าง
reactions-group-enabled = เปิดใช้อยู่
reactions-group-paused = พักไว้
reactions-enabled = เปิดใช้อยู่
reactions-paused = พักไว้
reactions-none-yet = ยังไม่มี Reaction
reactions-none-yet-how = เลือกอีโมจิและชื่อเพื่อสร้าง แล้วกำหนดในบทสนทนา ว่าจะทำอะไรเมื่อไร
reactions-older-daemon = gasho-daemon ใน { $names } เก่าเกินไป งานอัตโนมัติในนั้นจึงไม่แสดงที่นี่ อัปเดตแล้วจะแสดงเป็น Reaction

## A Reaction and its conversation

reactions-not-found = ไม่พบ Reaction นี้ อาจถูกลบไปแล้ว หรือเครื่องรันงานของ Reaction นี้ออฟไลน์อยู่
reactions-chat-preparing = กำลังเตรียมบทสนทนา…
reactions-chat-failed = เตรียมบทสนทนาไม่ได้
reactions-offline = { $server } ออฟไลน์อยู่ คุยต่อจากเดิมได้เมื่อกลับมาเชื่อมต่อ
reactions-intro-draft = กำหนดในบทสนทนานี้ว่าจะทำอะไรเมื่อไร เช่น เขียนว่า “เมื่อรีวิวขอให้แก้ไข PR ใน 4rtofl/Gasho.Epic ให้รัน /auto-review-triage ใน worktree ของ PR นั้น”
reactions-intro = ในบทสนทนานี้ คุณเปลี่ยนเหตุการณ์ เงื่อนไข และพรอมต์ หรือพักไว้ได้ ผลของการรันแต่ละครั้งจะโพสต์ที่นี่
reactions-pause = พัก
reactions-resume = เปิดใช้
reactions-resume-undecided = เปิดใช้ได้ เมื่อกำหนดแล้วว่าจะทำอะไรเมื่อไร
reactions-run-now = รันเลย
reactions-run-undecided = รันได้ เมื่อกำหนดแล้วว่าจะทำอะไรเมื่อไร
reactions-run-needs-pr = Reaction นี้รันใน worktree ของแบรนช์ของ PR จึงรันตอนนี้ไม่ได้ เพราะไม่มี PR ให้รัน
reactions-run-needs-session = Reaction นี้รันในโฟลเดอร์ของเซสชันที่หยุด จึงรันตอนนี้ไม่ได้ เพราะไม่มีเซสชันที่หยุดให้รัน
reactions-edit = เปลี่ยนชื่อและอีโมจิ
reactions-delete-note = บทสนทนาจะถูกลบด้วย

## Its dialog

reactions-new-note = เลือกอีโมจิและชื่อ ที่จะแสดงในแถบข้างและรายการ เมื่อสร้างแล้ว ค่อยกำหนดในบทสนทนา ว่าจะทำอะไรเมื่อไร
reactions-edit-note = เปลี่ยนอีโมจิและชื่อ ที่แสดงในแถบข้างและรายการ
reactions-emoji = อีโมจิของไอคอน
reactions-no-emoji = ไม่ใช้อีโมจิ (ใช้อักษรแรกของชื่อ)
reactions-create = สร้าง
reactions-creating = กำลังสร้าง…
reactions-name-empty = ป้อนชื่อ
reactions-name-long = ชื่อยาวได้ไม่เกิน { $max } อักขระ
reactions-name-taken = เครื่องรันงานนี้มี Reaction ชื่อนี้อยู่แล้ว
reactions-not-created = สร้างไม่ได้
reactions-not-run = รันไม่ได้

## What starts it (src/automation.rs)

reactions-when-review = เมื่อ PR ใน { $repo } ได้รับรีวิว
reactions-when-checks = เมื่อ CI ของ PR ใน { $repo } เสร็จ
reactions-when-comment-issue = เมื่อ Issue ใน { $repo } มีคอมเมนต์
reactions-when-comment-pr = เมื่อ PR ใน { $repo } มีคอมเมนต์
reactions-when-comment = เมื่อ Issue หรือ PR ใน { $repo } มีคอมเมนต์
reactions-when-review-request = เมื่อมีการขอรีวิว PR ใน { $repo }
reactions-when-days = ทุกวัน { $days } เวลา { $time }
reactions-when-every-day = ทุกวัน เวลา { $time }
reactions-when-stopped-question = เมื่อเซสชันหยุดเพื่อถามคำถาม
reactions-when-stopped-ended = เมื่อเซสชันทำงานจบรอบ
reactions-when-stopped-either = เมื่อเซสชันหยุดเพื่อถามคำถาม หรือทำงานจบรอบ
reactions-when-stopped = เมื่อเซสชันหยุด
reactions-when-unknown = ทริกเกอร์ที่ Gasho เวอร์ชันนี้อ่านไม่ได้
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = worktree ของแบรนช์ของ PR
reactions-folder-of-stopped = โฟลเดอร์ของเซสชันที่หยุด

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = รีวิวโดย { $author }
reactions-if-approved = ผลรีวิวคืออนุมัติ
reactions-if-changes-requested = ผลรีวิวคือขอให้แก้ไข
reactions-if-commented = ผลรีวิวคือคอมเมนต์
reactions-if-verdict = ผลรีวิวคือ { $state }
reactions-if-body = เนื้อหามี “{ $body }”
reactions-if-success = CI ผ่าน
reactions-if-failure = CI ไม่ผ่าน
reactions-if-result = ผลลัพธ์คือ { $state }
reactions-if-comment-by = คอมเมนต์โดย { $author }
reactions-requested-of = ขอรีวิวจาก { $reviewer }
reactions-requested-of-me = ขอรีวิวจากคุณ
reactions-pr-of = PR ของ { $author }
reactions-if-session-in = เซสชันใน { $folder }
reactions-if-question = คำถามมี “{ $body }”
reactions-if-last-reply = คำตอบล่าสุดมี “{ $body }”
reactions-if-question-or-reply = คำถามหรือคำตอบล่าสุดมี “{ $body }”

## The event that ran it

reactions-event-review = รีวิว
reactions-event-checks = CI เสร็จ
reactions-event-comment = คอมเมนต์
reactions-event-review-request = คำขอรีวิว
reactions-event-question = คำถามจากเซสชัน
reactions-event-turn-ended = จบรอบ
reactions-event-stopped = เซสชันหยุด
reactions-event-schedule = ตามเวลา { $time }
reactions-event-manual = รันด้วยตนเอง
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = อนุมัติ
reactions-verdict-changes-requested = ขอให้แก้ไข
reactions-verdict-commented = คอมเมนต์
reactions-result-success = ผ่าน
reactions-result-failure = ไม่ผ่าน

## What came of a run

reactions-skipped-no-worktree = ข้ามไป เพราะไม่มี worktree
reactions-skipped-daily-limit = ข้ามไป เพราะครบจำนวนที่รันได้ต่อวันแล้ว
reactions-not-started = เริ่มไม่ได้
reactions-running = กำลังรัน
reactions-no-reply = ไม่มีข้อความคำตอบ
reactions-open-session = เปิดเซสชัน
reactions-session-ended = เซสชันสิ้นสุดแล้ว

## The records of the runs

reactions-history = ประวัติ
reactions-history-note = สิ่งที่ Reactions ทำในการรันแต่ละครั้ง
reactions-filter-automations = กรองด้วยชื่องานหรือเหตุการณ์
reactions-filter = กรองด้วยชื่อ Reaction หรือเหตุการณ์
reactions-runs = รัน { $count } ครั้ง
reactions-no-runs = ยังไม่มีการรัน
reactions-runs-shown = แสดง { $shown } จาก { $total }
reactions-runs-more = แสดงอีก { $count }
reactions-column-time = เวลา
reactions-column-automation = งานอัตโนมัติ
reactions-column-event = เหตุการณ์
reactions-column-result = ผลลัพธ์
reactions-sort-none = เรียง: ลำดับเริ่มต้น
reactions-sort-time = เรียง: เวลา
reactions-sort-automation = เรียง: งานอัตโนมัติ
reactions-sort-reaction = เรียง: Reaction
reactions-name-deleted = { $name } (ลบแล้ว)
reactions-history-not-loaded = โหลดประวัติไม่ได้
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = เหตุการณ์:{ " " }
reactions-post-skipped = ข้ามไป
reactions-post-done = เสร็จแล้ว
reactions-post-working = กำลังทำงาน…
reactions-post-no-reply = ไม่มีข้อความคำตอบ
