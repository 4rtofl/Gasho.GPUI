# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = 協調

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = 這個工作階段會成為協調者，把工作指派給其他代理程式和模型的工作階段，並彙整結果。
orchestration-commander-model = 協調者的模型
orchestration-launch = 以協調模式啟動…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $agent } { $limit }
orchestration-limit-of-account = { $agent }（{ $account }）{ $limit }
orchestration-limit-of-model = { $model } 上限
orchestration-reached = 已達到 { $limit }。
orchestration-used = 已使用 { $limit }的 { $percent }%。
orchestration-near = 即將達到 { $limit }。
orchestration-as-reached = 因為已達到 { $limit }
orchestration-as-used = 因為已使用 { $limit }的 { $percent }%
orchestration-as-near = 因為即將達到 { $limit }
orchestration-resets = 將於 { $reset }。
orchestration-reset-done = 現在已經重設。
orchestration-stays-once-usable = 恢復可用後，就能在這個對話中繼續
orchestration-stays-after-reset = 重設後，就能在這個對話中繼續
orchestration-stays = 可以直接在這個對話中繼續
orchestration-not-switched = 「不切換」：{ $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = 協調者交接
orchestration-handoff-about = 按「交接並繼續」後，所選的模型會成為新的協調者，接手各步驟的進度和進行中的工作，並繼續下去。這個對話會保留。
orchestration-handoff-none = 目前沒有可以接手的模型：每個模型不是無法使用，就是剩餘用量不多。這個對話會保留。
orchestration-handoff-best = 建議
orchestration-handoff-keep = 不切換
orchestration-handoff-go = 交接並繼續
orchestration-handoff-going = 交接中…
orchestration-handoff-failed = 無法完成。請重試。
orchestration-handoff-notice = 「{ $session }」的交接：{ $says }
orchestration-rerouted = 已從 { $from } 切換到 { $to }
orchestration-trust = 資料夾信任確認
orchestration-trust-asks = 要信任這個資料夾並啟動「{ $name }」嗎？
orchestration-trust-about = 信任後，Claude Code 就能讀取和寫入這個資料夾中的檔案，並執行指令。資料夾中的設定和 hook 可能不會先詢問你就執行。Claude Code 會記住你的選擇，之後不會再詢問。
orchestration-trust-changed = Claude Code 的警告有變更，因此尚未信任這個資料夾。請查看新的警告，然後重新回答。
orchestration-trust-refusing = 「不信任」：不會啟動這項工作，並會告知協調者
orchestration-trust-refuse = 不信任
orchestration-trust-go = 信任並啟動
orchestration-trust-going = 正在啟動…
orchestration-trust-notice = 「{ $name }」的資料夾信任：{ $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = 尚未安裝 { $agent }
orchestration-logged-out = 未登入 { $agent }
orchestration-untold = 無法確認 { $agent } 的狀態
orchestration-no-account = 這個 API 連線不存在

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count } 個角色 · { $changed }
orchestration-value-built-in = 內建
orchestration-value-changed = 已變更
orchestration-needs-update = 需要更新
orchestration-old-hub = 需要能儲存這些設定的 Gasho 伺服器（gasho-hub）。更新 gasho-hub 後，就能在這裡變更。
orchestration-old-daemon = 所有工作伺服器上的 gasho-daemon 都不支援這些設定。更新 gasho-daemon 後，就能在這裡變更。
orchestration-not-saved-yet = 這裡顯示的內容尚未儲存。你的其他裝置和 gasho-daemon 仍使用先前的設定。
orchestration-not-kept = 無法儲存：{ $why }
orchestration-discard = 捨棄變更
orchestration-save-again = 再次儲存
orchestration-reset = 重設為預設值
orchestration-reset-ask = 要清除所有協調設定，並恢復為內建的預設值嗎？你新增的角色和修改過的特點也會一併清除。
orchestration-reset-confirm = 恢復為內建的預設值

## Its orchestrator

orchestration-commander = 協調者
orchestration-commander-about = 在「啟動新的工作階段」中開啟「協調」時，預先選取的模型
orchestration-commander-none = 不指定（啟動時選擇）
orchestration-own-model = 預設模型
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model }（API 連線）
orchestration-api-of = { $agent } 的 API 連線

## Its roles

orchestration-roles = 各角色的模型
orchestration-roles-about = 協調者所指派工作的角色。由上而下，第一個可用的候選模型會擔任該角色。這項設定在所有裝置上都相同。
orchestration-role = 角色
orchestration-role-model = 模型
orchestration-role-and-model = 角色和模型
orchestration-role-own = 自訂
orchestration-role-changed = 已變更
orchestration-role-no-model = 目前沒有可用的模型
orchestration-role-others = 還有 { $count } 個
orchestration-passed = { $model }：{ $why }
orchestration-unread = gasho-daemon 會在第一次指派工作給 { $agent } 時，讀取它的模型清單
orchestration-unread-short = 尚不確定能否使用
orchestration-role-reset = 將這個角色恢復為內建設定
orchestration-role-delete = 刪除這個角色
orchestration-candidate-add = 新增模型…
orchestration-candidate-remove = 從候選中移除
orchestration-role-new = 新增角色
orchestration-role-new-name = 角色名稱（例如：翻譯）
orchestration-role-new-model = 選擇模型…
orchestration-role-new-add = 新增
orchestration-role-no-name = 請輸入角色名稱。
orchestration-role-there = 「{ $name }」已存在。
orchestration-role-pick-model = 請為這個角色選擇模型。
orchestration-role-too-many = 變更和新增的角色合計最多 { $max } 個。

## The Effort of a role

orchestration-effort-recommended = 建議
orchestration-effort-recommended-of = 建議（{ $levels }）
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = 固定
orchestration-effort-as-role = 與角色相同
orchestration-effort-fixed-about = 無論協調者如何決定，都會以這個等級執行。如果模型沒有這個等級，則會使用相近的等級。
orchestration-effort-about = 由協調者依工作的難度決定。
orchestration-effort-usual-about = 通常是 { $usual }。協調者也可能依工作調整。
orchestration-effort-range-about = 通常是 { $usual }，困難的工作則是 { $hard }。協調者也可能調整。

## What the models are good at

orchestration-models = 模型的特點
orchestration-models-about = 協調者為工作選擇模型時，會參考這些內容。這項設定在所有裝置上都相同。
orchestration-models-others = 其他模型（{ $count }）
orchestration-models-none = 尚未填寫特點
orchestration-tags = 擅長（以「、」分隔）
orchestration-tags-example = 例如：快速、調查
orchestration-tags-too-many = 擅長的項目最多 { $max } 個。
orchestration-tag-too-long = 每個擅長的項目最多 { $max } 個字元。
orchestration-note = 備註
orchestration-note-example = 例如：擅長審查 Rust 程式碼
orchestration-model-reset = 恢復內建設定
orchestration-model-clear = 清除特點

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = 剩餘用量不多時
orchestration-limits-about = 設定用量達到上限的多少比例時，要切換到其他模型，以免因達到上限而停止。指派的工作會自動切換；協調者則會先詢問你。這項設定在所有裝置上都相同。
orchestration-limits-worker = 指派的工作
orchestration-limits-worker-about = 用量達到這個比例後，工作會自動切換到該角色的下一個候選模型
orchestration-limits-commander-about = 用量達到這個比例後，會在對話中詢問你是否要交接給其他模型
orchestration-limits-default = { $share }%（預設）
