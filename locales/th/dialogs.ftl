# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = อัปเดต gasho-daemon ใน { $name } เป็น 0.9.0 ขึ้นไป จึงจะใช้ได้
dialogs-working-server = เครื่องรันงาน
dialogs-sessions = { $count } เซสชัน
dialogs-rename-run = เปลี่ยนชื่อ
dialogs-renaming = กำลังเปลี่ยนชื่อ…
dialogs-not-renamed = เปลี่ยนชื่อไม่ได้
dialogs-not-deleted = ลบไม่ได้
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = ไม่พบเซสชัน

## Registering repositories

dialogs-repos-title = เพิ่มหรือนำรีโพออก
dialogs-repos-note = worktree ของรีโพที่เพิ่มไว้ จะแสดงในแถบข้าง แม้ไม่มีบทสนทนาใน Gasho ก็ตาม เครื่องรันงานแต่ละเครื่อง มีรายการรีโพของตัวเอง
dialogs-repos-no-server = ไม่มีเครื่องรันงาน
dialogs-repos-old = gasho-daemon ในเครื่องรันงานนี้เก่าเกินไป จึงเพิ่มรีโพไม่ได้ โปรดอัปเดต gasho-daemon
dialogs-repos-offline = รีโพที่เพิ่มไว้จะแสดงที่นี่ เมื่อเชื่อมต่อแล้ว
dialogs-repos-none = ยังไม่ได้เพิ่มรีโพ
dialogs-repos-worktrees = { $count } worktree
dialogs-repos-unregister = นำออก
dialogs-repos-unregistering = กำลังนำออก…
dialogs-repos-not-unregistered = นำออกไม่ได้
dialogs-repos-offered = รีโพที่เพิ่มได้
dialogs-repos-search = กรองด้วยชื่อหรือพาธของรีโพ
dialogs-repos-no-match = ไม่มีรีโพที่ตรงกัน
dialogs-repos-offers-old = gasho-daemon ในเครื่องรันงานนี้เก่าเกินไป จึงแนะนำรีโพไม่ได้ อัปเดต gasho-daemon แล้วจะเห็นรายการแนะนำ
dialogs-repos-none-trusted = ไม่มีรีโพ Git ในโฟลเดอร์ที่ Claude Code เชื่อถือ
dialogs-repos-all-registered = เพิ่มรีโพในโฟลเดอร์ที่ Claude Code เชื่อถือ ครบทุกรายการแล้ว
dialogs-repos-other-folder = เพิ่มโฟลเดอร์ที่ไม่มีในรายการ (ถ้าเป็น worktree หรือโฟลเดอร์ที่รวม worktree ไว้ จะเพิ่มรีโพของ worktree นั้น)
dialogs-repos-register = เพิ่ม
dialogs-repos-not-absolute = ป้อนพาธแบบเต็มของโฟลเดอร์
dialogs-repos-registered = เพิ่มแล้ว: { $path }
dialogs-repos-not-registered = เพิ่มไม่ได้

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = นำรีโพนี้ออกไหม
dialogs-repo-unregister-does = นำ { $name } ออกจากรีโพที่เพิ่มไว้ใน { $server } โดยไม่ลบโฟลเดอร์และไฟล์
dialogs-repo-unregister-staying = { $count } worktree ที่มีเซสชัน ({ $sessions }) จะยังอยู่ในรายการ
dialogs-repo-unregister-leaving = { $count } worktree ที่ไม่มีเซสชัน จะหายไปจากรายการ
dialogs-repo-unregister-run = นำออก
dialogs-repo-unregister-running = กำลังนำออก…
dialogs-repo-unregister-failed = นำรีโพออกไม่ได้

## Naming a worktree, and several at once

