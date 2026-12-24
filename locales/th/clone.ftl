# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = เริ่มเซสชันใหม่
clone-launch-note = เริ่มเซสชันในเครื่องรันงาน แล้วพิมพ์จาก Gasho ได้
clone-launch-note-claude = เริ่ม { $command } ในเครื่องรันงาน พิมพ์จาก Gasho ได้ และใช้จากแอปทางการได้ด้วย
clone-launch-no-server = ไม่มีเครื่องรันงานที่เริ่มเซสชันได้ ต้องมีเครื่องที่เชื่อมต่ออยู่ และเปิดเทอร์มินัลให้เซสชันได้ (ดูบรรทัดเกี่ยวกับเทอร์มินัลใน gasho-daemon doctor)
clone-launch-server = เครื่องรันงาน
clone-launch-name = ชื่อ (ไม่บังคับ)
clone-launch-name-claude = ชื่อ (ไม่บังคับ แสดงในแอปทางการ)
clone-launch-name-by-codex = ถ้าเว้นว่าง Codex จะตั้งให้
clone-launch-name-by-message = ถ้าเว้นว่าง จะใช้ข้อความแรก
clone-launch-name-example = ตัวอย่าง: สำรวจ Bobert
clone-launch-agent = เอเจนต์
clone-launch-account-default = { $name } (ค่าเริ่มต้น)
clone-launch-other-folder = ป้อนโฟลเดอร์อื่น…
clone-launch-folder-example = /home/rg/repos/… (พาธแบบเต็ม)
clone-launch-folders-note = รายการนี้มีโฟลเดอร์ที่ Claude Code เชื่อถือ และโฟลเดอร์แม่ของโฟลเดอร์เหล่านั้น ถ้า Claude Code ยังไม่เชื่อถือโฟลเดอร์ที่เลือก จะถามก่อนเริ่มเซสชันว่าจะเชื่อถือไหม
clone-launch-folders-note-old = รายการนี้มีโฟลเดอร์ที่ Claude Code เชื่อถืออยู่แล้ว ถ้าจะใช้โฟลเดอร์อื่น ให้เริ่ม claude ในเทอร์มินัลที่โฟลเดอร์นั้นหนึ่งครั้ง แล้วเลือกเชื่อถือ
clone-launch-start = เริ่ม
clone-launch-starting = กำลังเริ่ม… (ไม่เกิน 30 วินาที)
clone-launch-started = เริ่มเซสชันแล้ว
clone-launch-open = เปิดเซสชัน

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = อัปเดต gasho-daemon ใน { $server } เป็น 0.10.0 ขึ้นไป จึงจะสร้างโฟลเดอร์และโคลนได้
clone-launch-new-folder = โฟลเดอร์ใหม่
clone-launch-from-github = โคลนจาก GitHub
clone-launch-new-folder-name = ชื่อโฟลเดอร์ที่จะสร้าง ในโฟลเดอร์ที่เลือก
clone-launch-make = สร้าง
clone-launch-making = กำลังสร้าง…
clone-launch-made = สร้างและเลือกโฟลเดอร์แล้ว
clone-launch-not-made = สร้างโฟลเดอร์ไม่ได้
clone-launch-repo = รีโพ (owner/name หรือ URL ของ GitHub)
clone-launch-repo-example = ตัวอย่าง: owner/repo
clone-launch-clone-name = ชื่อโฟลเดอร์ (ไม่บังคับ ถ้าเว้นว่าง จะใช้ชื่อรีโพ)
clone-launch-clone-name-empty = ป้อนชื่อโฟลเดอร์สำหรับโคลน
clone-launch-clone-note = รัน { $command } ด้วย GitHub CLI ใน { $server } โดย gh ต้องเข้าสู่ระบบไว้แล้ว รีโพขนาดใหญ่ใช้เวลาหลายนาที
clone-launch-clone = โคลน
clone-launch-cloning = กำลังโคลน…
clone-launch-cloned = โคลน { $repo } แล้ว
clone-launch-pick-made = ใช้โฟลเดอร์นี้

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code ยังไม่เชื่อถือโฟลเดอร์นี้
clone-trust-note = ถ้าเชื่อถือโฟลเดอร์นี้ Claude Code จะอ่านและเขียนไฟล์ในโฟลเดอร์ และรันคำสั่งได้ รวมถึงใช้การตั้งค่าในโฟลเดอร์ด้วย (เช่น สิทธิ์และ hooks ใน .claude/settings.json) ให้เชื่อถือเฉพาะสิ่งที่คุณสร้างเอง และรีโพที่คุณรู้จักดี Claude Code จะจำตัวเลือกนี้ไว้ และไม่ถามอีก
clone-trust-warnings = คำเตือนจาก Claude Code
clone-trust-mcp = ถ้ามีเซิร์ฟเวอร์ MCP ใน .mcp.json ของโฟลเดอร์นี้ Gasho จะไม่เปิดใช้ (เริ่มเซสชัน โดยปิดเซิร์ฟเวอร์เหล่านั้นไว้)
clone-trust-start = เชื่อถือและเริ่ม

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = ป้อนชื่อโฟลเดอร์
clone-folder-name-spaces = ชื่อโฟลเดอร์ต้องไม่ขึ้นต้น หรือลงท้ายด้วยช่องว่าง
clone-folder-name-reserved = ใช้ชื่อนี้ไม่ได้
clone-folder-name-slash = ใช้ / ในชื่อโฟลเดอร์ไม่ได้
clone-folder-name-control = ชื่อโฟลเดอร์ต้องไม่มีการขึ้นบรรทัดใหม่ หรืออักขระควบคุม
clone-folder-name-dash = ชื่อขึ้นต้นด้วย “-” ไม่ได้
clone-folder-name-long = ชื่อโฟลเดอร์ยาวเกินไป
clone-repo-empty = ป้อนรีโพที่จะโคลน
clone-repo-long = ชื่อหรือ URL ของรีโพยาวเกินไป
clone-repo-form = ป้อนรีโพเป็น “owner/name” หรือ URL ของรีโพใน GitHub
clone-parent-empty = ป้อนโฟลเดอร์ปลายทางของการโคลน
clone-parent-not-absolute = ป้อนพาธแบบเต็มของโฟลเดอร์ปลายทาง

