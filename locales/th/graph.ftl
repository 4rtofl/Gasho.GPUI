# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = กราฟแบรนช์
graph-branches-not-kept = บันทึกการเปิดปิดรายการแบรนช์ไม่ได้ { $error }

## The folder as it is now, under the title

graph-detached = ไม่ได้อยู่ในแบรนช์ใด (detached HEAD)
graph-read-at = โหลดเมื่อ { $time }
graph-changes = การเปลี่ยนแปลงที่ยังไม่ได้คอมมิต: { $changes }
graph-staged = stage แล้ว { $count }
graph-unstaged = ยังไม่ stage { $count }
graph-untracked = ยังไม่ติดตาม { $count }
graph-no-changes = ไม่มีการเปลี่ยนแปลงที่ยังไม่ได้คอมมิต

## Branches

graph-branches = แบรนช์ ({ $count })
graph-checked-out = เช็กเอาต์อยู่
graph-open-on-github = เปิดใน GitHub
graph-no-upstream = ไม่มี upstream
graph-upstream-gone = upstream ถูกลบแล้ว
graph-upstream-gone-tip = { $upstream } ถูกลบแล้ว
graph-in-sync = ตรงกัน
graph-in-sync-tip = ตรงกับ { $upstream }
graph-ahead = มี { $count } คอมมิตที่ยังไม่ได้ push ไปที่ { $upstream }
graph-behind = มี { $count } คอมมิตใน { $upstream } ที่ยังไม่ได้ดึงมา

## Commits

graph-commits = คอมมิต
graph-no-commits = ยังไม่มีคอมมิต
graph-truncated = แสดง { $count } รายการล่าสุด
graph-open-commit = เปิดคอมมิตใน GitHub
graph-head-detached = HEAD (ไม่ได้อยู่ในแบรนช์ใด)
graph-ref-checked-out = { $name } (เช็กเอาต์อยู่)
graph-ref-synced = { $name } · คอมมิตเดียวกับ { $upstream }
graph-ref-checked-out-synced = { $name } (เช็กเอาต์อยู่) · คอมมิตเดียวกับ { $upstream }
graph-ref-remote = { $name } (รีโมต)
graph-ref-tag = แท็ก { $name }
