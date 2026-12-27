# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = ปลั๊กอิน
plugins-search = ค้นหาจากชื่อหรือความสามารถ
plugins-tab-installed = ติดตั้งแล้ว
plugins-tab-find = เรียกดู
plugins-tab-updates = อัปเดต
plugins-none-match = ไม่มีปลั๊กอินที่ตรงกัน
plugins-none-to-update = ไม่มีปลั๊กอินที่ต้องอัปเดต
plugins-none-installed = ยังไม่ได้ติดตั้งปลั๊กอิน
plugins-no-catalog = ไม่มีแค็ตตาล็อกของ GashoPlugins
plugins-catalog-loading = กำลังโหลดแค็ตตาล็อก…
plugins-catalog-empty = GashoPlugins ไม่มีปลั๊กอิน
plugins-catalog-not-loaded = ยังไม่ได้โหลดแค็ตตาล็อก
plugins-on-server = ปลั๊กอินที่ติดตั้งในเซิร์ฟเวอร์ Gasho
plugins-catalog-failed = โหลดแค็ตตาล็อกไม่ได้: { $why }

## Updating them all

plugins-update-all = อัปเดตทั้งหมด ({ $count })
plugins-updating-all = กำลังอัปเดต ({ $index }/{ $total }): { $name }
plugins-update-all-ask = อัปเดต { $count } ปลั๊กอินไหม
plugins-update-all-how = ดาวน์โหลดเวอร์ชันใหม่จาก GashoPlugins แล้วเปลี่ยนทีละรายการ แต่ละรายการจะเริ่มทำงานทันที ทั้งในหน้าจอที่เปิดอยู่และใน gasho-daemon
plugins-update-all-failed-one = ปลั๊กอินที่อัปเดตไม่ได้จะคงเดิม แล้วทำรายการที่เหลือต่อ
plugins-update-all-leaving = ถ้าออกจากหน้านี้ ปลั๊กอินที่กำลังอัปเดตจะอัปเดตจนเสร็จ แต่จะไม่อัปเดตรายการที่เหลือ
plugins-confirm-update = อัปเดต

## A card and its button

plugins-actions = ทำได้ { $count } อย่าง
plugins-asks = สิ่งที่ขอให้ Gasho ทำ
plugins-runs = คำสั่งที่รัน
plugins-install = ติดตั้ง
plugins-installing = กำลังติดตั้ง…
plugins-installed = ติดตั้งแล้ว
plugins-is-installed = ติดตั้งแล้ว
plugins-update = อัปเดต
plugins-updating = กำลังอัปเดต…
plugins-updated = อัปเดตแล้ว

## What a plugin may do, one to a line

plugins-may-input = ส่งข้อความไปยังเซสชัน
plugins-may-launch = เริ่มเซสชัน
plugins-may-remove-session = ลบเซสชัน
plugins-may-remove-worktree = ลบ worktree
plugins-may-notification = รับการแจ้งเตือนของเซสชัน
plugins-may-terminal = เปิดเทอร์มินัล
plugins-may-process = รันคำสั่ง
plugins-may-github-read = อ่านจาก GitHub
plugins-may-github-write = เขียนลง GitHub
plugins-may-files-read = อ่านไฟล์ในรีโพ
plugins-may-session-read = อ่านบทสนทนาของเซสชัน
plugins-may-session-ask = ถามคำถามในสำเนาของเซสชัน
plugins-may-process-only = { $name } ({ $commands })
plugins-permissions = สิทธิ์: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = ไม่ได้ทำงานในเครื่องรันงาน
plugins-old-daemon = มีเครื่องรันงานที่ gasho-daemon เก่าเกินไป
plugins-old-daemons = gasho-daemon ใน { $servers } เก่าเกินไป เวอร์ชันนี้จึงจะไม่ทำงานที่นั่น โปรดอัปเดต gasho-daemon ก่อน
plugins-old-daemons-of-all = gasho-daemon ใน { $servers } เก่าเกินไป เวอร์ชันใหม่ของปลั๊กอินเหล่านี้จึงจะไม่ทำงานที่นั่น: { $plugins } โปรดอัปเดต gasho-daemon ก่อน
plugins-not-in-catalog = ไม่อยู่ในแค็ตตาล็อกของ GashoPlugins
plugins-absorbed = รวมอยู่ใน Gasho แล้ว ให้นำปลั๊กอินออก
plugins-two-themes = มีธีมที่เปิดใช้ตั้งแต่ 2 ธีมขึ้นไป ธีมที่ใช้อยู่คือ { $theme } ให้ปิดใช้ธีมที่ไม่ต้องการ
plugins-version-needs-api = { $version } ต้องใช้ API { $api }
plugins-needs-api = ใช้กับ Gasho นี้ไม่ได้ (ต้องใช้ API ปลั๊กอิน { $api })
plugins-disabled = ปิดใช้อยู่
plugins-in-development = กำลังพัฒนา (ลิงก์จากโฟลเดอร์)
plugins-web-part = ส่วนที่เพิ่มในหน้าจอไม่ทำงานใน Gasho บนเดสก์ท็อป (ใช้ได้ใน Gasho บนเบราว์เซอร์)
plugins-component-views = ส่วนที่เพิ่มในหน้าจอไม่ทำงานใน Gasho นี้ (ใช้ได้ใน Gasho Canary)