## The clone dialog: its box, and the steps under its list

clone-search-repo = รีโพที่จะโคลน (owner/name หรือ URL)
clone-search-place = ค้นหาโฟลเดอร์ หรือพิมพ์พาธที่ขึ้นต้นด้วย /
clone-search-name = ชื่อโฟลเดอร์
clone-step-repo = รีโพ
clone-step-place = ตำแหน่ง
clone-step-name = ชื่อ
clone-step-clone = โคลน
clone-status-cloning = กำลังโคลน
clone-status-registering = กำลังเพิ่มลงในแถบข้าง
clone-status-done = เสร็จแล้ว
clone-status-not-registered = เพิ่มไม่ได้

## Its list where no working server can clone

clone-no-server = ไม่มีเครื่องรันงานที่โคลนได้
clone-no-server-note = ต้องมีเครื่องรันงานที่เชื่อมต่ออยู่ และมี gasho-daemon 0.10.0 ขึ้นไป
clone-servers = เครื่องรันงาน
clone-server-old = gasho-daemon เก่ากว่า 0.10.0

## Its list of the repositories

clone-repos-mine = รีโพของคุณใน GitHub
clone-repos-loading = กำลังโหลด
clone-repos-matching = รีโพที่ตรงกัน
clone-repos-no-match = ไม่มีรีโพที่ตรงกัน พิมพ์ owner/name หรือ URL เพื่อโคลนตามนั้นได้เลย
clone-repos-failed = โหลดรายการรีโพของคุณไม่ได้
clone-repos-failed-hint = พิมพ์ owner/name หรือ URL เพื่อโคลนตามนั้นได้เลย
clone-repo-typed = โคลนตามที่พิมพ์ไว้

## Its list of the folders to clone into

clone-place-typed = โฟลเดอร์ที่พิมพ์
clone-place-repos = มีรีโพที่คุณเพิ่มไว้ { $count } รายการ
clone-place-holder = มีโฟลเดอร์ที่เชื่อถือ { $count } โฟลเดอร์
clone-place-trusted = Claude Code เชื่อถือแล้ว
clone-place-no-match = ไม่มีโฟลเดอร์ที่ตรงกัน พิมพ์พาธที่ขึ้นต้นด้วย / เพื่อโคลนไปที่โฟลเดอร์นั้น
clone-place-server-offline = ออฟไลน์อยู่ จึงโคลนตอนนี้ไม่ได้
clone-place-server-old = โคลนตอนนี้ไม่ได้: gasho-daemon เก่ากว่า 0.10.0

## Its folder's name

clone-name-at = โคลนไปที่
clone-name-does = โคลน { $repo } ไปที่ { $server }
clone-name-taken = มีโฟลเดอร์นี้อยู่แล้ว ให้ใช้ชื่ออื่น
clone-name-server-offline = ตอนนี้โคลนใน { $server } ไม่ได้ เพราะออฟไลน์อยู่ ให้เลือกตำแหน่งอื่น
clone-name-server-old = ตอนนี้โคลนใน { $server } ไม่ได้ เพราะ gasho-daemon เก่ากว่า 0.10.0 ให้เลือกตำแหน่งอื่น

## The clone as it goes, and how it ended

