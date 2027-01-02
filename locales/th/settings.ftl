# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = การตั้งค่า
settings-none-found = ไม่มีการตั้งค่าที่ตรงกัน
settings-agents-heading = ค่าเริ่มต้นของเซสชันใหม่
settings-agents = เอเจนต์

## 一般

settings-general = ทั่วไป
settings-general-value-on = ส่งด้วย Ctrl+Enter: เปิด
settings-general-value-off = ส่งด้วย Ctrl+Enter: ปิด
settings-general-words = ส่งด้วย Ctrl+Enter ขึ้นบรรทัดใหม่ ส่งข้อความ Return

settings-ctrl-enter-send = ส่งด้วย Ctrl+Enter
settings-ctrl-enter-send-description = เมื่อเปิดตัวเลือกนี้ Enter จะขึ้นบรรทัดใหม่ในช่องข้อความ และ Ctrl+Enter (⌘+Enter ใน macOS) จะส่ง เมื่อปิดตัวเลือกนี้ Enter จะส่ง และ Shift+Enter จะขึ้นบรรทัดใหม่ การตั้งค่านี้ใช้เฉพาะในอุปกรณ์นี้
settings-ctrl-enter-send-not-saved = บันทึกวิธีส่งข้อความไม่ได้ { $error }

## 表示

settings-display = การแสดงผล
settings-display-value = ตัวอักษรบทสนทนา { $size }px
settings-display-words = ขนาดตัวอักษรของบทสนทนา ฟอนต์ ตัวอย่าง คืนค่าเริ่มต้น

settings-theme = ธีม
settings-theme-description = สีของทั้งหน้าจอ ถ้ายังไม่ได้เลือกธีม จะใช้สีของปลั๊กอินธีมที่เปิดใช้อยู่ การตั้งค่านี้ใช้เฉพาะในอุปกรณ์นี้
settings-theme-gasho = Gasho (ค่าเริ่มต้น)
settings-theme-light = สว่าง
settings-theme-not-saved = บันทึกธีมไม่ได้ { $error }
settings-theme-plugin-note = เลือกธีมได้ที่ “การแสดงผล” ในการตั้งค่า
settings-theme-words = ธีม สี ชุดสี โทนสี

settings-island-header = แสดงส่วนหัวเป็น Dynamic Island
settings-island-header-description = ส่วนหัวในหน้าจอของเซสชันจะลอยอยู่เหนือบทสนทนาเป็น Dynamic Island ปกติจะพับอยู่ และจะเปิดเมื่อวางตัวชี้ไว้บนส่วนหัว การตั้งค่านี้ใช้เฉพาะในอุปกรณ์นี้
settings-island-header-not-saved = บันทึกการตั้งค่าส่วนหัวไม่ได้ { $error }

settings-text-size = ขนาดตัวอักษรของบทสนทนา
settings-text-size-description = ตัวอักษรของบทสนทนาในหน้าเซสชัน ตัวอักษรในช่องข้อความจะไม่เปลี่ยน การตั้งค่านี้ใช้เฉพาะในอุปกรณ์นี้
settings-text-size-description-plugins = ตัวอักษรของบทสนทนาในหน้าเซสชัน และตัวอักษรที่อ่านในหน้าปลั๊กอิน ตัวอักษรในช่องข้อความและปุ่มจะไม่เปลี่ยน การตั้งค่านี้ใช้เฉพาะในอุปกรณ์นี้
settings-text-size-standard = { " " }(ค่าเริ่มต้น)
settings-text-size-reset = คืนค่าเริ่มต้น
settings-text-size-smaller = เล็กลง
settings-text-size-larger = ใหญ่ขึ้น
settings-text-size-sample = ตัวอย่าง
settings-text-size-not-saved = บันทึกขนาดตัวอักษรไม่ได้ { $error }

