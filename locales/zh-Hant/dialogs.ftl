# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

dialogs-daemon-too-old = 將 { $name } 的 gasho-daemon 更新到 0.9.0 以上的版本即可使用。
dialogs-working-server = 工作伺服器
dialogs-sessions = { $count } 個工作階段
dialogs-rename-run = 重新命名
dialogs-renaming = 重新命名中…
dialogs-not-renamed = 無法重新命名
dialogs-not-deleted = 無法刪除
dialogs-not-removed = 「{ $name }」：{ $error }
dialogs-session-gone = 找不到工作階段

## Registering repositories

dialogs-repos-title = 新增或移除存放庫
dialogs-repos-note = 即使在 Gasho 中沒有對話，你新增的存放庫的 worktree 也會顯示在側邊欄。每台工作伺服器各有自己的存放庫。
dialogs-repos-no-server = 沒有工作伺服器。
dialogs-repos-old = 這台工作伺服器的 gasho-daemon 版本過舊，無法新增存放庫。請更新 gasho-daemon。
dialogs-repos-offline = 恢復連線後，你新增的存放庫會顯示在這裡。
dialogs-repos-none = 還沒有新增存放庫。
dialogs-repos-worktrees = { $count } 個 worktree
dialogs-repos-unregister = 移除
dialogs-repos-unregistering = 移除中…
dialogs-repos-not-unregistered = 無法移除。
dialogs-repos-offered = 可以新增的存放庫
dialogs-repos-search = 依存放庫的名稱或路徑篩選
dialogs-repos-no-match = 沒有符合的存放庫。
dialogs-repos-offers-old = 這台工作伺服器的 gasho-daemon 版本過舊，無法列出建議的存放庫。更新 gasho-daemon 後就會顯示。
dialogs-repos-none-trusted = Claude Code 信任的資料夾中沒有 Git 存放庫。
dialogs-repos-all-registered = Claude Code 信任的資料夾中的存放庫都已新增。
dialogs-repos-other-folder = 新增未列出的資料夾（如果是 worktree，或放有多個 worktree 的資料夾，會新增它們所屬的存放庫）
dialogs-repos-register = 新增
dialogs-repos-not-absolute = 請輸入資料夾的絕對路徑。
dialogs-repos-registered = 已新增 { $path }
dialogs-repos-not-registered = 無法新增。

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = 要移除這個存放庫嗎？
dialogs-repo-unregister-does = 將 { $name } 從 { $server } 的存放庫清單中移除。不會刪除資料夾和檔案。
dialogs-repo-unregister-staying = 有工作階段的 { $count } 個 worktree（{ $sessions }）在移除後仍會留在清單中。
dialogs-repo-unregister-leaving = 沒有工作階段的 { $count } 個 worktree 會從清單中消失。
dialogs-repo-unregister-run = 移除
dialogs-repo-unregister-running = 移除中…
dialogs-repo-unregister-failed = 無法移除存放庫。

## Naming a worktree, and several at once

dialogs-worktree-name-note = 側邊欄會以這個名稱取代分支名稱，所有裝置都會顯示相同的名稱。清除名稱後，會恢復顯示分支名稱。
dialogs-worktree-name-clear = 清除名稱
dialogs-worktree-names-title = 重新命名 { $count } 個 worktree
dialogs-worktree-names-note = 將目前名稱（沒有名稱時則為分支名稱）中符合「尋找」的文字，全部換成「取代為」的文字。
dialogs-worktree-names-search = 尋找
dialogs-worktree-names-replace = 取代為
dialogs-worktree-names-cleared = { $branch }（清除名稱）
dialogs-worktree-names-unchanged = 沒有變更
dialogs-worktree-names-run = 重新命名 { $count } 個

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = 要刪除這個 worktree 嗎？
dialogs-worktree-remove-does = 會刪除磁碟上的檔案（git worktree remove）。
dialogs-worktree-remove-ends = 會結束 worktree 中的 { $count } 個工作階段，並刪除磁碟上的檔案（git worktree remove）。
dialogs-worktree-remove-ends-claude = 會結束 worktree 中 { $count } 個工作階段的 Claude Code，並刪除磁碟上的檔案（git worktree remove）。
dialogs-worktree-remove-stops = 仍在工作中的工作階段會中途停止。
dialogs-worktree-remove-kept = 對話會保留在 { $server } 上。
dialogs-worktree-remove-branch = 一併刪除本機分支 { $branch }
dialogs-worktree-remove-forced = 捨棄變更並刪除
dialogs-worktree-no-branch = （無）
dialogs-changes-uncommitted = { $count } 個未 commit 的變更
dialogs-changes-unpushed = { $count } 個未 push 的 commit
dialogs-worktree-kept = 因為有 { $changes }，所以沒有刪除。如果刪除，這些內容就會遺失。
dialogs-worktree-removing = 正在刪除。
dialogs-worktree-server-gone = 所在的工作伺服器已不在清單中。
dialogs-bulk-remove-title = 要刪除 { $count } 個 worktree 嗎？
dialogs-bulk-remove-kept = 對話會保留在各自的工作伺服器上。
dialogs-bulk-remove-left-out = 不會刪除的 worktree
dialogs-bulk-remove-branches = 一併刪除各自的本機分支
dialogs-bulk-remove-has = 有 { $changes }
dialogs-bulk-remove-with-changes = { $count } 個 worktree 因為有未 commit 的變更或未 push 的 commit，所以沒有刪除。如果刪除，這些內容就會遺失。
dialogs-bulk-remove-done = 已刪除
dialogs-bulk-remove-run = 刪除 { $count } 個 worktree
dialogs-bulk-remove-running = 刪除中…（{ $done }/{ $of }）

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = 要將這個 worktree 的對話移到 Gasho 嗎？
dialogs-end-outside-note = 會結束以下對話的 Claude Code。這些對話是在 Gasho 以外（Orca 或終端機）開啟的。
dialogs-end-outside-working = 會結束以下對話的 Claude Code。這些對話是在 Gasho 以外（Orca 或終端機）開啟的。仍在工作中的對話會中途停止。
dialogs-end-outside-kept = 對話會保留在 { $server } 上。你可以從分頁左側的「過去的對話」，在 Gasho 中重新開啟想繼續的對話。
dialogs-end-outside-run = 結束 Claude Code
dialogs-end-outside-running = 結束中…
dialogs-end-outside-failed = 無法結束 Claude Code
dialogs-end-outside-changed = 這些對話或它們的工作狀態已有變動。請確認清單，再按一次「結束 Claude Code」。
dialogs-end-outside-none-left = Gasho 以外已經沒有可以結束的工作階段。
dialogs-end-outside-no-server = 找不到工作伺服器。
dialogs-end-outside-offline = 工作伺服器目前離線。
dialogs-end-outside-old = 這台工作伺服器無法結束 Gasho 以外的工作階段。

