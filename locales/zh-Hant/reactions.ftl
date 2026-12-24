# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = 自動化
reactions-automations-list = 所有自動化
reactions-automations-none = 還沒有自動化。在工作階段中提出要求就能建立，例如「PR 收到審查時，執行 /auto-review-triage」。
reactions-with-chrome = 搭配 Chrome
reactions-with-chrome-tip = 啟動的工作階段可以使用 Claude in Chrome
reactions-draft = 草稿（尚未決定什麼時候做什麼）
reactions-conditions = 條件：{ $conditions }
reactions-folder-undecided = 尚未決定
reactions-prompt = 提示詞
reactions-working-server = 工作伺服器
reactions-last-run = 上次執行
reactions-never-ran = 從未執行

## The list of the Reactions

reactions-new = 新增 Reaction
reactions-group-draft = 草稿
reactions-group-enabled = 已啟用
reactions-group-paused = 已暫停
reactions-enabled = 已啟用
reactions-paused = 已暫停
reactions-none-yet = 還沒有 Reaction
reactions-none-yet-how = 選好表情符號和名稱就能建立，接著在它的對話中決定什麼時候做什麼。
reactions-older-daemon = { $names } 的 gasho-daemon 版本過舊，因此這裡不會顯示其中的自動化。更新 gasho-daemon 後，就會以 Reaction 的形式顯示。

## A Reaction and its conversation

reactions-not-found = 找不到這個 Reaction。它可能已被刪除，或所在的工作伺服器目前離線。
reactions-chat-preparing = 正在準備對話…
reactions-chat-failed = 無法準備對話。
reactions-offline = { $server } 目前離線。恢復連線後，就能從上次的地方繼續對話。
reactions-intro-draft = 在這個對話中決定什麼時候做什麼。例如，你可以寫「4rtofl/Gasho.Epic 的 PR 收到要求變更的審查時，在它的 worktree 中執行 /auto-review-triage」。
reactions-intro = 在這個對話中，你可以變更事件、條件和提示詞，也可以暫停執行。每次執行的結果都會張貼在這裡。
reactions-pause = 暫停
reactions-resume = 恢復
reactions-resume-undecided = 決定好什麼時候做什麼之後，就能啟用
reactions-run-now = 立即執行
reactions-run-undecided = 決定好什麼時候做什麼之後，就能執行
reactions-run-needs-pr = 這個 Reaction 會在 PR 分支的 worktree 中執行，沒有 PR 就無法立即執行
reactions-run-needs-session = 這個 Reaction 會在已停止的工作階段的資料夾中執行，沒有這樣的工作階段就無法立即執行
reactions-edit = 變更名稱和表情符號
reactions-delete-note = 對話也會一併刪除。

## Its dialog

reactions-new-note = 選擇要顯示在側邊欄和清單中的表情符號和名稱。建立後，再到它的對話中決定什麼時候做什麼。
reactions-edit-note = 變更顯示在側邊欄和清單中的表情符號和名稱。
reactions-emoji = 圖示的表情符號
reactions-no-emoji = 不使用表情符號（顯示名稱的首字）
reactions-create = 建立
reactions-creating = 建立中…
reactions-name-empty = 請輸入名稱。
reactions-name-long = 名稱最多 { $max } 個字元。
reactions-name-taken = 這台工作伺服器上已有同名的 Reaction。
reactions-not-created = 無法建立。
reactions-not-run = 無法執行。

## What starts it (src/automation.rs)

reactions-when-review = { $repo } 的 PR 收到審查時
reactions-when-checks = { $repo } 的 PR 完成 CI 時
reactions-when-comment-issue = { $repo } 的 issue 有新留言時
reactions-when-comment-pr = { $repo } 的 PR 有新留言時
reactions-when-comment = { $repo } 的 issue 或 PR 有新留言時
reactions-when-review-request = { $repo } 的 PR 收到審查要求時
reactions-when-days = 每週{ $days } { $time }
reactions-when-every-day = 每天 { $time }
reactions-when-stopped-question = 工作階段因提問而停止時
reactions-when-stopped-ended = 工作階段完成回合時
reactions-when-stopped-either = 工作階段因提問而停止或完成回合時
reactions-when-stopped = 工作階段停止時
reactions-when-unknown = 這個版本的 Gasho 無法讀取的觸發條件
reactions-side-by-side = { $before }、{ $next }
reactions-worktree-of-pr = PR 分支的 worktree
reactions-folder-of-stopped = 已停止的工作階段的資料夾

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = 由 { $author } 審查
reactions-if-approved = 審查結果為核准
reactions-if-changes-requested = 審查結果為要求變更
reactions-if-commented = 審查結果為留言
reactions-if-verdict = 審查結果為 { $state }
reactions-if-body = 內文包含「{ $body }」
reactions-if-success = 檢查通過
reactions-if-failure = 檢查未通過
reactions-if-result = 結果為 { $state }
reactions-if-comment-by = { $author } 的留言
reactions-requested-of = 要求 { $reviewer } 審查
reactions-requested-of-me = 要求你審查
reactions-pr-of = { $author } 的 PR
reactions-if-session-in = { $folder } 中的工作階段
reactions-if-question = 問題包含「{ $body }」
reactions-if-last-reply = 最後的回覆包含「{ $body }」
reactions-if-question-or-reply = 問題或最後的回覆包含「{ $body }」

## The event that ran it

reactions-event-review = 審查
reactions-event-checks = CI 完成
reactions-event-comment = 留言
reactions-event-review-request = 審查要求
reactions-event-question = 工作階段的問題
reactions-event-turn-ended = 回合結束
reactions-event-stopped = 工作階段停止
reactions-event-schedule = 排程：{ $time }
reactions-event-manual = 手動執行
reactions-event = { $kind }：{ $what }
reactions-event-detail = { $event }（{ $detail }）
reactions-verdict-approved = 核准
reactions-verdict-changes-requested = 要求變更
reactions-verdict-commented = 留言
reactions-result-success = 通過
reactions-result-failure = 未通過

## What came of a run

reactions-skipped-no-worktree = 沒有 worktree，因此略過
reactions-skipped-daily-limit = 已達每日上限，因此略過
reactions-not-started = 無法啟動
reactions-running = 執行中
reactions-no-reply = 沒有回覆文字
reactions-open-session = 開啟工作階段
reactions-session-ended = 工作階段已結束

## The records of the runs

reactions-history = 執行記錄
reactions-history-note = Reaction 每次執行時做了什麼
reactions-filter-automations = 依名稱或事件篩選自動化
reactions-filter = 依名稱或事件篩選 Reaction
reactions-runs = { $count } 次執行
reactions-no-runs = 還沒有執行記錄。
reactions-runs-shown = 顯示 { $total } 筆中的 { $shown } 筆
reactions-runs-more = 再顯示 { $count } 筆
reactions-column-time = 時間
reactions-column-automation = 自動化
reactions-column-event = 事件
reactions-column-result = 結果
reactions-sort-none = 排序：預設順序
reactions-sort-time = 排序：時間
reactions-sort-automation = 排序：自動化
reactions-sort-reaction = 排序：Reaction
reactions-name-deleted = { $name }（已刪除）
reactions-history-not-loaded = 無法載入執行記錄。
reactions-history-failed = { $server }：{ $why }

## A post in its conversation

reactions-post-event = 事件：
reactions-post-skipped = 已略過
reactions-post-done = 已完成
reactions-post-working = 工作中…
reactions-post-no-reply = 沒有回覆文字。
