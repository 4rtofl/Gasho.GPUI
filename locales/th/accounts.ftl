# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = บัญชี
accounts-note = บัญชีในเครื่องรันงานแต่ละเครื่อง ได้แก่ Claude Code, Codex, Antigravity และการเชื่อมต่อ API
accounts-note-two-agents = บัญชี Claude Code และ Codex ในเครื่องรันงานแต่ละเครื่อง
accounts-no-machines = ยังไม่มีเครื่องรันงาน
accounts-awaiting-machines = กำลังรอรายการเครื่องรันงาน…
accounts-no-agents = ไม่พบ Claude Code หรือ Codex
accounts-agents-untold = gasho-daemon นี้ไม่ได้แจ้งสถานะของเอเจนต์
accounts-daemon-too-old = gasho-daemon นี้ไม่รองรับการเข้าสู่ระบบ และการสลับบัญชีจากหน้านี้ อัปเดตแล้วจะใช้ได้
accounts-log-in-by-command = รันคำสั่งนี้ในเครื่องรันงาน เพื่อเข้าสู่ระบบ
accounts-none = ไม่มีบัญชี
accounts-none-add = ไม่มีบัญชี กด + เพื่อเพิ่ม

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = การเชื่อมต่อ API
accounts-how-claude = เข้าสู่ระบบในเบราว์เซอร์ แล้ววางรหัส
accounts-how-codex = ป้อนรหัสอุปกรณ์ในเบราว์เซอร์
accounts-how-antigravity = เข้าสู่ระบบด้วย Google แล้ววางรหัส
accounts-how-api = ลงทะเบียนด้วย URL โมเดล และคีย์ API

## An account

accounts-home = บัญชีเดิมในเครื่องนี้
accounts-no-address = บัญชีที่ไม่ทราบอีเมล
accounts-this-one = บัญชีนี้
accounts-state-ready = พร้อมใช้
accounts-state-logged-out = ยังไม่ได้เข้าสู่ระบบ
accounts-state-unchecked = ตรวจสอบสถานะไม่ได้
accounts-state-unknown = ไม่ทราบสถานะ
accounts-no-limits = ไม่ใช่แพ็กเกจ Claude.ai จึงไม่มีขีดจำกัดการใช้งาน
accounts-reading-usage = กำลังโหลดการใช้งาน…

## The buttons of the list

accounts-add = เพิ่มบัญชี
accounts-log-in = เข้าสู่ระบบ
accounts-log-out = ออกจากระบบ
accounts-make-default = ตั้งเป็นค่าเริ่มต้น

## What is asked before it is done

accounts-ask-switch = Codex กำลังทำงานอยู่ { $count } รอบ การสลับบัญชีจะรีสตาร์ต Codex และหยุดรอบเหล่านั้น สลับเลยไหม
accounts-ask-log-out = ออกจากระบบ { $name } ไหม
accounts-ask-log-out-default = ออกจากระบบ { $name } ไหม นี่คือบัญชีเริ่มต้น เมื่อออกแล้ว จะกลับไปใช้บัญชีเดิมในเครื่องนี้ เป็นค่าเริ่มต้น
accounts-ask-log-out-of = ออกจากระบบ { $name } ของ { $provider } ไหม
accounts-ask-log-out-in-use = เซสชันด้านล่างกำลังใช้ { $name } อยู่ ถ้าออกจากระบบ เซสชันเหล่านี้จะใช้บัญชีนี้ต่อไม่ได้ ออกจากระบบเลยไหม
accounts-ask-remove-api = นำการเชื่อมต่อ API “{ $name }” ออกไหม คีย์จะถูกลบจากเครื่องนี้ด้วย
accounts-ask-remove-api-in-use = เซสชันด้านล่างกำลังใช้การเชื่อมต่อ API “{ $name }” อยู่ ถ้านำออก เซสชันเหล่านี้จะใช้การเชื่อมต่อนี้ต่อไม่ได้ นำออกเลยไหม
accounts-switch-now = หยุดแล้วสลับ
accounts-log-out-now = ออกจากระบบ
accounts-remove-now = นำออก

## What was done, under the accounts

accounts-logged-in = เข้าสู่ระบบแล้ว
accounts-logged-out = ออกจากระบบ { $name } แล้ว
accounts-removed = นำ { $name } ออกแล้ว
accounts-added = เพิ่ม { $name } แล้ว
accounts-cvp-on = เปิดใช้ CVP ของ { $name } แล้ว เซสชัน Opus, Sonnet และ Mythos ของบัญชีนี้ จะแสดง “CVP” ข้างชื่อโมเดล
accounts-cvp-off = ปิดใช้ CVP ของ { $name } แล้ว
accounts-switched = สลับไปใช้ { $name } แล้ว เซสชันใหม่จะใช้บัญชีนี้
accounts-switched-stopped = สลับไปใช้ { $name } แล้ว หยุดรอบของ Codex ไป { $count } รอบ
accounts-default-set = ตั้ง { $name } เป็นค่าเริ่มต้นของ { $provider } แล้ว เซสชันใหม่จะใช้บัญชีนี้
accounts-default-set-stopped = ตั้ง { $name } เป็นค่าเริ่มต้นของ { $provider } แล้ว หยุดรอบของ Codex ไป { $count } รอบ
accounts-failed = ทำไม่สำเร็จ

