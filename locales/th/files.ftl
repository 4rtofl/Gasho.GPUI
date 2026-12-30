# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = ไฟล์
files-new = ไฟล์ใหม่
files-new-tip = สร้างไฟล์ใหม่ในโฟลเดอร์นี้
files-edit = แก้ไข
files-edit-tip = แก้ไขไฟล์นี้
files-edit-read-only = เขียนไฟล์นี้ไม่ได้ (อ่านอย่างเดียว)
files-stop-editing = ยกเลิก
files-save-tip = บันทึก (Ctrl+S, ⌘S)

## A new file

files-new-name = ชื่อไฟล์ใหม่ (สร้างในโฟลเดอร์นี้)
files-create = สร้าง
files-creating = กำลังสร้าง…
files-not-created = สร้างไฟล์ไม่ได้
files-name-missing = ป้อนชื่อไฟล์
files-name-spaces = ชื่อไฟล์ต้องไม่ขึ้นต้น หรือลงท้ายด้วยช่องว่าง
files-name-not-allowed = ใช้ชื่อนี้ไม่ได้
files-name-slash = ใช้ / ในชื่อไม่ได้ ถ้าจะสร้างไฟล์ในโฟลเดอร์อื่น ให้เปิดโฟลเดอร์นั้นก่อน
files-name-control = ชื่อไฟล์ต้องไม่มีการขึ้นบรรทัดใหม่ หรืออักขระควบคุม
files-name-long = ชื่อไฟล์ยาวเกินไป

## The files of a folder

files-empty-folder = โฟลเดอร์นี้ว่างเปล่า
files-truncated = แสดง { $count } รายการแรกตามชื่อ
files-read-at = โหลดเมื่อ { $time }
files-outside = นอกโฟลเดอร์
files-outside-tip = เปิดลิงก์ที่ชี้ไปนอกโฟลเดอร์ของเซสชันไม่ได้
files-broken-link = ลิงก์เสีย
files-cannot-open = เปิดไม่ได้
files-unsaved = ยังไม่บันทึก

## A file

files-changed = อัปเดต { $time }
files-lines = { $count } บรรทัด
files-crlf = ไฟล์นี้ขึ้นบรรทัดใหม่ด้วย CRLF และจะใช้ CRLF เมื่อบันทึกด้วย
files-read-only = อ่านอย่างเดียว
files-unsaved-changes = มีการเปลี่ยนแปลงที่ยังไม่บันทึก
files-saved = บันทึกแล้ว ({ $time })
files-view = ตัวอย่าง
files-source = ข้อความ
files-wrap = ตัดบรรทัด
files-wrap-tip = ตัดบรรทัดที่ยาว
files-too-large = ไฟล์นี้ใหญ่เกินกว่าจะแสดงได้ ({ $size }) แสดงข้อความได้ไม่เกิน 1 MB และรูปภาพไม่เกิน 5 MB
files-not-text = ไม่แสดง เพราะไม่ใช่ไฟล์ข้อความ (เป็นไบนารี หรือไม่ได้เข้ารหัสแบบ UTF-8)
files-empty-file = ไฟล์นี้ว่างเปล่า
files-encoding-auto = อัตโนมัติ
files-view-only = ดูอย่างเดียว
files-view-only-tip = แก้ไขและบันทึกได้เฉพาะไฟล์ที่อ่านเป็น UTF-8 ได้ถูกต้อง
files-crlf-view-only = ไฟล์นี้ขึ้นบรรทัดใหม่แบบ CRLF
files-loading = กำลังโหลด…
files-line-too-long = มีบรรทัดที่ยาวเกินไป จึงไม่แสดงข้อความ หากรหัสอักขระไม่ถูกต้อง ให้เลือกใหม่ในช่องด้านบน
files-not-text-in-encoding = อ่านไฟล์เป็นข้อความไม่ได้ จึงไม่แสดง ลองเลือกรหัสอักขระอื่นในช่องด้านบน

## Saving a file