settings-sample-request = บางครั้งกดปุ่มเข้าสู่ระบบไม่ได้ ช่วยหาสาเหตุแล้วแก้ให้หน่อย
settings-sample-cause = สาเหตุคือเงื่อนไขที่ทำให้ปุ่มกดไม่ได้ เมื่อมี**ช่องว่าง**ก่อนหรือหลังอีเมล ระบบจะถือว่ารูปแบบไม่ถูกต้อง
settings-sample-trimmed = แก้ให้ตัดช่องว่างหน้าและหลังอีเมลออก ก่อนตรวจสอบแล้ว
settings-sample-tested = เพิ่มเทสต์ของ `LoginForm` 1 รายการแล้ว

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = เกี่ยวกับ “{ $title }”

## 通知

settings-notifications = การแจ้งเตือน
settings-notifications-on = เปิด · { $count } ประเภท
settings-notifications-off = ปิด
settings-notifications-words = กระดิ่ง การแจ้งเตือนบนเดสก์ท็อป แจ้งเตือนในอุปกรณ์นี้ การแจ้งเตือนในหน้าแรก เสร็จแล้ว รอคุณตอบ พร้อมรับคำสั่ง ข้อผิดพลาด

settings-notify = แจ้งเตือนในอุปกรณ์นี้
settings-notify-description = ระหว่างที่ Gasho ทำงาน การแจ้งเตือนของระบบ จะแสดงเฉพาะชื่อเซสชัน และประเภทการแจ้งเตือน ไม่แสดงเนื้อหาในบทสนทนา ถ้าเปิด Gasho อยู่ด้านหน้า จะไม่แจ้งเตือนในอุปกรณ์นี้ การตั้งค่านี้ใช้เฉพาะในอุปกรณ์นี้
settings-notify-choose = เปิดเพื่อเลือกประเภทที่จะแจ้งเตือน
settings-notify-not-saved = บันทึกการตั้งค่าการแจ้งเตือนไม่ได้ { $error }
settings-notify-not-shown = แสดงการแจ้งเตือนในอุปกรณ์นี้ไม่ได้: { $why }

settings-home-notify = การแจ้งเตือนในหน้าแรก
settings-home-notify-description = ประเภทที่จะแสดง ในรายการแจ้งเตือนของหน้าแรก ในตัวเลขข้าง “หน้าแรก” และที่กระดิ่งในแถบข้างและแท็บ การแจ้งเตือนประเภทที่ปิดไว้ จะยังเก็บอยู่ ส่วนการแจ้งเตือนที่ส่งถึงอุปกรณ์นี้ กำหนดได้ที่ “แจ้งเตือนในอุปกรณ์นี้” การตั้งค่านี้เหมือนกันทุกอุปกรณ์

settings-notify-done = เสร็จแล้ว
settings-notify-done-note = เมื่อเอเจนต์ตอบเสร็จ
settings-notify-permission = รอคุณตอบ
settings-notify-permission-note = เมื่อคำขอสิทธิ์ คำถาม หรือแผน รอคำตอบจากคุณ
settings-notify-idle = พร้อมรับคำสั่ง
settings-notify-idle-note = เมื่อไม่มีข้อความใหม่สักพัก หลังเอเจนต์ตอบ
settings-notify-error = ข้อผิดพลาด
settings-notify-error-note = เมื่อเซสชันหยุดเพราะข้อผิดพลาด

## The agents' defaults

settings-agent-default = ค่าเริ่มต้นของ { $agent }
settings-no-effort = ไม่มี Effort
settings-claude-words = เอเจนต์เริ่มต้น โมเดลเริ่มต้น Effort เริ่มต้น Opus Fable Sonnet Haiku
settings-agent-words = เอเจนต์เริ่มต้น โมเดล Effort
settings-qwen-words = เอเจนต์เริ่มต้น โมเดล Effort ไม่คิด
settings-defaults-words = เอเจนต์เริ่มต้น โมเดล Effort ราคา