dialogs-worktree-name-note = แถบข้างจะแสดงชื่อนี้แทนชื่อแบรนช์ ในทุกอุปกรณ์ ล้างชื่อเพื่อกลับไปใช้ชื่อแบรนช์
dialogs-worktree-name-clear = ล้างชื่อ
dialogs-worktree-names-title = เปลี่ยนชื่อ { $count } worktree
dialogs-worktree-names-note = แทนที่ข้อความที่ค้นหาทุกตำแหน่ง ในชื่อปัจจุบัน (ถ้าไม่มีชื่อ จะใช้ชื่อแบรนช์)
dialogs-worktree-names-search = ค้นหา
dialogs-worktree-names-replace = แทนที่ด้วย
dialogs-worktree-names-cleared = { $branch } (ล้างชื่อ)
dialogs-worktree-names-unchanged = ไม่เปลี่ยน
dialogs-worktree-names-run = เปลี่ยนชื่อ { $count } รายการ

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = ลบ worktree นี้ไหม
dialogs-worktree-remove-does = ลบโฟลเดอร์ของ worktree (git worktree remove)
dialogs-worktree-remove-ends = สิ้นสุด { $count } เซสชันที่อยู่ข้างใน และลบโฟลเดอร์ของ worktree (git worktree remove)
dialogs-worktree-remove-ends-claude = ปิด Claude Code ใน { $count } เซสชันที่อยู่ข้างใน และลบโฟลเดอร์ของ worktree (git worktree remove)
dialogs-worktree-remove-stops = { " " }เซสชันที่กำลังทำงานจะหยุดกลางคัน
dialogs-worktree-remove-kept = บทสนทนาจะยังอยู่ใน { $server }
dialogs-worktree-remove-branch = ลบแบรนช์ { $branch } ในเครื่องด้วย
dialogs-worktree-remove-forced = ทิ้งการเปลี่ยนแปลงและลบ
dialogs-worktree-no-branch = (ไม่มี)
dialogs-changes-uncommitted = การเปลี่ยนแปลงที่ยังไม่ได้คอมมิต { $count } รายการ
dialogs-changes-unpushed = คอมมิตที่ยังไม่ได้ push { $count } รายการ
dialogs-worktree-kept = ไม่ได้ลบ เพราะมี{ $changes } ถ้าลบ สิ่งเหล่านี้จะหายไป
dialogs-worktree-removing = กำลังลบอยู่
dialogs-worktree-server-gone = เครื่องรันงานไม่อยู่ในรายการแล้ว
dialogs-bulk-remove-title = ลบ { $count } worktree ไหม
dialogs-bulk-remove-kept = บทสนทนาจะยังอยู่ ในเครื่องรันงานแต่ละเครื่อง
dialogs-bulk-remove-left-out = worktree ที่จะไม่ลบ
dialogs-bulk-remove-branches = ลบแบรนช์ในเครื่องของแต่ละรายการด้วย
dialogs-bulk-remove-has = มี{ $changes }
dialogs-bulk-remove-with-changes = ไม่ได้ลบ { $count } worktree เพราะมีการเปลี่ยนแปลงที่ยังไม่ได้คอมมิต หรือคอมมิตที่ยังไม่ได้ push ถ้าลบ สิ่งเหล่านี้จะหายไป
dialogs-bulk-remove-done = ลบแล้ว
dialogs-bulk-remove-run = ลบ { $count } worktree
dialogs-bulk-remove-running = กำลังลบ… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = ย้ายบทสนทนาของ worktree นี้มาที่ Gasho ไหม
dialogs-end-outside-note = ปิด Claude Code ในบทสนทนาต่อไปนี้ ที่เปิดอยู่นอก Gasho (ใน Orca หรือเทอร์มินัล)
dialogs-end-outside-working = ปิด Claude Code ในบทสนทนาต่อไปนี้ ที่เปิดอยู่นอก Gasho (ใน Orca หรือเทอร์มินัล) บทสนทนาที่กำลังทำงานจะหยุดกลางคัน
dialogs-end-outside-kept = บทสนทนาจะยังอยู่ใน { $server } เปิดบทสนทนาที่จะทำต่อใน Gasho อีกครั้งได้ จากบทสนทนาที่ผ่านมาทางซ้ายของแท็บ
dialogs-end-outside-run = ปิด Claude Code
dialogs-end-outside-running = กำลังปิด…
dialogs-end-outside-failed = ปิด Claude Code ไม่ได้
dialogs-end-outside-changed = บทสนทนา หรือสถานะการทำงานเปลี่ยนไปแล้ว ตรวจสอบรายการ แล้วกด “ปิด Claude Code” อีกครั้ง
dialogs-end-outside-none-left = ไม่มีเซสชันนอก Gasho ให้ปิดแล้ว
dialogs-end-outside-no-server = ไม่พบเครื่องรันงาน
dialogs-end-outside-offline = เครื่องรันงานออฟไลน์อยู่
dialogs-end-outside-old = เครื่องรันงานนี้ปิดเซสชันนอก Gasho ไม่ได้

## Forking a session

