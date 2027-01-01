# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = หน้าแรก
sidebar-devices = อุปกรณ์
sidebar-devices-update = อัปเดต
sidebar-plugins = ปลั๊กอิน
sidebar-automations = งานอัตโนมัติ
sidebar-more = เครื่องมือเพิ่มเติม
sidebar-more-plugin = ปลั๊กอิน { $name }
sidebar-more-settings = ปรับแต่งแถบข้าง
sidebar-settings = การตั้งค่า
sidebar-accounts = บัญชี
sidebar-accounts-login = เข้าสู่ระบบ
sidebar-mark-updates = มีอัปเดต { $count } รายการ
sidebar-mark-notices = มีการแจ้งเตือน { $count } รายการ
sidebar-mark-update = มีอัปเดต
sidebar-reconnecting = กำลังเชื่อมต่อใหม่…

## The Reactions

sidebar-reactions-none = ยังไม่มี Reaction
sidebar-reactions-unfold = ขยาย
sidebar-reactions-fold = ยุบ
sidebar-reactions-by-run = รันล่าสุดก่อน
sidebar-reactions-not-run = ยังไม่เคยรัน

## The list of worktrees

sidebar-worktrees = Worktree
sidebar-worktrees-of = Worktree · { $repos }
sidebar-clone = โคลนรีโพ
sidebar-order-reset = คืนลำดับตามการใช้งานล่าสุด
sidebar-list-not-started = ยังไม่ได้เริ่ม
sidebar-list-not-shown = แสดง worktree แทน เพราะแสดงรายการของ { $plugin } ไม่ได้ (ดูสาเหตุได้ในหน้าจอของปลั๊กอิน)
sidebar-list-trouble = รายการเซสชันในแถบข้าง: { $why }
sidebar-worktree-deleting = กำลังลบ
sidebar-worktree-waiting = รอคุณ
sidebar-worktree-unfold = ขยาย
sidebar-worktree-fold = ยุบ
sidebar-worktree-branch = แบรนช์ { $branch }
sidebar-worktree-folder = โฟลเดอร์ { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = กรองตามรีโพ
sidebar-filter-grouping = จัดกลุ่มตาม
sidebar-filter-flat = ไม่จัดกลุ่ม
sidebar-filter-by-repo = รีโพ
sidebar-filter-by-status = กำลังทำงานหรือว่างอยู่
sidebar-filter-by-hand = สถานะที่กำหนดเอง
sidebar-filter-view = มุมมอง
sidebar-filter-nest = ซ้อน worktree เป็นชั้น
sidebar-filter-manage = เพิ่มหรือนำรีโพออก…
sidebar-filter-button = กรองและจัดกลุ่ม
sidebar-filter-button-on = กรองและจัดกลุ่ม ({ $states })
sidebar-filter-on-repos = กรอง: { $repos }
sidebar-filter-on-grouping = จัดกลุ่มตาม: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = รอคุณตอบ
sidebar-group-waiting-tip = worktree ที่มีเซสชันรอให้คุณตอบคำขอสิทธิ์หรือคำถาม หรืออนุมัติแผน
sidebar-group-busy = กำลังทำงาน
sidebar-group-busy-tip = worktree ที่มีเซสชันซึ่ง Claude กำลังทำงาน
sidebar-group-idle = ว่างอยู่
sidebar-group-idle-tip = worktree ที่ Claude พร้อมรับพรอมต์ถัดไป
sidebar-group-offline-tip = worktree ที่มีเซสชัน ในเครื่องรันงานที่ไม่ได้เชื่อมต่อ
sidebar-group-none = ไม่มีเซสชัน
sidebar-group-none-tip = worktree ที่ไม่มีเซสชัน (ทั้งที่เซสชันสิ้นสุดแล้ว และของรีโพที่เพิ่มไว้ รวมถึง worktree ในเครื่องรันงานที่ไม่ได้เชื่อมต่อ)
sidebar-group-other = อื่นๆ
sidebar-group-outside = นอกรีโพ
sidebar-group-outside-tip = { $machine } · โฟลเดอร์นอกรีโพ
sidebar-group-folder-unknown = ไม่ทราบโฟลเดอร์
sidebar-group-waiting-count = รอ { $count }

## Starting a session from a heading

sidebar-launch-in = เริ่มเซสชันใหม่ใน { $group }
sidebar-launch-with-agent = เลือกเอเจนต์แล้วเริ่ม
sidebar-launch-with-account = เลือกเอเจนต์และบัญชีแล้วเริ่ม
sidebar-launch-failed = เริ่มเซสชันไม่ได้

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = กำลังทำต่อ
sidebar-state-waiting = รอคุณตอบ
sidebar-state-failed = ข้อผิดพลาด
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = อีก { $count } รายการ

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = ป้อนชื่อ
sidebar-name-too-long = ชื่อยาวได้ไม่เกิน { $count } อักขระ
sidebar-name-control = ชื่อต้องไม่มีการขึ้นบรรทัดใหม่ หรืออักขระควบคุม
sidebar-delete-outside = ลบโฟลเดอร์ที่อยู่นอกรีโพ Git จาก Gasho ไม่ได้
sidebar-delete-main = ลบ worktree หลักของรีโพ (โฟลเดอร์ของรีโพเอง) ไม่ได้
sidebar-delete-outdated = gasho-daemon ใน { $machine } เก่าเกินไป จึงลบ worktree ไม่ได้ โปรดอัปเดต gasho-daemon
sidebar-remove-outdated = gasho-daemon ใน { $machine } เก่าเกินไป จึงนำรีโพออกไม่ได้ โปรดอัปเดต gasho-daemon
sidebar-remove-not-added = ยังไม่ได้เพิ่มรีโพนี้ใน { $machine }