## Forking a session

dialogs-fork-title = 分叉
dialogs-fork-note = 在同一個資料夾中啟動新的工作階段，並延續到目前為止的對話。原本的工作階段仍可繼續使用。
dialogs-fork-name = 新工作階段的名稱（也會顯示在官方應用程式中）
dialogs-fork-name-codex = 新工作階段的名稱（也會顯示在 Codex 中）
dialogs-fork-name-of = { $name }（分叉）
dialogs-fork-name-empty = 請輸入名稱。
dialogs-fork-name-long = 名稱最多 60 個字元。
dialogs-fork-name-control = 名稱不能包含換行或控制字元。
dialogs-fork-account-own = { $name }（與原本的工作階段相同）
dialogs-fork-run = 分叉
dialogs-fork-running = 啟動中…
dialogs-fork-failed = 無法分叉工作階段。
dialogs-fork-opened = 已開啟分叉出來的工作階段。

## Renaming a session

dialogs-session-rename-claude = 變更在 Gasho 和官方應用程式中的名稱。會用 /rename 告訴 Claude Code（如果正在工作，會等工作完成後）。
dialogs-session-rename-codex = 變更在 Gasho 和 Codex 中的名稱。
dialogs-session-rename-antigravity = 變更在 Gasho 中的名稱。Antigravity 中的對話標題不會改變。
dialogs-session-rename-qwen = 變更在 Gasho 中的名稱。Qwen Code 中的對話標題不會改變。
dialogs-session-renamed = 已變更名稱。
dialogs-session-not-renamed = 無法變更名稱。

## Deleting a session

dialogs-session-remove-title = 要刪除這個工作階段嗎？
dialogs-session-remove-does = 會將「{ $name }」從 Gasho 的清單中移除。
dialogs-session-remove-does-claude = 會結束「{ $name }」的 Claude Code，並將它從 Gasho 的清單中移除。
dialogs-session-remove-stops = 工作會中途停止。
dialogs-session-remove-unsent = 等待傳送的 { $count } 則訊息不會送出。
dialogs-session-remove-kept = 對話會保留在 { $server } 上。你可以從分頁左側的「過去的對話」重新開啟。
dialogs-session-remove-kept-terminal = 對話會保留在 { $server } 上。你可以在終端機中用 { $command } 重新開啟。
dialogs-session-remove-kept-codex = 對話會保留在 Codex 中。你可以在 { $server } 上用 codex resume 開啟。
dialogs-session-remove-kept-agent = 對話會保留在 { $server } 的 { $agent } 中。你可以從分頁左側的「過去的對話」重新開啟（不含你傳送的圖片）。

## The menus a right click opens

dialogs-menu-rename = 重新命名…
dialogs-menu-delete = 刪除…
dialogs-menu-unregister = 移除…
dialogs-menu-unregister-named = 移除 { $name }…
dialogs-menu-worktrees = 已選取 { $count } 個 worktree
dialogs-menu-worktrees-kept = 選取的 worktree 都無法刪除。
dialogs-menu-fork = 分叉…
dialogs-menu-pin = 釘選分頁
dialogs-menu-unpin = 取消釘選分頁
dialogs-menu-account-add = 新增到 { $server }
dialogs-menu-account-add-old = 更新 gasho-daemon 即可使用
dialogs-menu-account-default = 設為 { $provider } 的預設
dialogs-menu-account-cvp = 啟用 CVP
dialogs-menu-account-cvp-note = 在 Opus、Sonnet、Mythos 工作階段的模型名稱旁顯示「CVP」
dialogs-menu-account-remove = 移除…
dialogs-menu-account-logout = 登出…

## Before a button of a plugin's view does what it does

dialogs-plugin-button-title = 確認
dialogs-plugin-button-yes = 繼續