dialogs-fork-title = ฟอร์ก
dialogs-fork-note = เริ่มเซสชันใหม่ในโฟลเดอร์เดิม โดยนำบทสนทนาจนถึงตอนนี้ไปด้วย เซสชันเดิมยังใช้ต่อได้ตามปกติ
dialogs-fork-name = ชื่อเซสชันใหม่ (แสดงในแอปทางการด้วย)
dialogs-fork-name-codex = ชื่อเซสชันใหม่ (แสดงใน Codex ด้วย)
dialogs-fork-name-of = { $name } (ฟอร์ก)
dialogs-fork-name-empty = ป้อนชื่อ
dialogs-fork-name-long = ชื่อยาวได้ไม่เกิน 60 อักขระ
dialogs-fork-name-control = ชื่อต้องไม่มีการขึ้นบรรทัดใหม่ หรืออักขระควบคุม
dialogs-fork-account-own = { $name } (เหมือนเซสชันเดิม)
dialogs-fork-run = ฟอร์ก
dialogs-fork-running = กำลังเริ่ม…
dialogs-fork-failed = ฟอร์กเซสชันไม่ได้
dialogs-fork-opened = เปิดเซสชันที่ฟอร์กแล้ว

## Renaming a session

dialogs-session-rename-claude = เปลี่ยนชื่อใน Gasho และแอปทางการ และแจ้ง Claude Code ด้วย /rename (ถ้ากำลังทำงาน จะแจ้งเมื่อทำงานเสร็จ)
dialogs-session-rename-codex = เปลี่ยนชื่อใน Gasho และ Codex
dialogs-session-rename-antigravity = เปลี่ยนชื่อใน Gasho ชื่อบทสนทนาใน Antigravity จะคงเดิม
dialogs-session-rename-qwen = เปลี่ยนชื่อใน Gasho ชื่อบทสนทนาใน Qwen Code จะคงเดิม
dialogs-session-renamed = เปลี่ยนชื่อแล้ว
dialogs-session-not-renamed = เปลี่ยนชื่อไม่ได้

## Deleting a session

dialogs-session-remove-title = ลบเซสชันนี้ไหม
dialogs-session-remove-does = นำ “{ $name }” ออกจากรายการของ Gasho
dialogs-session-remove-does-claude = ปิด Claude Code ใน “{ $name }” และนำออกจากรายการของ Gasho
dialogs-session-remove-stops = { " " }งานจะหยุดกลางคัน
dialogs-session-remove-unsent = { " " }{ $count } ข้อความที่รอส่งจะไม่ถูกส่ง
dialogs-session-remove-kept = บทสนทนาจะยังอยู่ใน { $server } เปิดอีกครั้งได้ จากบทสนทนาที่ผ่านมาทางซ้ายของแท็บ
dialogs-session-remove-kept-terminal = บทสนทนาจะยังอยู่ใน { $server } เปิดอีกครั้งได้ด้วย { $command } ในเทอร์มินัล
dialogs-session-remove-kept-codex = บทสนทนาจะยังอยู่ใน Codex เปิดได้ด้วย codex resume ใน { $server }
dialogs-session-remove-kept-agent = บทสนทนาจะยังอยู่ใน { $agent } ของ { $server } เปิดอีกครั้งได้ จากบทสนทนาที่ผ่านมาทางซ้ายของแท็บ (ไม่มีรูปภาพที่ส่งไว้)

## The menus a right click opens

dialogs-menu-rename = เปลี่ยนชื่อ…
dialogs-menu-delete = ลบ…
dialogs-menu-unregister = นำออก…
dialogs-menu-unregister-named = นำ { $name } ออก…
dialogs-menu-worktrees = เลือกไว้ { $count } worktree
dialogs-menu-worktrees-kept = ลบ worktree ที่เลือกไว้ไม่ได้เลย
dialogs-menu-fork = ฟอร์ก…
dialogs-menu-pin = ปักหมุดแท็บ
dialogs-menu-unpin = เลิกปักหมุดแท็บ
dialogs-menu-account-add = เพิ่มใน { $server }
dialogs-menu-account-add-old = อัปเดต gasho-daemon เพื่อใช้งาน
dialogs-menu-account-default = ตั้งเป็นค่าเริ่มต้นของ { $provider }
dialogs-menu-account-cvp = เปิดใช้ CVP
dialogs-menu-account-cvp-note = แสดง “CVP” ข้างชื่อโมเดลของเซสชัน Opus, Sonnet และ Mythos
dialogs-menu-account-remove = นำออก…
dialogs-menu-account-logout = ออกจากระบบ…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = ยืนยัน
dialogs-plugin-button-yes = ดำเนินการต่อ
