# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = แชทใหม่
chat-today = วันนี้
chat-yesterday = เมื่อวาน
chat-earlier = ก่อนหน้านี้
chat-none = ยังไม่มีแชท
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = หน้าจอในตัวของ Just Chat ใช้ไม่ได้
chat-connecting = กำลังรอเชื่อมต่อกับเซิร์ฟเวอร์ Gasho…
chat-missing = ไม่พบแชทนี้ อาจถูกลบไปแล้ว หรือเครื่องรันงานของแชทนี้ออฟไลน์อยู่

## The first screen of a new chat

chat-start-with = แชทกับ { $agent }
chat-starting = กำลังเริ่ม…
chat-runs-on = รันใน { $server } ·{ " " }
chat-change-server = เปลี่ยนในการตั้งค่า

## The chat open

chat-saving-name = กำลังบันทึก…
chat-rename-tip = เปลี่ยนชื่อ
chat-delete-ends = เซสชันจะสิ้นสุดด้วย
chat-offline = { $server } ออฟไลน์อยู่ คุยต่อจากเดิมได้เมื่อกลับมาเชื่อมต่อ
chat-not-started = เซสชันของแชทนี้ยังไม่เริ่ม
chat-start = เริ่ม
chat-not-reopened = เปิดบทสนทนาของแชทนี้อีกครั้งไม่ได้
chat-open-again = ลองอีกครั้ง
chat-start-another = เริ่มแชทใหม่
chat-waiting-session = กำลังรอเซสชัน…
chat-reopening = กำลังเปิดบทสนทนาอีกครั้ง…
chat-keep-session = บันทึกเซสชันลงในรายการ

## Why no chat can be started

chat-server-outdated = gasho-daemon ใน { $server } เริ่มแชทไม่ได้ โปรดอัปเดต gasho-daemon
chat-server-part-stopped = Just Chat ไม่ได้ทำงานใน { $server }
chat-open-plugins = เปิดหน้าปลั๊กอิน
chat-server-cannot = เริ่มแชทในเครื่องรันงานนี้ไม่ได้
chat-no-server = ไม่มีเครื่องรันงานที่เริ่มแชทได้ โปรดอัปเดตเป็น gasho-daemon ที่รองรับแชท
chat-daemon-cannot = gasho-daemon นี้เริ่มแชทไม่ได้
chat-part-stopped = ส่วน daemon ของ Just Chat ไม่ได้ทำงาน
chat-agent-outdated = gasho-daemon ในเครื่องรันงานนี้ เริ่มเอเจนต์นี้ไม่ได้
chat-agent-not-installed = ยังไม่ได้ติดตั้งในเครื่องรันงานนี้
chat-agent-logged-out = ต้องเข้าสู่ระบบ
chat-agent-cannot = เริ่มในเครื่องรันงานนี้ไม่ได้
chat-agent-no-chats = gasho-daemon ในเครื่องรันงานนี้ ไม่รองรับการแชทกับเอเจนต์นี้

## What went wrong

chat-unknown-reason = ไม่ทราบสาเหตุ
chat-no-session-id = ไม่ได้รับ ID ของเซสชันกลับมา
chat-session-missing = ไม่พบเซสชันที่ทำต่อ
chat-session-ended = เซสชันของแชทสิ้นสุดแล้ว
chat-session-not-ended = สิ้นสุดเซสชันไม่ได้: { $error }
chat-session-not-kept = บันทึกเซสชันลงในรายการแชทไม่ได้: { $error }
chat-launched-not-kept = เริ่มเซสชันแล้ว แต่บันทึกลงในรายการแชทไม่ได้: { $error }
chat-resumed-not-kept = ทำบทสนทนาต่อแล้ว แต่บันทึกลงในรายการแชทไม่ได้: { $error }
chat-setting-not-kept = บันทึกไม่ได้: { $why }
chat-value-not-saved = บันทึกค่าไม่ได้
chat-answer-unread = อ่านการตอบกลับของ Just Chat ไม่ได้ { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = สร้างแชท
chat-log-attach = บันทึกเซสชันของแชท
chat-log-rename = เปลี่ยนชื่อแชท
chat-log-delete = ลบแชท

## Just Chat's settings

chat-settings-server = เครื่องรันงาน
chat-settings-server-note = แชทใหม่จะเริ่มในเครื่องรันงานนี้ แชทที่มีอยู่จะรันต่อ ในเครื่องรันงานที่สร้างแชทนั้น
chat-settings-offline = { $server } (ออฟไลน์)