## A login under way

accounts-open-login-page = เปิดหน้าเข้าสู่ระบบ
accounts-copy-url = คัดลอก URL
accounts-login-page = 1. เปิดหน้าเข้าสู่ระบบ แล้วเข้าสู่ระบบ
accounts-login-enter-code = 2. ป้อนรหัสนี้ในหน้านั้น
accounts-login-paste-code = 2. วางรหัสที่หน้านั้นแสดง หลังจากเข้าสู่ระบบ
accounts-code = รหัส
accounts-send-code = ส่ง
accounts-login-waiting = กำลังรอให้เข้าสู่ระบบเสร็จ…
accounts-cancel-login = ยกเลิก

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = เพิ่มบัญชี { $provider }
accounts-add-api-title = ลงทะเบียนการเชื่อมต่อ API
accounts-add-saved-on = จะบันทึกไว้ใน { $machine }
accounts-add-done = เพิ่ม { $detail } แล้ว
accounts-step-page = เปิดหน้าเข้าสู่ระบบ แล้วเข้าสู่ระบบ
accounts-step-google = เข้าสู่ระบบด้วยบัญชี Google
accounts-step-enter-code = ป้อนรหัสนี้ในหน้านั้น
accounts-step-paste-code = วางรหัสที่หน้านั้นแสดง หลังจากเข้าสู่ระบบ
accounts-step-paste-code-google = วางรหัสการให้สิทธิ์ที่หน้านั้นแสดง
accounts-step-wait = รอให้เข้าสู่ระบบเสร็จ
accounts-login-starting = กำลังเริ่มเข้าสู่ระบบ…
accounts-login-again = เริ่มใหม่
accounts-login-not-started = เริ่มเข้าสู่ระบบไม่ได้
accounts-code-refused = รหัสใช้ไม่ได้

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL ของ API ที่เข้ากันได้กับ Anthropic
accounts-api-model = ชื่อโมเดล
accounts-api-context = บริบท (ไม่บังคับ)
accounts-api-key = คีย์ API
accounts-api-key-note = บันทึกไว้ในเครื่องรันงานนี้เท่านั้น เซิร์ฟเวอร์ Gasho จะไม่เก็บไว้
accounts-api-key-show = แสดงคีย์
accounts-api-key-hide = ซ่อนคีย์
accounts-api-name-wrong = ชื่อต้องมี 1–{ $max } อักขระ และไม่มีอักขระควบคุม
accounts-api-model-wrong = ชื่อโมเดลต้องมี 1–{ $max } อักขระ และไม่มีอักขระควบคุม
accounts-api-context-wrong = บริบทต้องมี 1–{ $max } โทเค็น
accounts-api-key-wrong = คีย์ API ต้องเป็นบรรทัดเดียว ยาว 1–{ $max } ไบต์ และไม่มีช่องว่างหรืออักขระควบคุม
accounts-api-url-wrong = URL ไม่ถูกต้อง
accounts-api-url-scheme = URL ต้องขึ้นต้นด้วย https:// หรือ http://
accounts-api-url-login = URL ต้องไม่มีชื่อผู้ใช้หรือรหัสผ่าน
accounts-api-url-far = URL แบบ http ใช้ได้เฉพาะกับเครื่องนี้ ที่อยู่ส่วนตัว หรือที่อยู่ของ Tailscale กรณีอื่นให้ใช้ https

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = สลับบัญชี
accounts-switch-about = พักเซสชันนี้ แล้วทำบทสนทนาเดิมต่อด้วยบัญชีที่เลือก แคชของพรอมต์จะหายไป คำตอบถัดไปจึงช้าลง และนับเป็นการใช้งานมากกว่าปกติ
accounts-switch-about-paused = เซสชันนี้พักไว้อยู่ เมื่อทำต่อครั้งหน้า จะใช้บัญชีที่เลือก
accounts-switch-current = บัญชีปัจจุบัน: { $name }
accounts-switch-run = สลับ
accounts-switch-running = กำลังสลับ…
accounts-switch-failed = สลับบัญชีไม่ได้
accounts-switch-not-claude = สลับบัญชีได้เฉพาะเซสชันของ Claude Code
accounts-switch-api-stays = บทสนทนาที่ใช้การเชื่อมต่อ API สลับไปใช้บัญชีอื่นไม่ได้ (เพื่อไม่ให้เนื้อหาถูกส่งไปยังบริการอื่น)
accounts-switch-in-turn = สลับบัญชีระหว่างที่ทำงานอยู่ไม่ได้ ให้สลับเมื่อเซสชันพร้อมรับคำสั่ง
accounts-switch-input-waits = มีพรอมต์ที่รอคิวส่งอยู่ ให้สลับเมื่อส่งแล้ว และเซสชันพร้อมรับคำสั่ง
accounts-switch-background = มีงานเบื้องหลังรันอยู่ ให้สลับเมื่องานเสร็จ หรือหยุดงานก่อน
accounts-switch-no-target = ไม่มีบัญชีให้สลับ เข้าสู่ระบบได้ในหน้าบัญชี
