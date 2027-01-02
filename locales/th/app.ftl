# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } ทำงานเสร็จแล้ว
app-notification-error = { $session } หยุดเพราะเกิดข้อผิดพลาด
app-notification-question = { $session } มีคำถามถึงคุณ
app-notification-plan = { $session } รอให้คุณอนุมัติแผน
app-notification-permission = { $session } รอให้คุณอนุญาต
app-notification-idle = { $session } พร้อมรับคำสั่ง
app-notice-done = ตอบเสร็จแล้ว
app-notice-permission = รอคุณตอบ
app-notice-idle = พร้อมรับคำสั่ง
app-notice-error = หยุดเพราะเกิดข้อผิดพลาด
app-notification-open = เปิด

## Before the connection (src/ui/auth.rs)

app-connecting = กำลังเชื่อมต่อกับเซิร์ฟเวอร์ Gasho…
app-connect-failed = เชื่อมต่อกับเซิร์ฟเวอร์ Gasho ไม่ได้
app-connect-failed-note = กำลังลองใหม่โดยอัตโนมัติ ถ้าเปลี่ยน URL แล้ว ให้กด “เชื่อมต่อใหม่”
app-server-url = URL ของเซิร์ฟเวอร์
app-reconnect = เชื่อมต่อใหม่
app-register-again = ลงทะเบียนใหม่
app-register-title = ลงทะเบียนอุปกรณ์นี้
app-register-note = หากต้องการใช้ Gasho ให้ลงทะเบียนอุปกรณ์นี้ ด้วยรหัสลงทะเบียน
app-registration-code = รหัสลงทะเบียน
app-device-name = ชื่ออุปกรณ์นี้
app-code-how = ขอรหัสลงทะเบียนได้ ด้วยวิธีใดวิธีหนึ่งต่อไปนี้ รหัสใช้ได้ครั้งเดียว ภายใน 10 นาที
app-code-by-command = รัน { $command } ในเซิร์ฟเวอร์ Gasho
app-code-by-device = เปิดหน้าอุปกรณ์ของ Gasho ในอุปกรณ์ที่ลงทะเบียนแล้ว
app-connects-to = เซิร์ฟเวอร์: { $url }
app-change-server = เปลี่ยน

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = เซิร์ฟเวอร์ Gasho (gasho-hub) เก่ากว่าแอปนี้ บางส่วนจึงอาจทำงานไม่ถูกต้อง อัปเดตเซิร์ฟเวอร์ Gasho ได้ในหน้าอุปกรณ์
app-outdated = แอป GPUI (gasho-gpui) เก่ากว่าเซิร์ฟเวอร์ Gasho บางส่วนจึงอาจทำงานไม่ถูกต้อง โปรดอัปเดตแอป GPUI
app-open-devices = เปิดหน้าอุปกรณ์
app-open-releases = เปิดหน้ารีลีสของแอป GPUI
app-list-unread-newer = อ่านรายการใหม่จากเซิร์ฟเวอร์ Gasho (gasho-hub) ไม่ได้ รายการที่แสดงอยู่คือรายการก่อนหน้า บางส่วนจึงไม่เป็นปัจจุบัน
app-list-unread-first = อ่านรายการจากเซิร์ฟเวอร์ Gasho (gasho-hub) ไม่ได้ จึงแสดงเครื่องรันงานและเซสชันไม่ได้
app-list-unread-update = { $told } โปรดอัปเดตแอป GPUI และเซิร์ฟเวอร์ Gasho เป็นเวอร์ชันล่าสุด
app-list-unread = อ่านรายการไม่ได้

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = มีเวอร์ชัน { $version } แล้ว ให้อัปเดตด้วยวิธีเดียวกับตอนที่ติดตั้ง
app-update-by-package = มีเวอร์ชัน { $version } แล้ว อัปเดตได้ด้วยคำสั่งนี้
app-update-move-app = มีเวอร์ชัน { $version } แล้ว ถ้าต้องการอัปเดตจากที่นี่ ให้ย้าย { $app }.app ไปยังโฟลเดอร์แอปพลิเคชัน แล้วเปิดอีกครั้ง
app-update-downloading = กำลังดาวน์โหลดเวอร์ชัน { $version } ({ $percent }%)
app-update-checking = กำลังตรวจสอบเวอร์ชัน { $version }…
app-update-ready = เวอร์ชัน { $version } พร้อมแล้ว ถ้าเปิดแอปอีกครั้ง ข้อความที่ยังไม่ได้ส่งจะหายไป
app-update-ready-unsaved = เวอร์ชัน { $version } พร้อมแล้ว ถ้าเปิดแอปอีกครั้ง ข้อความที่ยังไม่ได้ส่ง และการแก้ไขไฟล์ที่ยังไม่ได้บันทึก จะหายไป
app-update-leave = เปิดอีกครั้ง
app-update-leaving = กำลังเปิดอีกครั้งด้วยเวอร์ชัน { $version }…
app-update-failed = อัปเดตเป็นเวอร์ชัน { $version } ไม่ได้ { $why }
app-update-again = ลองอีกครั้ง
app-update-open-release = เปิดหน้ารีลีส
app-update-did-not-start = เวอร์ชัน { $version } เปิดไม่ขึ้น จึงย้อนกลับเป็นเวอร์ชัน { $this } แล้ว
app-update-not-put = แทนที่แอปด้วยเวอร์ชัน { $version } ไม่ได้ จึงเปิดอีกครั้งด้วยเวอร์ชัน { $this } ตามเดิม

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = หน้าแรก
app-worktree-not-listed = worktree นี้ไม่อยู่ในแถบข้าง
app-worktree-empty = worktree นี้ไม่มีเซสชัน เริ่มเซสชันใหม่ได้ด้วยปุ่ม + ทางขวาของแท็บ หรือเปิดบทสนทนาที่ผ่านมาอีกครั้ง จากประวัติทางซ้าย
app-worktree-empty-without-tabs = worktree นี้ไม่มีเซสชัน เริ่มเซสชันใหม่ หรือเปิดบทสนทนาที่ผ่านมาอีกครั้ง จากประวัติทางซ้ายของแถวด้านบน
app-worktree-of-registered = นี่คือ worktree ของรีโพที่คุณเพิ่มไว้ จึงอยู่ในแถบข้าง ตราบเท่าที่ยังอยู่ในรายการของ Git
app-worktree-of-registered-named = นี่คือ worktree ของรีโพที่คุณเพิ่มไว้ ({ $repo }) จึงอยู่ในแถบข้าง ตราบเท่าที่ยังอยู่ในรายการของ Git
app-worktree-forget = นำออกจากแถบข้าง
app-session-starting = กำลังเริ่มเซสชัน อีกสักครู่จะแสดงที่นี่
app-session-not-gasho = ไม่แสดงเซสชันนี้ เพราะไม่ได้เริ่มจาก Gasho
app-session-missing = ไม่พบเซสชันนี้ อาจสิ้นสุดไปแล้ว หรือ gasho-daemon ในเครื่องรันงานนี้ไม่ได้เชื่อมต่อ
app-session-missing-on = ไม่พบเซสชันนี้ อาจสิ้นสุดไปแล้ว หรือ gasho-daemon ใน { $server } ไม่ได้เชื่อมต่อ

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = ค้นหา worktree เซสชัน และการดำเนินการ
app-palette-none = ไม่มีรายการที่ตรงกับ “{ $query }”
app-palette-move = เลื่อน
app-palette-run = รัน
app-palette-toggle = เปิดหรือปิด
app-palette-actions = การดำเนินการ
app-palette-pages = หน้า
app-palette-worktrees = Worktree
app-palette-sessions = เซสชัน
app-palette-open-sidebar = เปิดแถบข้าง
app-palette-fold-sidebar = ยุบแถบข้าง
app-palette-next = ไปที่ worktree ถัดไป
app-palette-no-next = นี่คือ worktree ล่างสุดในแถบข้าง
app-palette-previous = ไปที่ worktree ก่อนหน้า
app-palette-no-previous = นี่คือ worktree บนสุดในแถบข้าง
app-palette-next-session = ไปที่เซสชันถัดไป
app-palette-no-next-session = นี่คือเซสชันล่างสุดในแถบข้าง
app-palette-previous-session = ไปที่เซสชันก่อนหน้า
app-palette-no-previous-session = นี่คือเซสชันบนสุดในแถบข้าง
app-palette-delete-session = ลบเซสชันที่เปิดอยู่…
app-palette-no-session = ใช้ได้เมื่อเปิดเซสชันอยู่
app-palette-new-session = เซสชันใหม่…
app-palette-repos = เพิ่มหรือนำรีโพออก…
app-palette-clone = โคลนรีโพ…
app-palette-settings = การตั้งค่า
app-palette-accounts = บัญชี
app-palette-branch = แบรนช์ { $branch }
app-palette-folder = โฟลเดอร์ { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = ชื่อหัวข้อใหม่
app-heading-name = ชื่อหัวข้อ
app-filter-conversations = กรองด้วยพรอมต์หรือบรรทัดแรก
app-search-settings = ค้นหาการตั้งค่า
app-login-code = รหัส
app-api-name = ตัวอย่าง: เซิร์ฟเวอร์อนุมานของบริษัท
app-reaction-name = ตัวอย่าง: epic-review
app-folder-name = ตัวอย่าง: my-workspace
app-clone-repo = owner/name หรือ URL ของ GitHub
app-clone-folder = ถ้าเว้นว่าง จะใช้ชื่อรีโพ
app-other-answer = อื่นๆ (ตอบด้วยคำพูดของคุณเอง)
app-plan-feedback = เขียนสิ่งที่อยากให้แก้ แล้ว Claude จะวางแผนใหม่
app-screen-feedback = บอก { $agent } ว่าปฏิเสธเพราะอะไร หรืออยากให้ทำอะไรแทน (ไม่บังคับ)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = หากต้องการใช้ ให้ตั้งโมเดลและคีย์ API ใน ~/.qwen/ ของ { $server }
app-agent-needs-login = หากต้องการใช้ ให้รัน { $command } ใน { $server }
app-agent-not-checked = ตรวจสอบ { $agent } ใน { $server } ไม่ได้
app-launch-tip = { $action }: { $agent } (คลิกขวาหรือกดค้างเพื่อเลือกเอเจนต์)
app-folder-missing = ป้อนโฟลเดอร์
app-launched = เริ่มแล้ว
app-launched-warning = เริ่มแล้ว ({ $warning })
app-not-launched = เริ่มไม่ได้
app-not-launched-in = เซสชันใหม่ใน “{ $worktree }”: { $why }
app-unknown-reason = ไม่ทราบสาเหตุ
app-register-folder-in-panel = เพิ่มโฟลเดอร์นี้ได้จาก “เพิ่มรีโพ” ในแถบข้าง
app-register-folder-in-menu = เพิ่มโฟลเดอร์นี้ได้จาก “เพิ่มหรือนำรีโพออก…” ในเมนูตัวกรอง

## The open session (src/ui/mod.rs)

app-send-failed = ส่งไม่ได้
app-not-sent = ส่งไม่ได้
app-task-not-stopped = หยุดไม่ได้
app-not-answered = ส่งคำตอบไม่ได้
app-cancel-failed = ยกเลิกไม่ได้
app-background-not-kept = บันทึกการเปิดปิดรายการเบื้องหลังไม่ได้ { $error }
app-skills-outdated = gasho-daemon ในเครื่องรันงานนี้เก่าเกินไป จึงแนะนำสกิลไม่ได้ โปรดอัปเดต gasho-daemon
app-skills-failed = โหลดสกิลไม่ได้: { $error }
app-skills-not-loaded = ไม่ทราบสาเหตุ
app-skills-loading = กำลังโหลดสกิล…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = แนบไฟล์ในเซสชันนี้ไม่ได้
app-attach-remove = แนบไฟล์ในเซสชันนี้ไม่ได้ ให้นำไฟล์แนบออก
app-attach-pick = เลือกไฟล์ที่จะแนบ
app-attach-pick-failed = เปิดหน้าต่างเลือกไฟล์ไม่ได้: { $error }
app-save-where-failed = เปิดหน้าต่างบันทึกไม่ได้: { $error }
app-file-saved = บันทึกแล้ว: { $path }
app-file-not-saved = บันทึกไม่ได้: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = โหลดบทสนทนาที่ผ่านมาไม่ได้
app-history-not-reopened = เปิดบทสนทนาอีกครั้งไม่ได้

## Told over the page (src/ui/mod.rs)

app-log-out-failed = ออกจากระบบไม่ได้: { $error }
app-worktree-not-moved = ย้าย { $worktrees } ไม่ได้ ({ $reason })
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
app-sidebar-not-kept = บันทึกสถานะของแถบข้างไม่ได้ { $error }

## An agent on a working server (src/state.rs)

app-agent-available = พร้อมใช้
app-agent-logged-out = ยังไม่ได้เข้าสู่ระบบ
app-agent-unknown = ตรวจสอบสถานะไม่ได้
app-agy-missing = ไม่พบ agy (วางไว้ใน PATH หรือชี้ GASHO_AGY_BIN ไปที่ไฟล์นั้น)
app-agy-hub-outdated = อัปเดตเซิร์ฟเวอร์ Gasho เป็น { $version } ขึ้นไป จึงจะใช้ได้

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = เปิดอยู่
app-ref-draft = แบบร่าง
app-ref-done = เสร็จแล้ว
app-ref-not-planned = ไม่มีแผนจะทำ
app-ref-merged = ผสานแล้ว
app-ref-closed = ปิดแล้ว
app-ref-issue-opened = เปิดเมื่อ { $date }
app-ref-pr-opened = เปิดเมื่อ { $date }
app-ref-pr-merged = · ปิดเมื่อ { $date }
app-ref-files = { $count } ไฟล์
app-ref-no-changes = ไม่มีการเปลี่ยนแปลง
app-ref-sub-issues = sub-issue { $done }/{ $total }
app-ref-no-sub-issues = ไม่มี sub-issue
app-ref-comments = { $count } คอมเมนต์
app-ref-closed-on = ปิดเมื่อ { $date }
app-ref-missing = ไม่พบ #{ $number }
app-ref-failed = โหลดจาก GitHub ไม่ได้
app-ref-gh-logged-out = gh ในเครื่องนี้ยังไม่ได้เข้าสู่ระบบ รัน gh auth login ในเทอร์มินัล แล้วจะแสดงที่นี่
app-ref-rate-limit = ถึงขีดจำกัดของ API แล้ว ลองอีกครั้งในภายหลัง
app-ref-gh-missing = ยังไม่ได้ติดตั้ง gh ในเครื่องนี้

## Small parts

app-resize-tip = ลากเพื่อปรับความกว้าง (ดับเบิลคลิกเพื่อคืนค่าเดิม)
app-undo = เลิกทำ
app-badge = { $count } เซสชันรอคุณตอบ
app-desktop-comment = แอปเนทีฟของ { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = ระบุตำแหน่งของไฟล์การตั้งค่าไม่ได้ (ตั้งค่า { $variable })
app-config-failed = อ่านหรือเขียนไฟล์การตั้งค่าไม่ได้: { $error }
app-settings-not-kept = บันทึกการตั้งค่าไม่ได้ { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = อุปกรณ์นี้ไม่ได้ลงทะเบียนไว้
app-hub-shuts-out = เซิร์ฟเวอร์ Gasho ไม่อนุญาตการเชื่อมต่อจากเครือข่ายของอุปกรณ์นี้ ให้ตรวจสอบการตั้งค่าของเซิร์ฟเวอร์ (GASHO_ALLOW_NETS) หรือใช้ URL ที่ขึ้นต้นด้วย https://
app-hub-too-old = gasho-hub นี้เก่าเกินไป ใช้โปรโตคอล { $protocol } แต่แอปนี้รองรับ { $from }–{ $to }
app-hub-too-new = แอป GPUI นี้เก่าเกินไป gasho-hub ใช้โปรโตคอล { $protocol } แต่แอปนี้รองรับ { $from }–{ $to }
app-hub-url = URL ต้องขึ้นต้นด้วย http:// หรือ https://: { $url }
app-hub-not-there = { $url } ไม่ได้ตอบแบบเซิร์ฟเวอร์ Gasho ({ $why }) { $then }
app-hub-not-where-told = { $hub } ที่ { $url } ชี้ไป ไม่ได้ตอบแบบเซิร์ฟเวอร์ Gasho ({ $why })
app-hub-unreachable = เชื่อมต่อกับเซิร์ฟเวอร์ Gasho ไม่ได้
app-hub-status = { $path } ส่งกลับ { $status }
app-hub-status-alone = เซิร์ฟเวอร์ Gasho ส่งกลับ { $status }
app-hub-status-why = เซิร์ฟเวอร์ Gasho ส่งกลับ { $status }: { $why }
app-hub-odd-answer = คำตอบจาก { $path } ไม่ใช่รูปแบบของเซิร์ฟเวอร์ Gasho
app-hub-not-ok = { $path } ส่งกลับ ok: false
app-hub-not-json = คำตอบจาก { $path } ไม่ใช่ JSON ที่มี { "{" }"hub"{ "}" }
app-hub-not-url = hub ใน { $path } ไม่ใช่ URL: { $value }
app-hub-redirect-not-followed = { $path } เปลี่ยนเส้นทางไปที่อื่น แต่แอปนี้จะไม่สลับไปโดยอัตโนมัติ ถ้าย้ายเซิร์ฟเวอร์แล้ว ให้ลงทะเบียนใหม่ด้วย URL ใหม่
app-hub-not-followed = { $path } ชี้ไปที่ { $hub } แต่แอปนี้จะไม่สลับไปโดยอัตโนมัติ ถ้าย้ายเซิร์ฟเวอร์แล้ว ให้ลงทะเบียนใหม่ด้วย URL ใหม่
app-hub-no-cookie = คำตอบของเซิร์ฟเวอร์ Gasho ไม่มีคุกกี้ gasho_device
app-hub-refused-too-often = ลองหลายครั้งเกินไป โปรดรอสักสองสามนาที แล้วป้อนรหัสอีกครั้ง
app-hub-refused-code = รหัสไม่ถูกต้อง ถูกใช้ไปแล้ว หรือหมดอายุแล้ว
app-hub-refused = ข้อผิดพลาด ({ $status }): { $why }
app-hub-answer-unread = อ่านคำตอบไม่ได้: { $error }
app-hub-file-unread = อ่านไฟล์ไม่ได้ ({ $status })
app-hub-file-unread-why = อ่านไฟล์ไม่ได้ ({ $status }): { $why }
app-hub-file-cut = อ่านไฟล์ได้ไม่ครบ: { $error }
app-hub-file-cut-or-changed = การเชื่อมต่อขาดกลางคัน หรือไฟล์เปลี่ยนไประหว่างที่อ่าน
app-hub-file-size-unknown = ไม่ทราบขนาดของไฟล์
app-hub-file-refused = เครื่องรันงานอ่านไฟล์นี้ไม่ได้ (403)
app-hub-file-gone = ไม่มีไฟล์นี้ (ถูกลบหรือย้ายไปแล้ว)
app-hub-file-offline = อ่านไฟล์ไม่ได้ เพราะเครื่องรันงานออฟไลน์อยู่ (503)
app-hub-file-no-answer = เครื่องรันงานไม่ตอบสนอง (504)
app-hub-file-too-large = ไฟล์ใหญ่เกินไป (ไม่เกิน { $limit } MiB)
app-hub-image-failed = อ่านรูปภาพไม่ได้: { $error }
app-hub-image-unread = อ่านรูปภาพไม่ได้ ({ $status })
app-hub-download-failed = ดาวน์โหลดไฟล์ไม่ได้ ({ $status })
app-hub-download-failed-why = ดาวน์โหลดไฟล์ไม่ได้ ({ $status }): { $why }
app-hub-save-cut = บันทึกไฟล์ได้ไม่ครบ: { $error }
app-hub-save-not-placed = วางไฟล์ในตำแหน่งที่จะบันทึกไม่ได้: { $error }
app-hub-no-temporary = สร้างไฟล์ชั่วคราวไม่ได้
app-hub-no-temporary-why = สร้างไฟล์ชั่วคราวไม่ได้: { $error }
app-hub-no-connection = เชื่อมต่อกับ gasho-hub ไม่ได้: { $error }
app-hub-component-refused = ดาวน์โหลดคอมโพเนนต์ไม่ได้ ({ $status })
app-hub-component-refused-why = ดาวน์โหลดคอมโพเนนต์ไม่ได้ ({ $status }): { $why }
app-hub-component-failed = ดาวน์โหลดคอมโพเนนต์ไม่ได้: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = มีการอัปเดตอื่นกำลังทำงานอยู่ โปรดรอจนกว่าจะเสร็จ
app-update-unreachable = เชื่อมต่อกับแหล่งดาวน์โหลดไม่ได้: { $error }
app-update-status = แหล่งดาวน์โหลดส่งกลับ { $status }
app-update-answer-unread = อ่านคำตอบจากแหล่งดาวน์โหลดไม่ได้: { $error }
app-update-cut = การดาวน์โหลดขาดกลางคัน: { $error }
app-update-no-folder = สร้างโฟลเดอร์สำหรับการอัปเดตไม่ได้: { $error }
app-update-no-lock = ขอล็อกสำหรับการอัปเดตไม่ได้: { $error }
app-update-not-written = บันทึกไฟล์ที่ดาวน์โหลดไม่ได้: { $error }
app-update-wrong-size = { $file } มีขนาด { $came } B แต่แหล่งดาวน์โหลดระบุไว้ { $told } B
app-update-wrong-sha256 = SHA-256 ของ { $file } ไม่ตรงกับที่แหล่งดาวน์โหลดระบุไว้
app-update-not-unpacked = แตกไฟล์ { $file } ไม่ได้: { $error }
app-update-bad-path = ในไฟล์บีบอัดมีลิงก์ หรือมีพาธที่ชี้ออกไปนอกไฟล์: { $path }
app-update-without-app = ไม่มีแอปนี้ใน { $file }
app-update-no-program = ไม่มีโปรแกรมที่รันได้ในไฟล์บีบอัด
app-update-not-run = รันเวอร์ชันใหม่ไม่ได้: { $error }
app-update-run-failed = รันเวอร์ชันใหม่ไม่ได้ ({ $status })
app-update-says-nothing = เวอร์ชันใหม่ไม่ได้บอกว่าเป็นแอปใด
app-update-says-unread = อ่านคำตอบของเวอร์ชันใหม่ไม่ได้
app-update-other-app = ในไฟล์บีบอัดเป็น { $found } ไม่ใช่ { $told }
app-update-not-started = เริ่มโปรเซสอัปเดตไม่ได้: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = เชื่อมต่อกับ { $url } ไม่ได้: { $error }
app-ws-cookie = ใส่โทเค็นที่บันทึกไว้ลงในคุกกี้ไม่ได้
app-ws-no-wait = ตั้งค่าการรอ WebSocket ไม่ได้: { $error }
app-ws-no-thread = เริ่มเธรดของ WebSocket ไม่ได้: { $error }
app-ws-handshake = แฮนด์เชกหมดเวลา
app-ws-ping = gasho-hub ไม่ตอบ ping
app-ws-closed = gasho-hub ปิดการเชื่อมต่อ
app-ws-closed-code = gasho-hub ปิดการเชื่อมต่อ ({ $code })
app-ws-closed-why = gasho-hub ปิดการเชื่อมต่อ ({ $code }: { $reason })
app-ws-cut = การเชื่อมต่อกับ gasho-hub ขาดหาย
app-ws-kind = รอการเชื่อมต่อชนิดนี้ไม่ได้
app-ws-address = ไม่พบที่อยู่ของ { $host }
app-ws-full = ส่งไม่ได้ เพราะ gasho-hub ไม่รับข้อความ
app-ws-too-large = ส่งข้อความไม่ได้ เพราะมีขนาดใหญ่เกินไป

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = หน้าเว็บไม่มี gashoHost
app-page-version = เวอร์ชันของ gashoHost ไม่ตรงกัน (หน้าเว็บ: { $page }, แอปนี้: { $app })
app-page-stopped = แอปหยุดทำงาน: { $error }
app-page-no-reason = หน้าเว็บไม่ได้บอกสาเหตุ
app-page-no-answer = หน้าเว็บไม่ตอบกลับ
app-direct-registers-both = ระบบจะลงทะเบียน gasho-daemon ในเครื่องนี้ไปพร้อมกัน โดยหัวข้อและการตั้งค่ายังคงอยู่
app-direct-back = ใช้โดยไม่ลงทะเบียน
app-direct-moved = gasho-daemon ในเครื่องนี้ลงทะเบียนกับเซิร์ฟเวอร์ Gasho แล้ว ลงทะเบียนอุปกรณ์นี้ด้วยเพื่อใช้งานต่อจากเดิม
app-direct-not-registered = ลงทะเบียน gasho-daemon ในเครื่องนี้ไม่ได้: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = แอป Android ไม่ได้ให้โฮสต์มา
