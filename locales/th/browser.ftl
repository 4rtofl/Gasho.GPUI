# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = เปิด IntegratedBrowser
browser-close = ปิด IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = แท็บใหม่
browser-close-tab = ปิดแท็บ
browser-widen = ขยายทับบทสนทนา
browser-put-beside = วางกลับข้างบทสนทนา
browser-go-forward = ไปข้างหน้า
browser-stop-loading = หยุด
browser-more-actions = เพิ่มเติม
browser-address-hint = URL หรือหมายเลขพอร์ต

## The menu

browser-page-width = ความกว้างของหน้า
browser-width-of-panel = ความกว้างของแผง
browser-width-of-tablet = แท็บเล็ต
browser-width-of-phone = โทรศัพท์
browser-open-in-default = เปิดในเบราว์เซอร์เริ่มต้น
browser-clear-site-data = ลบคุกกี้และข้อมูลที่บันทึกไว้

## The pages offered

browser-ports = พอร์ตที่ใช้อยู่
browser-ports-of = พอร์ตที่ใช้อยู่ใน { $server }
browser-recent-pages = หน้าล่าสุด

## Why there is no page

browser-starting = กำลังเปิดเบราว์เซอร์…
browser-not-opened = เปิดเบราว์เซอร์ไม่ได้
browser-no-chromium = ไม่มี Chromium
browser-needs-chromium = หากต้องการใช้เบราว์เซอร์ ต้องดาวน์โหลด Chromium ลงใน { $server }
browser-fetch-chromium = ดาวน์โหลด Chromium
browser-fetching-chromium = กำลังดาวน์โหลด Chromium
browser-unreachable = เชื่อมต่อกับ { $place } ไม่ได้
browser-port-unused = ไม่มีโปรแกรมใน { $server } ที่รอการเชื่อมต่อที่พอร์ตนี้
browser-open-place = เปิด { $place }
browser-reconnecting = กำลังเชื่อมต่อกับเซิร์ฟเวอร์ Gasho อีกครั้ง…
browser-server-unknown = ไม่มีข้อมูลของเครื่องรันงานนี้
browser-old-daemon = gasho-daemon ในเครื่องรันงานนี้เก่าเกินไป จึงเปิดเบราว์เซอร์ไม่ได้ โปรดอัปเดต gasho-daemon
browser-session-gone = เซสชันนี้ไม่อยู่ในเครื่องรันงาน

## Errors

browser-only-web = เปิดได้เฉพาะที่อยู่ http และ https
browser-address-unreadable = อ่านที่อยู่นี้ไม่ได้
browser-address-too-long = ที่อยู่นี้ยาวเกินไป
browser-not-copied = คัดลอกไม่ได้ { $error }
browser-copied-in-part = ข้อความที่เลือกยาว จึงคัดลอกเฉพาะ 100,000 อักขระแรก
browser-paste-too-long = ข้อความที่จะวางยาวเกินไป (ไม่เกิน 64 KB)

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = แสดงเฉพาะ { $count } รายการแรก

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = เพิ่มคอมเมนต์
browser-comment-end = เสร็จสิ้น (Esc)
browser-comment-hint = เขียนคอมเมนต์
browser-comment-post-now = โพสต์ทันที
browser-comment-post = โพสต์
browser-comment-put = เพิ่ม
browser-comment-delete = ลบ
browser-comment-maybe-sent = อาจยังไม่ได้ส่ง
browser-comments-show = แสดงรายการคอมเมนต์
browser-comments-hide = ปิดรายการคอมเมนต์
browser-comments-post-all = โพสต์คอมเมนต์ทั้งหมด
browser-comments-post-all-now = โพสต์ทั้งหมด
browser-comments-count = { $count } คอมเมนต์
browser-comments-none = ไม่มีคอมเมนต์
browser-comments-not-sent = ส่งคอมเมนต์ไม่ได้
browser-comments-not-sent-why = ส่งคอมเมนต์ไม่ได้ { $why }
browser-session-takes-none = ตอนนี้ส่งไปยังเซสชันนี้ไม่ได้
browser-comments-answer-first = โปรดตอบคำถามหรือคำขอสิทธิ์ก่อน แล้วจึงโพสต์
browser-comments-too-long = ส่งได้ครั้งละไม่เกิน { $max } อักขระ โปรดลดจำนวนคอมเมนต์หรือเขียนให้สั้นลง
browser-comment-post-now-not-kept = บันทึกการตั้งค่า “โพสต์ทันที” ไม่ได้ { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = แนบภาพหน้าจอในบทสนทนา
browser-console-attach = แนบในบทสนทนา
browser-console-errors = คอนโซล (ข้อผิดพลาด { $count } รายการ)
browser-console-empty = ยังไม่มีอะไร

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = ลบคุกกี้และข้อมูลที่บันทึกไว้ไหม
browser-data-note = คุณจะออกจากระบบของเว็บไซต์ที่เปิดในเบราว์เซอร์ของ “{ $session }”
browser-data-clear-now = ลบ
browser-data-clearing = กำลังลบ…
browser-data-not-open = เบราว์เซอร์ไม่ได้เปิดอยู่
