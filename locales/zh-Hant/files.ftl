# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = 檔案
files-new = 新增檔案
files-new-tip = 在這個資料夾中建立新檔案
files-edit = 編輯
files-edit-tip = 編輯這個檔案
files-edit-read-only = 無法寫入這個檔案（唯讀）
files-stop-editing = 取消
files-save-tip = 儲存（Ctrl+S、⌘S）

## A new file

files-new-name = 新檔案的名稱（會建立在這個資料夾中）
files-create = 建立
files-creating = 建立中…
files-not-created = 無法建立檔案。
files-name-missing = 請輸入檔案名稱。
files-name-spaces = 檔案名稱的開頭和結尾不能是空格。
files-name-not-allowed = 無法使用這個名稱。
files-name-slash = 名稱不能包含 /。若要在其他資料夾中建立檔案，請先開啟該資料夾。
files-name-control = 檔案名稱不能包含換行或控制字元。
files-name-long = 檔案名稱太長。

## The files of a folder

files-empty-folder = 這個資料夾是空的。
files-truncated = 依名稱順序顯示前 { $count } 個。
files-read-at = 載入時間：{ $time }
files-outside = 在資料夾外
files-outside-tip = 無法開啟指向工作階段資料夾以外的連結。
files-broken-link = 連結失效
files-cannot-open = 無法開啟
files-unsaved = 未儲存

## A file

files-changed = 更新時間：{ $time }
files-lines = { $count } 行
files-crlf = 這個檔案的換行字元是 CRLF。儲存時會維持 CRLF。
files-read-only = 唯讀
files-unsaved-changes = 有未儲存的變更
files-saved = 已儲存（{ $time }）
files-view = 預覽
files-source = 文字
files-wrap = 自動換行
files-wrap-tip = 將過長的行自動換行
files-too-large = 檔案太大，無法顯示（{ $size }）。文字檔最大可顯示 1 MB，圖片最大可顯示 5 MB。
files-not-text = 這不是文字檔（是二進位檔，或編碼不是 UTF-8），因此不顯示。
files-empty-file = 這個檔案是空的。
files-encoding-auto = 自動
files-view-only = 僅供檢視
files-view-only-tip = 只有能以 UTF-8 正確讀取的檔案才能編輯和儲存
files-crlf-view-only = 這個檔案的換行字元為 CRLF。
files-loading = 載入中…
files-line-too-long = 有一行太長，因此不顯示。如果編碼不正確，可在上方的欄位重新選擇。
files-not-text-in-encoding = 無法當作文字讀取，因此不顯示。在上方的欄位選擇其他編碼，或許就能讀取。

## Saving a file

files-not-saved = 無法儲存檔案。
files-conflict = 在你開始編輯之後，這個檔案已有變更（可能是 Claude 改的）。如果覆寫，那些變更就會遺失。
files-conflict-refused = 檔案未儲存。在你開始編輯之後，這個檔案已有變更（可能是 Claude 改的）。如果覆寫，那些變更就會遺失。
files-overwrite = 覆寫並儲存
files-discard-and-reload = 捨棄編輯並重新載入
files-discard-and-reload-question = 要捨棄你的編輯，重新載入目前的檔案嗎？
files-discard-question = 要捨棄未儲存的變更並停止編輯嗎？
files-leave-title = 要離開網站嗎？
files-leave-detail = 系統可能不會儲存你所做的變更。
files-leave = 離開
files-view-not-kept = 無法儲存檔案的顯示方式。{ $error }

## A picture

files-image-loading = 正在載入圖片…
files-image-format = 無法顯示這種格式的圖片（{ $type }）。
files-image-unreadable = 無法讀取圖片的資料。
files-image-not-decoded = 無法解碼圖片。{ $error }
files-image-not-read = 無法當成圖片讀取，因此不顯示。
files-image-too-large = 圖片太大，無法顯示（{ $size }）。圖片最大可顯示 5 MB。
files-image-previous = 上一張圖片（←）
files-image-next = 下一張圖片（→）
files-image-scale = 縮放比例
files-image-fit = 顯示全圖
files-image-fit-tip = 恢復成能看見整張圖片的大小

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = 返回工作階段
files-panel-width-not-kept = 無法儲存面板的寬度。{ $error }
files-session-not-found = 找不到這個工作階段。它可能已結束，或 { $name } 上的 gasho-daemon 未連線。
files-session-not-found-unnamed = 找不到這個工作階段。它可能已結束，或這台工作伺服器上的 gasho-daemon 未連線。

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = 終端機
files-terminal-end = 結束 Shell
files-terminal-opening = 開啟中…
files-terminal-reopen = 重新開啟
files-terminal-reconnecting = 正在重新連線到 Gasho 伺服器…
files-terminal-exited = Shell 已結束。
files-terminal-exited-code = Shell 已結束（結束代碼 { $code }）。
files-terminal-exited-error = 終端機已結束：{ $error }
files-terminal-not-opened = 無法開啟終端機。
files-terminal-hub-old = 這個 gasho-hub 不支援終端機。請更新 gasho-hub。
files-terminal-not-permitted = { $plugin } 沒有開啟終端機的權限（gasho-plugin.json 的 permissions）。
files-terminal-server-unknown = 無法辨識這台工作伺服器。
files-terminal-daemon-old = 這台工作伺服器的 gasho-daemon 版本過舊，無法開啟終端機。請更新 gasho-daemon。
files-terminal-no-session = 這個工作階段不在這台工作伺服器上。