files-not-saved = บันทึกไฟล์ไม่ได้
files-conflict = ไฟล์นี้เปลี่ยนไป หลังจากคุณเริ่มแก้ไข (Claude อาจเป็นผู้แก้) ถ้าเขียนทับ การเปลี่ยนแปลงนั้นจะหายไป
files-conflict-refused = ไม่ได้บันทึกไฟล์ เพราะไฟล์เปลี่ยนไป หลังจากคุณเริ่มแก้ไข (Claude อาจเป็นผู้แก้) ถ้าเขียนทับ การเปลี่ยนแปลงนั้นจะหายไป
files-overwrite = เขียนทับ
files-discard-and-reload = ทิ้งการแก้ไขแล้วโหลดใหม่
files-discard-and-reload-question = ทิ้งสิ่งที่แก้ไข แล้วโหลดไฟล์ปัจจุบันใหม่ไหม
files-discard-question = ทิ้งการเปลี่ยนแปลงที่ยังไม่บันทึก แล้วเลิกแก้ไขไหม
files-leave-title = ออกจากเว็บไซต์ไหม
files-leave-detail = การเปลี่ยนแปลงที่คุณทำไว้ อาจไม่ถูกบันทึก
files-leave = ออก
files-view-not-kept = บันทึกวิธีแสดงไฟล์ไม่ได้ { $error }

## A picture

files-image-loading = กำลังโหลดรูปภาพ…
files-image-format = แสดงรูปภาพรูปแบบนี้ไม่ได้ ({ $type })
files-image-unreadable = อ่านข้อมูลของรูปภาพไม่ได้
files-image-not-decoded = ถอดรหัสรูปภาพไม่ได้ { $error }
files-image-not-read = ไม่แสดง เพราะอ่านเป็นรูปภาพไม่ได้
files-image-too-large = รูปภาพนี้ใหญ่เกินกว่าจะแสดงได้ ({ $size }) แสดงได้ไม่เกิน 5 MB
files-image-previous = รูปภาพก่อนหน้า (←)
files-image-next = รูปภาพถัดไป (→)
files-image-scale = ซูม
files-image-fit = พอดี
files-image-fit-tip = กลับไปที่ขนาดที่เห็นทั้งรูปภาพ

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = กลับไปที่เซสชัน
files-panel-width-not-kept = บันทึกความกว้างของแผงไม่ได้ { $error }
files-session-not-found = ไม่พบเซสชันนี้ อาจสิ้นสุดไปแล้ว หรือ gasho-daemon ใน { $name } ไม่ได้เชื่อมต่อ
files-session-not-found-unnamed = ไม่พบเซสชันนี้ อาจสิ้นสุดไปแล้ว หรือ gasho-daemon ในเครื่องรันงานนี้ไม่ได้เชื่อมต่อ

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = เทอร์มินัล
files-terminal-end = ปิดเชลล์
files-terminal-opening = กำลังเปิด…
files-terminal-reopen = เปิดอีกครั้ง
files-terminal-reconnecting = กำลังเชื่อมต่อกับเซิร์ฟเวอร์ Gasho อีกครั้ง…
files-terminal-exited = เชลล์จบการทำงานแล้ว
files-terminal-exited-code = เชลล์จบการทำงานแล้ว (รหัสออก { $code })
files-terminal-exited-error = เทอร์มินัลจบการทำงานแล้ว: { $error }
files-terminal-not-opened = เปิดเทอร์มินัลไม่ได้
files-terminal-hub-old = gasho-hub นี้ไม่รองรับเทอร์มินัล โปรดอัปเดต gasho-hub
files-terminal-not-permitted = { $plugin } ไม่มีสิทธิ์เปิดเทอร์มินัล (permissions ใน gasho-plugin.json)
files-terminal-server-unknown = ไม่รู้จักเครื่องรันงานนี้
files-terminal-daemon-old = gasho-daemon ในเครื่องรันงานนี้เก่าเกินไป จึงเปิดเทอร์มินัลไม่ได้ โปรดอัปเดต gasho-daemon
files-terminal-no-session = ไม่มีเซสชันนี้ในเครื่องรันงาน
