# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = ดู
senju-level-operate = ควบคุม
senju-level-use = ใช้
senju-level-view-note = จับภาพหน้าจอ และซูมดู
senju-level-operate-note = คลิก พิมพ์ เลื่อน และอื่นๆ (รวมการดูด้วย)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = สิทธิ์ใช้หน้าจอ
senju-ask-view = ดูหน้าจอของ { $device }
senju-ask-operate = ควบคุมหน้าจอของ { $device }
senju-ask-use = ใช้หน้าจอของ { $device }
senju-ask-operate-note = การควบคุมรวมการดูด้วย
senju-ask-held = ตอนนี้ “{ $session }” ควบคุมอยู่ ถ้าย้ายมาที่เซสชันนี้ เซสชันนั้นจะควบคุมไม่ได้อีก
senju-answer-once = ครั้งนี้เท่านั้น
senju-answer-once-tip = อนุญาตเฉพาะครั้งนี้ครั้งเดียว
senju-answer-session = ตลอดเซสชันนี้
senju-answer-session-view-tip = ดูหน้าจอได้จนกว่าเซสชันนี้จะสิ้นสุด
senju-answer-session-operate-tip = ควบคุมหน้าจอได้จนกว่าเซสชันนี้จะสิ้นสุด
senju-answer-session-use-tip = ใช้หน้าจอได้จนกว่าเซสชันนี้จะสิ้นสุด
senju-answer-move = ย้ายมาที่เซสชันนี้
senju-answer-move-tip = ย้ายสิทธิ์ควบคุมมาที่เซสชันนี้
senju-ask-refuse = ปฏิเสธ
senju-ask-refuse-tip = ปฏิเสธ และไม่ถามอีกในเซสชันนี้ ข้อความที่เขียนไว้จะส่งถึง { $agent }

## What a session is allowed, on its card on the home

senju-revoke = เพิกถอน
senju-grant = อนุญาตให้ใช้หน้าจอ
senju-not-revoked = เพิกถอนไม่ได้
senju-connection-lost = การเชื่อมต่อขาดหาย จึงไม่ทราบผลลัพธ์

## The dialog that allows a session a screen

senju-grant-heading = อนุญาตให้ใช้หน้าจอ
senju-grant-note = ให้เซสชันนี้ใช้หน้าจอของอุปกรณ์ที่เลือก จนกว่าเซสชันจะสิ้นสุด เพิกถอนได้ทุกเมื่อจากการ์ดของเซสชัน
senju-grant-device = อุปกรณ์
senju-grant-no-device = ไม่มีอุปกรณ์ที่มี Senju
senju-grant-device-off = อุปกรณ์นี้ตั้งค่าเป็น “{ $policy }”
senju-grant-level = สิ่งที่ทำได้
senju-grant-moves = ตอนนี้ “{ $session }” ควบคุมอยู่ ถ้าอนุญาต สิทธิ์ควบคุมจะย้ายมาที่เซสชันนี้
senju-grant-confirm = อนุญาต
senju-grant-move = ย้ายจาก { $session }
senju-not-granted = อนุญาตไม่ได้

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = หยุดอยู่
senju-needs-human = ต้องไปดำเนินการที่อุปกรณ์
senju-stopped-note = สวิตช์หยุดเปิดอยู่ การเรียกเครื่องมือหน้าจอทั้งหมด จะถูกปฏิเสธ และสิทธิ์ที่อนุญาตไว้ถูกล้างแล้ว
senju-operator = เซสชันที่ควบคุมอยู่: { $session }
senju-policy-heading = สิ่งที่อนุญาตให้เซสชันทำ
senju-policy-off = ไม่อนุญาต
senju-policy-off-note = ไม่มีเซสชันใดใช้ได้ และจะไม่ถาม
senju-policy-ask = ถามเสมอ
senju-policy-ask-note = ถามทุกเซสชัน ทั้งการดูและการควบคุม
senju-policy-view = อนุญาตให้ดู
senju-policy-view-note = ดูได้โดยไม่ถาม แต่จะถามก่อนควบคุม
senju-policy-operate = อนุญาตให้ควบคุม
senju-policy-operate-note = ทั้งดูและควบคุมได้โดยไม่ถาม