## Its detail

plugins-asks-nothing = ไม่ทำอะไรกับเซสชันหรือ worktree
plugins-where = ทำงานที่ไหน
plugins-where-everywhere = ในแอปและในทุกเครื่องรันงาน
plugins-where-app = ในแอปเท่านั้น
plugins-where-hub = ในแอปและในเซิร์ฟเวอร์ Gasho
plugins-where-hub-and-everywhere = ในแอป ในเซิร์ฟเวอร์ Gasho และในทุกเครื่องรันงาน
plugins-where-unknown = อาจทำงานนอกแอปด้วย
plugins-open-settings = เปิดการตั้งค่าของปลั๊กอินนี้
plugins-enabled-at-once = เปิดใช้ทันทีที่ติดตั้ง
plugins-detail-installing = กำลังติดตั้ง…
plugins-detail-updating = กำลังอัปเดต…
plugins-detail-changing = กำลังเปลี่ยน…
plugins-update-to = อัปเดตเป็น v{ $version }
plugins-enable = เปิดใช้
plugins-disable = ปิดใช้
plugins-remove = นำออก
plugins-remove-link = นำออก (ลบลิงก์)
plugins-disabled-everywhere = ปิดใช้อยู่ จึงไม่ทำงานในเครื่องรันงานใดเลย
plugins-no-working-servers = ยังไม่ได้ลงทะเบียนเครื่องรันงาน

## How its part on a working server stands

plugins-state-running = กำลังทำงาน
plugins-state-stopped = กำลังเริ่ม
plugins-state-off = ปิดอยู่
plugins-state-old = gasho-daemon เก่าเกินไป
plugins-state-failed = ล้มเหลว

## Before it is installed

plugins-install-ask = ติดตั้ง { $name } ไหม
plugins-version-description = { $version } · { $description }
plugins-install-note = เปิดใช้ทันทีที่ติดตั้ง ปลั๊กอินมีสิทธิ์เท่ากับหน้าจอของ Gasho เอง
plugins-install-servers = ส่วนที่ทำงานในเครื่องรันงาน จะทำงานในทุกเครื่อง รวมถึงเครื่องที่ลงทะเบียนภายหลัง

## Removing it, with 元に戻す

plugins-removed = นำ { $name } ออกแล้ว
plugins-restored = คืน { $name } แล้ว

## Its settings

plugins-setting-shared = ใช้ร่วมกันทุกอุปกรณ์
plugins-not-a-number = ป้อนตัวเลข

## Errors

