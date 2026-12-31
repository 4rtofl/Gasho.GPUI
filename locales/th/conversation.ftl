# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = เรียกเครื่องมือ { $count } ครั้ง
conversation-tool-input = อินพุต
conversation-tool-result = ผลลัพธ์ ({ $count } อักขระ)
conversation-tool-error = ข้อผิดพลาด ({ $count } อักขระ)
conversation-tool-result-label = ผลลัพธ์
conversation-tool-no-result = (ยังไม่มี)
conversation-tool-no-output = (ไม่มีเอาต์พุต)
conversation-tool-failed = ผิดพลาด
conversation-tools-failed = ผิดพลาด { $count } ครั้ง
conversation-subagent = เอเจนต์ย่อย
conversation-copy = คัดลอก
conversation-copied = คัดลอกแล้ว

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = เครื่องรันงาน “{ $server }” ออฟไลน์อยู่ จะโหลดส่วนที่เหลือเมื่อเชื่อมต่อแล้ว
conversation-not-loaded = โหลดบทสนทนาไม่ได้: { $error }
conversation-empty = ยังไม่มีข้อความ
conversation-loading-older = กำลังโหลดข้อความก่อนหน้า…

## Lines of the conversation

conversation-unreadable = แสดงบรรทัดนี้ไม่ได้
conversation-interrupted = หยุดกลางคัน
conversation-summarized = สรุปบทสนทนาแล้ว
conversation-link-disabled = ปิดลิงก์ไว้เพื่อความปลอดภัย

## What the person sent

conversation-sent = ข้อความที่คุณส่ง
conversation-image = รูปภาพ
conversation-pending-command = รอรัน (เมื่อทำงานเสร็จ)
conversation-pending-running = กำลังรัน…
conversation-pending-message = รอส่ง (เมื่อทำงานเสร็จ)
conversation-pending-step = รอส่ง (หลังขั้นตอนปัจจุบัน)

## Files and images

conversation-press-to-show = { $name } (คลิกเพื่อดู)
conversation-press-to-save = { $name } (คลิกเพื่อบันทึก)
conversation-press-to-enlarge = { $name } (คลิกเพื่อขยาย)
conversation-files-offline = เครื่องรันงานออฟไลน์อยู่ จึงบันทึกไฟล์ไม่ได้
conversation-media-offline = เครื่องรันงานออฟไลน์อยู่ จึงแสดงรูปภาพและวิดีโอไม่ได้
conversation-media-files-offline = เครื่องรันงานออฟไลน์อยู่ จึงแสดงรูปภาพและวิดีโอ และบันทึกไฟล์ไม่ได้
conversation-files-not-sent = ส่งไม่ได้: { $error }
conversation-no-reason = (ไม่ได้บันทึกสาเหตุไว้)
conversation-image-named = รูปภาพ: { $name }
conversation-image-unsupported = { $name }: แสดงรูปแบบนี้ไม่ได้ ({ $type })
conversation-image-missing = { $name }: แสดงไม่ได้ (ไฟล์อาจถูกลบหรือย้าย)
conversation-type-unknown = ไม่ทราบชนิด

## An image over the whole window

conversation-viewer-previous = ก่อนหน้า (←)
conversation-viewer-next = ถัดไป (→)
conversation-viewer-unsupported = แสดงรูปแบบนี้ไม่ได้ ({ $type })
conversation-viewer-missing = แสดงไม่ได้ (ไฟล์อาจถูกลบหรือย้าย)
conversation-viewer-unreadable = อ่านรูปภาพไม่ได้ ไฟล์อาจหายไป หรือเครื่องรันงานอาจไม่ได้เชื่อมต่อ
conversation-viewer-scale = ซูม
conversation-viewer-fit = พอดี
conversation-viewer-fit-tip = ปรับให้เห็นทั้งรูปภาพ
conversation-subtasks = งานที่มอบหมาย
conversation-subtask-open = เปิด
conversation-subtask-stop = หยุด
conversation-subtask-stopping = กำลังหยุด…
conversation-subtask-stop-tip = หยุดงานนี้กลางคัน บทสนทนายังอยู่และเปิดได้ภายหลัง
conversation-subtask-not-stopped = หยุดไม่ได้
conversation-subtask-full = เปิดเต็มหน้าจอ
conversation-subtasks-given = งานที่มอบหมาย: { $count }
conversation-subtask-working = กำลังทำงาน
conversation-subtask-done = เสร็จแล้ว
conversation-subtask-stopped = หยุดแล้ว
conversation-subtask-unfinished = ไม่เสร็จสมบูรณ์
conversation-subtask-not-started = เริ่มไม่ได้: { $error }
conversation-subtasks-used = เอเจนต์ที่ได้รับมอบหมายงาน
conversation-subtasks-more = อีก { $count } รายการ