settings-default-agent = ตั้งเป็นเอเจนต์เริ่มต้น
settings-default-agent-claude = “+” จะเริ่ม Claude Code ตัวเลือกนี้จะปิด เมื่อตั้งเอเจนต์อื่นเป็นค่าเริ่มต้น การตั้งค่านี้เหมือนกันทุกอุปกรณ์
settings-default-agent-other = “+” จะเริ่ม { $agent } หรือเริ่ม Claude Code ในเครื่องรันงานที่ใช้ { $agent } ไม่ได้ ปิดตัวเลือกนี้เพื่อกลับไปใช้ Claude Code การตั้งค่านี้เหมือนกันทุกอุปกรณ์
settings-defaults-agent = เอเจนต์เริ่มต้น
settings-defaults-agent-description = เอเจนต์ที่ “+” จะเริ่ม ถ้าเครื่องรันงานใช้เอเจนต์ที่เลือกไม่ได้ จะเริ่ม Claude Code แทน การตั้งค่านี้เหมือนกันทุกอุปกรณ์
settings-defaults-claude-description = โมเดลและ Effort ของเซสชัน Claude Code ที่เริ่มใหม่ (จากหน้าจอ ปลั๊กอิน หรือ gasho-daemon session launch) ถ้าโมเดลไม่มี Effort นั้น จะเริ่มด้วยระดับใกล้เคียงที่โมเดลมี หลังเริ่มแล้ว สลับทั้งสองอย่างเฉพาะเซสชันนั้นได้ ในช่องข้อความ ไม่ใช้เมื่อเปิดเซสชันอีกครั้งหรือฟอร์ก การตั้งค่านี้เหมือนกันทุกอุปกรณ์
settings-defaults-pick-model = เลือกโมเดล
settings-defaults-models = โมเดลของ { $agent }
settings-defaults-price = อินพุต ${ $input } · เอาต์พุต ${ $output }
settings-defaults-model-missing = { $model }: { $why }

settings-claude-model-description = โมเดลของเซสชัน Claude Code ที่เริ่มใหม่ (จากหน้าจอ ปลั๊กอิน หรือ gasho-daemon session launch) หลังเริ่มแล้ว สลับโมเดลเฉพาะเซสชันนั้นได้ ในช่องข้อความ ไม่ใช้เมื่อเปิดเซสชันอีกครั้งหรือฟอร์ก การตั้งค่านี้เหมือนกันทุกอุปกรณ์
settings-claude-effort-description = Effort ของเซสชัน Claude Code ที่เริ่มใหม่ ถ้าโมเดลไม่มี Effort นั้น จะเริ่มด้วยระดับใกล้เคียงที่โมเดลมี ไม่ใช้เมื่อเปิดเซสชันอีกครั้งหรือฟอร์ก การตั้งค่านี้เหมือนกันทุกอุปกรณ์
settings-agent-model-description = โมเดลและ Effort ของเซสชัน { $agent } ที่เริ่มใหม่ (จากหน้าจอ ปลั๊กอิน หรือ gasho-daemon session launch) ถ้า { $agent } ในเครื่องรันงานไม่มีค่าใด จะเริ่มโดยไม่ใช้ค่านั้น และแจ้งในหน้าจอ ไม่ใช้เมื่อเปิดเซสชันอีกครั้งหรือฟอร์ก การตั้งค่านี้เหมือนกันทุกอุปกรณ์
settings-agent-model-description-near = โมเดลและ Effort ของเซสชัน { $agent } ที่เริ่มใหม่ (จากหน้าจอ ปลั๊กอิน หรือ gasho-daemon session launch) ถ้า { $agent } ในเครื่องรันงานไม่มีโมเดลนั้น จะเริ่มโดยไม่ใช้โมเดลนั้น ถ้าโมเดลไม่มี Effort นั้น จะใช้ระดับที่ใกล้เคียง ทั้งสองกรณีจะแจ้งในหน้าจอ ไม่ใช้เมื่อเปิดเซสชันอีกครั้งหรือฟอร์ก การตั้งค่านี้เหมือนกันทุกอุปกรณ์

