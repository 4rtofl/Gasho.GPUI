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
plugins-permissions = สิทธิ์: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = ไม่ได้ทำงานในเครื่องรันงาน
plugins-old-daemon = มีเครื่องรันงานที่ gasho-daemon เก่าเกินไป
plugins-not-in-catalog = ไม่อยู่ในแค็ตตาล็อกของ GashoPlugins
plugins-absorbed = รวมอยู่ใน Gasho แล้ว ให้นำปลั๊กอินออก
plugins-two-themes = มีธีมที่เปิดใช้ตั้งแต่ 2 ธีมขึ้นไป ธีมที่ใช้อยู่คือ { $theme } ให้ปิดใช้ธีมที่ไม่ต้องการ
plugins-version-needs-api = { $version } ต้องใช้ API { $api }
plugins-needs-api = ใช้กับ Gasho นี้ไม่ได้ (ต้องใช้ API ปลั๊กอิน { $api })
plugins-disabled = ปิดใช้อยู่
plugins-in-development = กำลังพัฒนา (ลิงก์จากโฟลเดอร์)
plugins-web-part = ส่วนที่เพิ่มในหน้าจอไม่ทำงานใน Gasho บนเดสก์ท็อป (ใช้ได้ใน Gasho บนเบราว์เซอร์)

## Its detail

plugins-asks-nothing = ไม่ทำอะไรกับเซสชันหรือ worktree
plugins-where = ทำงานที่ไหน
plugins-where-everywhere = ในแอปและในทุกเครื่องรันงาน
plugins-where-app = ในแอปเท่านั้น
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
plugins-waiting = กำลังรอให้การเปลี่ยนแปลงอื่นเสร็จ
plugins-is-missing = ยังไม่ได้ติดตั้งปลั๊กอินนี้
plugins-is-disabled = ปลั๊กอินนี้ปิดใช้อยู่
plugins-api-unsupported = ไม่รองรับ API ปลั๊กอินเวอร์ชันนี้
plugins-result-unknown = การเชื่อมต่อกับเซิร์ฟเวอร์ Gasho ขาดหาย จึงไม่ทราบผลลัพธ์
