# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Đồ thị nhánh
graph-branches-not-kept = Không thể lưu trạng thái đóng/mở của danh sách nhánh. { $error }

## The folder as it is now, under the title

graph-detached = Không ở nhánh nào (detached HEAD)
graph-read-at = Đã tải lúc { $time }
graph-changes = Thay đổi chưa commit: { $changes }
graph-staged = { $count } đã stage
graph-unstaged = { $count } chưa stage
graph-untracked = { $count } chưa theo dõi
graph-no-changes = Không có thay đổi chưa commit

## Branches

graph-branches = Nhánh ({ $count })
graph-checked-out = Đang checkout
graph-open-on-github = Mở trên GitHub
graph-no-upstream = Không có upstream
graph-upstream-gone = Upstream đã bị xóa
graph-upstream-gone-tip = { $upstream } đã bị xóa
graph-in-sync = Đã đồng bộ
graph-in-sync-tip = Giống { $upstream }
graph-ahead = { $count } commit chưa push lên { $upstream }
graph-behind = { $count } commit trên { $upstream } chưa pull về

## Commits

graph-commits = Commit
graph-no-commits = Chưa có commit nào.
graph-truncated = Đang hiển thị { $count } commit mới nhất.
graph-open-commit = Mở commit trên GitHub
graph-head-detached = HEAD (không ở nhánh nào)
graph-ref-checked-out = { $name } (đang checkout)
graph-ref-synced = { $name }. Cùng commit với { $upstream }
graph-ref-checked-out-synced = { $name } (đang checkout). Cùng commit với { $upstream }
graph-ref-remote = { $name } (remote)
graph-ref-tag = Tag { $name }