settings-model-own = ตามที่ตั้งไว้ใน { $agent } ของเครื่องรันงาน
settings-model-not-listed = ไม่มีในรายการ
settings-model-not-anywhere = ไม่มีในรายการของเครื่องรันงานใดเลย
settings-model-not-on-pro = ใช้ในแพ็กเกจ Pro ไม่ได้
settings-more-models = โมเดลอื่นๆ
settings-no-fable-on-pro = เครื่องรันงานที่ใช้แพ็กเกจ Pro ใช้ Fable ไม่ได้ ถึงโมเดลเริ่มต้นจะเป็น Fable เซสชันในเครื่องนั้น จะเริ่มด้วยโมเดลเริ่มต้นของ Claude Code
settings-no-models-yet = เปิดเซสชันของ { $agent } แล้วจะเลือกโมเดลของ { $agent } ได้ที่นี่

settings-claude-effort-own = เริ่มตามที่ตั้งไว้ใน Claude Code ของเครื่องรันงาน (effortLevel)
settings-agent-effort-own = เริ่มตามที่ตั้งไว้ใน { $agent }
settings-model-without-effort = { $model } ไม่มีระดับ Effort
settings-effort-none = ไม่คิด
settings-effort-none-note = ตอบโดยไม่คิดก่อน
settings-effort-minimal-note = ตอบโดยแทบไม่คิด
settings-effort-ultra-note = คิดนานที่สุด และแบ่งงานเองโดยอัตโนมัติ

settings-default-model-gone = โมเดลเริ่มต้น “{ $model }” ไม่มีในรายการของ { $agent } ในเครื่องรันงานใดเลย เซสชันจะเริ่มด้วยโมเดลเริ่มต้นของ { $agent } แทน
settings-default-effort-without = { $model } ไม่มีระดับ Effort เซสชันจะเริ่มโดยไม่ใช้ Effort เริ่มต้น “{ $effort }”
settings-default-effort-near = { $model } ไม่มี Effort เริ่มต้น “{ $effort }” เซสชันจะเริ่มด้วยระดับที่ใกล้เคียงที่มี
settings-default-effort-not-on-model = ใช้ Effort เริ่มต้น “{ $effort }” กับ { $model } ไม่ได้ เซสชันจะเริ่มด้วย Effort เริ่มต้นของ { $agent } แทน
settings-default-effort-not-on-any = ใช้ Effort เริ่มต้น “{ $effort }” กับโมเดลใดของ { $agent } ไม่ได้เลย เซสชันจะเริ่มด้วย Effort เริ่มต้นของ { $agent } แทน

## サイドバー

settings-sidebar = แถบข้าง
settings-sidebar-value-no-headings = ไม่มีหัวข้อ worktree
settings-sidebar-value-headings = หัวข้อ worktree { $count } รายการ
settings-sidebar-value-items = { $count } รายการ · ซ่อน { $hidden }
settings-sidebar-words = หัวข้อ worktree สถานะที่กำหนดเอง รายการในแถบข้าง สลับลำดับ เครื่องมือเพิ่มเติม คืนลำดับเดิม

settings-item-look = การแสดงรายการในแถบข้าง
settings-item-look-description = วิธีแสดงรายการด้านบนของแถบข้าง ตั้งแต่ “หน้าแรก” ถึง “การตั้งค่า” การตั้งค่านี้ใช้เฉพาะในอุปกรณ์นี้
settings-item-look-names = แสดงชื่อด้วย
settings-item-look-standard = (ค่าเริ่มต้น)
settings-item-look-tiles = เฉพาะไอคอน
settings-item-look-not-saved = บันทึกการแสดงรายการในแถบข้างไม่ได้ { $error }
settings-item-look-words = การแสดงรายการในแถบข้าง แสดงชื่อด้วย เฉพาะไอคอน ไทล์