clone-stage-register = เพิ่มลงในแถบข้าง
clone-stage-wait = รีโพขนาดใหญ่อาจใช้เวลาถึง 10 นาที ปิดหน้านี้ไม่ได้จนกว่าจะเสร็จ
clone-done-start = เริ่มเซสชันที่นี่
clone-failed = โคลนไม่ได้
clone-failed-unknown = โคลนไม่ได้
clone-failed-again = เลือกรีโพอื่น
clone-not-registered = โคลนแล้ว แต่เพิ่มไม่ได้
clone-not-registered-unknown = ไม่ทราบสาเหตุ
clone-not-registered-again = ลองเพิ่มอีกครั้ง

## The clone whose end is not known: the connection was lost

clone-lost-cloning = อาจยังไม่ได้โคลน
clone-lost-cloning-hub = การเชื่อมต่อกับเซิร์ฟเวอร์ Gasho ขาดหายระหว่างโคลน เครื่องรันงานอาจยังโคลนอยู่
clone-lost-cloning-server = เครื่องรันงานขาดการเชื่อมต่อกับเซิร์ฟเวอร์ Gasho ระหว่างโคลน เครื่องรันงานอาจยังโคลนอยู่
clone-lost-cloning-hint = เมื่อโคลนเสร็จ จะมีโฟลเดอร์นี้ { $register }
clone-lost-cloning-server-hint = เมื่อโคลนเสร็จ จะมีโฟลเดอร์นี้ รอให้เครื่องรันงานเชื่อมต่ออีกครั้งก่อน { $register }
clone-lost-registering = โคลนแล้ว แต่อาจยังไม่ได้เพิ่ม
clone-lost-registering-hub = การเชื่อมต่อกับเซิร์ฟเวอร์ Gasho ขาดหายระหว่างเพิ่มรีโพ
clone-lost-registering-server = เครื่องรันงานขาดการเชื่อมต่อกับเซิร์ฟเวอร์ Gasho ระหว่างเพิ่มรีโพ
clone-lost-registering-hint = ถ้าไม่มีในรายการของแถบข้าง { $register }
clone-lost-registering-server-hint = ถ้ายังไม่มีในรายการของแถบข้าง หลังจากเครื่องรันงานเชื่อมต่ออีกครั้ง { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = สร้างโฟลเดอร์แล้ว: { $path }
clone-left-folder-not-made = สร้างโฟลเดอร์ไม่ได้: { $why }
clone-left-cloned = โคลนแล้ว: { $path }
clone-left-not-cloned = โคลนไม่ได้: { $why }
clone-left-needs-trust = Claude Code ถามว่าจะเชื่อถือโฟลเดอร์นี้ไหม ให้เริ่มเซสชันอีกครั้งเพื่อตอบ

## The panel that adds a repository, beside the worktrees' title

clone-add = เพิ่มรีโพ
clone-add-search = ค้นหา หรือพิมพ์พาธที่ขึ้นต้นด้วย /
clone-add-from-github = โคลนจาก GitHub…
clone-add-offered = รีโพที่เพิ่มได้
clone-add-typed = โฟลเดอร์ที่พิมพ์
clone-add-unreadable = รีโพที่อ่านไม่ได้
clone-add-unregister = นำออก
clone-add-done = เพิ่มแล้ว
clone-add-start = เริ่มเซสชัน
clone-add-registered = เพิ่มไว้แล้ว
clone-add-failed = เพิ่มไม่ได้
clone-add-refused = เพิ่ม { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = ไม่มีเครื่องรันงาน
clone-add-none-connected = ไม่มีเครื่องรันงานที่เชื่อมต่ออยู่
clone-add-server-offline = { $server } ออฟไลน์อยู่ เพิ่มรีโพได้เมื่อเชื่อมต่อแล้ว
clone-add-server-old = gasho-daemon ใน { $server } เก่าเกินไป จึงเพิ่มรีโพไม่ได้ โปรดอัปเดต gasho-daemon
clone-add-offers-old = gasho-daemon ใน { $server } เก่าเกินไป จึงแนะนำรีโพไม่ได้ อัปเดต gasho-daemon แล้วจะเห็นรายการแนะนำ
clone-add-no-match =
    ไม่มีรีโพที่ตรงกัน
    พิมพ์พาธที่ขึ้นต้นด้วย / เพื่อเพิ่มโฟลเดอร์ที่ไม่มีในรายการ
clone-add-none-trusted =
    ไม่มีรีโพ Git ในโฟลเดอร์ที่ Claude Code เชื่อถือ
    พิมพ์พาธที่ขึ้นต้นด้วย / เพื่อเพิ่มโฟลเดอร์อื่น
clone-add-all-registered =
    เพิ่มรีโพที่พบครบทุกรายการแล้ว
    พิมพ์พาธที่ขึ้นต้นด้วย / เพื่อเพิ่มโฟลเดอร์อื่น

## The sidebar's list while it is empty

clone-add-none-yet = ยังไม่มีรีโพ
clone-add-none-shown = ไม่มีรีโพที่จะแสดง
