# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = 帳號
accounts-note = 各工作伺服器上的帳號：Claude Code、Codex、Antigravity 和 API 連線。
accounts-note-two-agents = 各工作伺服器上的 Claude Code 和 Codex 帳號。
accounts-no-machines = 還沒有工作伺服器。
accounts-awaiting-machines = 正在等待工作伺服器的清單…
accounts-no-agents = 找不到 Claude Code 或 Codex。
accounts-agents-untold = 這個 gasho-daemon 不會回報代理程式的狀態。
accounts-daemon-too-old = 這個 gasho-daemon 不支援在這個畫面登入和切換帳號。更新後即可使用。
accounts-log-in-by-command = 若要登入，請在工作伺服器上執行這個指令。
accounts-none = 沒有帳號。
accounts-none-add = 沒有帳號。請按 + 新增。

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API 連線
accounts-how-claude = 用瀏覽器登入，再貼上代碼
accounts-how-codex = 在瀏覽器中輸入裝置代碼
accounts-how-antigravity = 用 Google 登入，再貼上代碼
accounts-how-api = 用 URL、模型和 API 金鑰註冊

## An account

accounts-home = 這台機器上現有的登入
accounts-no-address = 電子郵件地址不明的帳號
accounts-this-one = 這個帳號
accounts-state-ready = 可以使用
accounts-state-logged-out = 未登入
accounts-state-unchecked = 無法確認狀態
accounts-state-unknown = 狀態不明
accounts-no-limits = 不是 Claude.ai 方案，因此沒有用量上限
accounts-reading-usage = 正在載入用量…

## The buttons of the list

accounts-add = 新增帳號
accounts-log-in = 登入
accounts-log-out = 登出
accounts-make-default = 設為預設

## What is asked before it is done

accounts-ask-switch = 目前有 { $count } 個 Codex 回合正在執行。切換時會重新啟動 Codex，這些回合也會停止。仍要切換嗎？
accounts-ask-log-out = 要登出 { $name } 嗎？
accounts-ask-log-out-default = 要登出 { $name } 嗎？這是預設帳號，因此登出後會改以這台機器上現有的登入作為預設。
accounts-ask-log-out-of = 要登出 { $provider } 的 { $name } 嗎？
accounts-ask-log-out-in-use = 以下工作階段正在使用 { $name }。登出後，這些工作階段就無法再以這個帳號繼續。仍要登出嗎？
accounts-ask-remove-api = 要移除 API 連線「{ $name }」嗎？它的金鑰也會從這台機器上刪除。
accounts-ask-remove-api-in-use = 以下工作階段正在使用 API 連線「{ $name }」。移除後，這些工作階段就無法再以這個連線繼續。仍要移除嗎？
accounts-switch-now = 停止並切換
accounts-log-out-now = 登出
accounts-remove-now = 移除

## What was done, under the accounts

accounts-logged-in = 已登入。
accounts-logged-out = 已登出 { $name }。
accounts-removed = 已移除 { $name }。
accounts-added = 已新增 { $name }。
accounts-cvp-on = 已啟用 { $name } 的 CVP。這個帳號的 Opus、Sonnet、Mythos 工作階段會在模型名稱旁顯示「CVP」。
accounts-cvp-off = 已停用 { $name } 的 CVP。
accounts-switched = 已切換到 { $name }。新的工作階段會使用這個帳號。
accounts-switched-stopped = 已切換到 { $name }。有 { $count } 個 Codex 回合已停止。
accounts-default-set = 已將 { $name } 設為 { $provider } 的預設帳號。新的工作階段會使用這個帳號。
accounts-default-set-stopped = 已將 { $name } 設為 { $provider } 的預設帳號。有 { $count } 個 Codex 回合已停止。
accounts-failed = 操作失敗。

## A login under way

accounts-open-login-page = 開啟登入頁面
accounts-copy-url = 複製 URL
accounts-login-page = 1. 開啟登入頁面並登入。
accounts-login-enter-code = 2. 在頁面上輸入這個代碼。
accounts-login-paste-code = 2. 貼上登入後頁面顯示的代碼。
accounts-code = 代碼
accounts-send-code = 傳送
accounts-login-waiting = 正在等待登入完成…
accounts-cancel-login = 取消

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = 新增 { $provider } 帳號
accounts-add-api-title = 註冊 API 連線
accounts-add-saved-on = 會儲存在 { $machine } 上
accounts-add-done = 已新增 { $detail }
accounts-step-page = 開啟登入頁面並登入
accounts-step-google = 用你的 Google 帳號登入
accounts-step-enter-code = 在頁面上輸入這個代碼
accounts-step-paste-code = 貼上登入後頁面顯示的代碼
accounts-step-paste-code-google = 貼上頁面顯示的授權碼
accounts-step-wait = 等待登入完成
accounts-login-starting = 正在開始登入…
accounts-login-again = 重新開始
accounts-login-not-started = 無法開始登入。
accounts-code-refused = 代碼無效。

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = Anthropic 相容 API 的 URL
accounts-api-model = 模型名稱
accounts-api-context = 上下文（選填）
accounts-api-key = API 金鑰
accounts-api-key-note = 只儲存在這台工作伺服器上。Gasho 伺服器不會保留。
accounts-api-key-show = 顯示金鑰
accounts-api-key-hide = 隱藏金鑰
accounts-api-name-wrong = 名稱必須是 1 到 { $max } 個字元，且不能包含控制字元。
accounts-api-model-wrong = 模型名稱必須是 1 到 { $max } 個字元，且不能包含控制字元。
accounts-api-context-wrong = 上下文必須是 1 到 { $max } 個 token。
accounts-api-key-wrong = API 金鑰必須是 1 到 { $max } 個位元組的單行文字，且不能包含空格或控制字元。
accounts-api-url-wrong = URL 無效。
accounts-api-url-scheme = URL 必須以 https:// 或 http:// 開頭。
accounts-api-url-login = URL 不能包含使用者名稱或密碼。
accounts-api-url-far = http 的 URL 只能用於這台機器、私人位址或 Tailscale 位址。其他情況請使用 https。

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = 切換帳號
accounts-switch-about = 會暫停這個工作階段，再以你選擇的帳號恢復同一個對話。提示詞快取會失效，因此下一次回覆需要較長的時間，用量也會較多。
accounts-switch-about-paused = 這個工作階段已暫停。下次恢復時，會使用你選擇的帳號。
accounts-switch-current = 目前的帳號：{ $name }
accounts-switch-run = 切換
accounts-switch-running = 切換中…
accounts-switch-failed = 無法切換帳號。
accounts-switch-not-claude = 只有 Claude Code 工作階段可以切換帳號。
accounts-switch-api-stays = 使用 API 連線的對話無法切換到其他帳號（以免把對話內容傳送到其他服務）。
accounts-switch-in-turn = 回合進行中無法切換帳號。請等到工作階段可以輸入時再切換。
accounts-switch-input-waits = 有提示詞正在排隊等待傳送。請等到傳送完畢、工作階段可以輸入時再切換。
accounts-switch-background = 有背景工作正在執行。請等它結束，或停止後再切換。
accounts-switch-no-target = 沒有可以切換的帳號。請在「帳號」畫面登入。