settings-items = รายการในแถบข้าง
settings-items-description = ลากหรือใช้ ↑↓ เพื่อสลับลำดับ ปิดรายการที่ปลั๊กอินเพิ่มไว้ เพื่อซ่อนจากแถบข้าง แต่ยังเปิดได้จาก “เครื่องมือเพิ่มเติม” เหนือ “การตั้งค่า” การตั้งค่านี้เหมือนกันทุกอุปกรณ์
settings-items-reset = คืนลำดับเดิม
settings-items-drag = ลากเพื่อสลับลำดับ
settings-items-show = แสดง { $item } ในแถบข้าง
settings-items-of-gasho = รายการของ Gasho
settings-items-of-plugin = ปลั๊กอิน { $plugin }
settings-items-of-plugin-hidden = ปลั๊กอิน { $plugin } · อยู่ใน “เครื่องมือเพิ่มเติม”
settings-items-more = เครื่องมือเพิ่มเติม
settings-items-more-holds = มีรายการที่ซ่อนไว้ { $count } รายการ อยู่เหนือ “การตั้งค่า” เสมอ
settings-items-more-empty = แสดงเฉพาะเมื่อมีรายการที่ซ่อนไว้
settings-items-last = อยู่ท้ายสุดเสมอ

settings-headings = หัวข้อ worktree
settings-headings-description = หัวข้อที่ใช้เมื่อแถบข้างจัดกลุ่ม worktree ตาม “สถานะที่กำหนดเอง” หากต้องการดูหัวข้อตามลำดับนี้ ให้เปิดเมนู ▤ ของรายการ worktree ในแถบข้าง แล้วจัดกลุ่มตาม “สถานะที่กำหนดเอง” ลาก worktree ไปที่หัวข้อเพื่อจัดเข้าหัวข้อนั้น worktree ที่ไม่ได้อยู่ในหัวข้อใด และ worktree ของหัวข้อที่ลบไปแล้ว จะอยู่ใน “อื่นๆ” ท้ายสุด หัวข้อและ worktree ในหัวข้อเหมือนกันทุกอุปกรณ์
settings-headings-count = { $count } หัวข้อ
settings-headings-none = ยังไม่มีหัวข้อ worktree ทั้งหมดจะอยู่ใน “อื่นๆ”
settings-headings-add = เพิ่มหัวข้อ
settings-headings-delete = ลบ
settings-headings-too-long = ชื่อหัวข้อยาวได้ไม่เกิน { $max } อักขระ
settings-move-up = เลื่อนขึ้น
settings-move-down = เลื่อนลง

## プラグイン

settings-plugins = ปลั๊กอิน
settings-plugins-words = การตั้งค่าปลั๊กอิน
settings-orchestration-words = ออร์เคสเตรเตอร์ โมเดลของแต่ละบทบาท ตัวเลือก Effort เพิ่มบทบาท ใกล้ถึงขีดจำกัดการใช้งาน จุดเด่นของโมเดล คืนค่าเริ่มต้น

## バージョン

settings-versions = เวอร์ชัน
settings-versions-words = เวอร์ชัน gasho-hub gasho-daemon gasho-gpui API ปลั๊กอิน คัดลอก อัปเดต
settings-versions-hub = เซิร์ฟเวอร์ Gasho (gasho-hub)
settings-versions-build = บิลด์ของแอป
settings-versions-plugin-api = API ปลั๊กอิน
settings-versions-daemon = gasho-daemon ({ $name })
settings-versions-plugin-api-of = API ปลั๊กอิน { $version }
settings-versions-line = { $version } ({ $details })
settings-versions-copy = คัดลอกเวอร์ชัน
settings-versions-copied = คัดลอกแล้ว
settings-versions-update = อัปเดตเป็น { $version }
settings-versions-newer = มี { $version } แล้ว
settings-versions-open-updates = เปิดส่วนการอัปเดตในหน้าอุปกรณ์

## ログ