plugins-not-installed-now = ติดตั้งไม่ได้
plugins-not-updated = อัปเดตไม่ได้
plugins-not-updated-to = อัปเดตเป็น { $version } ไม่ได้
plugins-not-removed = นำออกไม่ได้
plugins-failed-why = { $failed } { $why }
plugins-is-missing = ยังไม่ได้ติดตั้งปลั๊กอินนี้
plugins-is-disabled = ปลั๊กอินนี้ปิดใช้อยู่
plugins-api-unsupported = ไม่รองรับ API ปลั๊กอินเวอร์ชันนี้

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = ปลั๊กอินนี้ไม่มีคอมโพเนนต์ (app) ที่ทำงานในแอป
plugins-part-newer-api = Gasho นี้รันส่วน app ได้ถึง API ปลั๊กอิน { $api } เท่านั้น (ปลั๊กอินนี้ต้องใช้ { $wanted })
plugins-part-disabled = { $name } ปิดใช้อยู่
plugins-part-unavailable = รันส่วน app ในเครื่องนี้ไม่ได้
plugins-part-not-here = รันส่วน app ของปลั๊กอินในหน้าจอนี้ไม่ได้
plugins-part-no-wasmtime = เตรียม wasmtime ไม่ได้: { $error }
plugins-part-no-thread = เริ่มเธรดของปลั๊กอินไม่ได้: { $error }
plugins-part-no-runtime = เตรียมระบบสำหรับรันปลั๊กอินไม่ได้: { $error }
plugins-part-stopped = ปลั๊กอินหยุดทำงาน
plugins-part-panicked = Gasho มีปัญหาในการรันปลั๊กอินนี้ จึงหยุดปลั๊กอินแล้ว
plugins-part-failed = เกิดข้อผิดพลาด ดูรายละเอียดได้ใน log ของ Gasho
plugins-component-wrong-shape = รูปแบบของคอมโพเนนต์ไม่ถูกต้อง: { $error }
plugins-component-too-large = คอมโพเนนต์ใหญ่เกินไป ({ $size } ไบต์)
plugins-component-unread = อ่านคอมโพเนนต์ไม่ได้: { $error }
plugins-call-no-answer = เซิร์ฟเวอร์ Gasho ไม่ตอบกลับ
plugins-call-not-sent = ส่งไปยังเซิร์ฟเวอร์ Gasho ไม่ได้
plugins-call-bad-json = ค่านี้ไม่ใช่ JSON
plugins-log-call = { $name }: { $method }
plugins-view-missing = ไม่มีมุมมองนี้แล้ว ให้เปิดอีกครั้ง
plugins-view-unknown-part = Gasho เวอร์ชันนี้แสดงส่วนนี้ไม่ได้
plugins-view-bad-tree = รูปแบบทรีของมุมมองไม่ถูกต้อง
plugins-view-no-part = ส่วนของปลั๊กอินที่แสดงหน้าจอนี้ไม่ได้ทำงานอยู่
plugins-view-starting = กำลังเริ่ม…
plugins-view-old-daemon = gasho-daemon ในเครื่องรันงานนี้เก่าเกินไป จึงรันปลั๊กอินนี้ไม่ได้ โปรดอัปเดต gasho-daemon
plugins-view-part-failed = รันปลั๊กอินไม่ได้
plugins-view-server-missing = ไม่พบเครื่องรันงานของหน้าจอนี้
plugins-view-server-offline = ไม่ได้เชื่อมต่อกับ { $server } จึงแสดงหน้าจอนี้ไม่ได้
plugins-view-unusable = แสดงหน้าจอนี้ไม่ได้ เพราะใช้ { $plugin } ใน { $server } ไม่ได้ ({ $why })
plugins-view-why-old = เวอร์ชันที่ทำงานอยู่แสดงหน้าจอนี้ไม่ได้
plugins-view-why-not-there = ยังไม่ได้ติดตั้ง
plugins-view-too-many = เปิดหน้าจอของปลั๊กอินไว้มากเกินไป ให้ปิดหน้าจออื่น
plugins-view-timed-out = ใช้เวลานานเกินไป จึงหยุดแล้ว
plugins-view-offline = เครื่องรันงานออฟไลน์อยู่ ใช้ต่อจากเดิมได้เมื่อเชื่อมต่อแล้ว
plugins-view-still-loading = กำลังโหลดหน้าจอ โปรดรอสักครู่ แล้วลองอีกครั้ง
plugins-view-not-sent-why = ส่งไม่ได้ { $why }
plugins-view-hub-lost-unsent = การเชื่อมต่อกับเซิร์ฟเวอร์ Gasho ขาดหาย จึงส่งไม่ได้
plugins-view-server-lost = การเชื่อมต่อกับเครื่องรันงานขาดหาย จึงไม่ทราบผลลัพธ์
plugins-view-server-lost-unsent = การเชื่อมต่อกับเครื่องรันงานขาดหาย จึงส่งไม่ได้
plugins-view-part-lost = ปลั๊กอินหยุดทำงาน จึงไม่ทราบผลลัพธ์
plugins-view-part-lost-unsent = ปลั๊กอินหยุดทำงาน จึงส่งไม่ได้
plugins-view-no-terminal = เทอร์มินัลของเซสชันนี้ไม่ได้เปิดอยู่
plugins-number-between = ป้อนตัวเลขตั้งแต่ { $min } ถึง { $max }
plugins-number-at-least = ป้อนตัวเลขตั้งแต่ { $min } ขึ้นไป
plugins-number-at-most = ป้อนตัวเลขไม่เกิน { $max }
plugins-view-board-keys = ย้ายด้วยปุ่มลูกศร แล้วกด Enter เพื่อวาง กด Esc เพื่อกลับไปที่เดิม
plugins-view-menu = เมนู
plugins-view-details = รายละเอียด
plugins-view-pick = เลือก
plugins-view-choose = เลือกหนึ่งรายการ
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = นำ { $name } ออก
plugins-view-lines-before = แสดง { $count } บรรทัดก่อนหน้า
plugins-view-lines-after = แสดง { $count } บรรทัดที่เหลือ
plugins-view-bad-image = อ่านรูปแบบนี้ไม่ได้
plugins-view-filter = กรอง
plugins-view-create = สร้าง “{ $name }”
plugins-view-picker-loading = กำลังโหลด…
plugins-view-picker-none = ไม่พบรายการที่ตรงกัน
plugins-view-picker-more = ยังมีอีก ให้พิมพ์ชื่อต่อ
plugins-view-picker-apply = นำไปใช้
plugins-view-unknown-server = ไม่รู้จักเครื่องรันงาน { $server }
plugins-view-no-session = ไม่พบเซสชันนี้ ({ $id }) อาจสิ้นสุดไปแล้ว หรือ gasho-daemon ในเครื่องรันงานของเซสชันนี้ไม่ได้เชื่อมต่อ
plugins-view-no-worktree = ไม่พบ worktree นี้ ({ $path })
plugins-view-one-talk = หนึ่งหน้าจอแสดงได้เพียงหนึ่งบทสนทนา
plugins-view-not-managed = ไม่แสดงเซสชันนี้ เพราะไม่ได้เริ่มจาก Gasho
plugins-view-may-not-send = { $plugin } ไม่มีสิทธิ์ส่งข้อความไปยังเซสชัน (permissions ใน gasho-plugin.json)
plugins-view-talk-unread = อ่านบทสนทนาไม่ได้: { $why }
plugins-view-talk-waits = รอคุณตอบ ให้ตอบในหน้าจอของเซสชัน
plugins-view-talk-works = กำลังทำงาน…
plugins-no-page = ไม่มีหน้านี้
plugins-no-panel = ไม่มีแผงนี้
plugins-no-settings = ไม่มีหน้าการตั้งค่า
plugins-no-tile = ไม่มีไทล์นี้
plugins-no-view = ไม่มีหน้าจอนี้
plugins-not-on-server = ยังไม่ได้ติดตั้งปลั๊กอินนี้ในเซิร์ฟเวอร์ Gasho
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = ย้าย “{ $session }” ไม่ได้ ({ $why })