settings-logs = log
settings-logs-words = log บันทึกการทำงาน ข้อผิดพลาด คำเตือน ส่งออก
settings-logs-source = log ที่จะอ่าน
settings-logs-level = ระดับ
settings-logs-level-all = ทุกระดับ
settings-logs-level-info = ข้อมูลขึ้นไป
settings-logs-level-warn = คำเตือนขึ้นไป
settings-logs-level-error = ข้อผิดพลาดเท่านั้น
settings-logs-since = วันแรก
settings-logs-since-all = ตั้งแต่ต้น
settings-logs-since-day = ตั้งแต่: { $day }
settings-logs-until = วันสุดท้าย
settings-logs-until-all = จนถึงล่าสุด
settings-logs-until-day = จนถึง: { $day }
settings-logs-search = กรองด้วยคำ
settings-logs-refresh = รีเฟรช
settings-logs-export = ส่งออก
settings-logs-offline = อ่าน log ไม่ได้เพราะไม่ได้เชื่อมต่อ
settings-logs-outdated = อัปเดตรายการนี้แล้วจะอ่านได้: { $programs }
settings-logs-off = ตั้งค่าไว้ไม่ให้เก็บ log
settings-logs-unreadable = อ่าน log ไม่ได้
settings-logs-no-answer = ไม่มีคำตอบกลับมา
settings-logs-none = ไม่มีบรรทัดที่ตรงกัน
settings-logs-empty = ยังไม่มี log
settings-logs-end = ไม่มี log ที่เก่ากว่านี้
settings-logs-searched = ยังไม่พบบรรทัดที่ตรงกัน
settings-logs-search-on = ค้นหาต่อ
settings-logs-skipped = บรรทัดที่อ่านไม่ได้: { $count }
settings-logs-saved = บันทึกแล้ว: { $file }
settings-logs-not-saved = บันทึกไม่ได้: { $error }

## モニタ

settings-monitor = มอนิเตอร์
settings-monitor-words = ฮาร์ดแวร์ มอนิเตอร์ CPU GPU หน่วยความจำ ดิสก์ เครือข่าย โหลด การใช้งาน
settings-monitor-every = อัปเดตทุก 2 วินาที
settings-monitor-outdated = อัปเดต gasho-daemon และเซิร์ฟเวอร์ Gasho แล้วจะดูได้
settings-monitor-outdated-direct = อัปเดต gasho-daemon แล้วจะดูได้
settings-monitor-behind = หยุดอัปเดตขณะที่หน้าต่างอยู่ด้านหลัง
settings-monitor-stopped = การอัปเดตหยุดลงแล้ว
settings-monitor-cores = { $count } คอร์
settings-monitor-load = โหลด { $load }
settings-monitor-disk = ดิสก์
settings-monitor-network = เครือข่าย
settings-monitor-read = อ่าน { $speed }
settings-monitor-written = เขียน { $speed }
settings-monitor-received = รับ { $speed }
settings-monitor-sent = ส่ง { $speed }
settings-monitor-speed = { $amount }/วินาที
settings-monitor-highest = สูงสุด { $speed }
settings-monitor-graph = 5 นาทีที่ผ่านมา: { $values }
settings-monitor-range = { $low } ถึง { $high }
settings-monitor-gpus-unreadable = อ่านค่าของ GPU ไม่ได้
settings-monitor-no-gpu = ไม่มี GPU
settings-monitor-gpu-driver = ใช้ nvidia-smi ไม่ได้ จึงอ่านการใช้งานไม่ได้
settings-monitor-gpu-permission = ไม่มีสิทธิ์ จึงอ่านการใช้งานไม่ได้
settings-monitor-gpu-unsupported = อ่านการใช้งานของ GPU นี้ไม่ได้
settings-monitor-unreadable = อ่านไม่ได้
settings-monitor-disk-space-unreadable = อ่านพื้นที่ที่ใช้ไม่ได้
settings-monitor-disk-speed-unreadable = อ่านความเร็วในการอ่านและเขียนไม่ได้

## Errors

settings-file-missing = ไม่พบไฟล์การตั้งค่า
settings-not-saved = บันทึกไม่ได้: { $error }
settings-refused = เซิร์ฟเวอร์ Gasho ปฏิเสธ
settings-no-answer = ไม่มีคำตอบกลับมา
