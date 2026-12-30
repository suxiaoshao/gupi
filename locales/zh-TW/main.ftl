app-title = Gupi
menu-settings = 設定
menu-show-main = 主視窗
menu-quit = 退出 Gupi
startup-welcome = 歡迎使用 Gupi
temporary-setup-required = 請在設定中完成設定，再開始臨時對話。
startup-checking = 正在檢查…
startup-quitting = 正在完成操作…
settings-pi-command = Pi 可執行檔
settings-path-help = 留空以自動尋找 pi，或填寫可執行檔的絕對路徑，不包含參數。
settings-theme = 外觀
settings-language = 語言
settings-save-pi = 儲存 Pi 路徑
settings-reload = 重新讀取
settings-write-current = 將已套用設定寫回磁碟（保留草稿）
theme-system = 跟隨系統
theme-light = 淺色
theme-dark = 深色
language-system = 跟隨系統
language-english = English
language-chinese = 简体中文
recovery-config-title = 設定需要處理
recovery-startup-title = Gupi 無法啟動
error-instance-startup = 請檢查設定資料夾權限，或關閉其他正在執行的 Gupi 後重試。
recovery-pi-title = 設定 Pi 環境
recovery-confirm = 確定繼續？重讀成功後才會捨棄草稿；重置會先備份當前檔案。
recovery-backup = 備份位置
error-config-read = 無法讀取設定，請檢查檔案位置和權限後重讀。
error-config-parse = 設定格式無效。可修正檔案後重讀，或備份並重置。
error-config-validation = 請填寫單個可執行檔名或絕對可執行路徑，不附帶參數。
error-config-write = 儲存失敗，草稿與已套用設定已保留。請檢查設定檔後重試。
error-pi-probe = 無法驗證 Pi。請檢查可執行檔路徑和 Node 環境後重試。
action-check-pi = 重新檢查 Pi
action-reset = 備份並重置
action-confirm = 確認
action-cancel = 取消
action-save = 儲存
home-ready = Pi 已就緒
home-description = 當前版本提供環境設定與桌面偏好。對話功能將在下一階段接入。
action-locate = 顯示設定檔案資料夾
action-show-in-folder = 在資料夾中顯示
error-pi-timeout = Pi 未在 15 秒內完成版本檢查。
error-pi-output = Pi 返回的內容超出了版本檢查的輸出限制。
error-pi-version = Pi 未正常退出，或未返回有效版本號。
error-log = 無法寫入日誌檔案，請檢查日誌目錄與權限。

setup-tagline = 為 Pi 準備的原生桌面空間
setup-intro = 簡單設定，即可開始。
setup-start = 開始設定
setup-language-title = 選擇你的語言
setup-search-language = 搜尋語言…
setup-system-language = 系統語言：{ $language }
setup-appearance-title = 選擇喜歡的外觀
setup-color-mode = 亮暗模式
setup-system-accent = 系統強調色
setup-pi-title = 連接本機 Pi
setup-pi-step = Pi 設定
setup-pi-help = 可在此設定並檢測本機 Pi，也可以跳過此頁，稍後再設定。
setup-check-pi = 檢測 Pi
setup-back = 上一步
setup-next = 下一步
setup-finish = 完成設定
setup-saving = 正在儲存…
light-themes = 淺色主題
dark-themes = 深色主題

# Conversation workspace
conversation-new = 新建對話
conversation-sidebar = 對話側邊欄
conversation-history = 對話歷史
conversation-restoring = 正在恢復草稿…
conversation-discovering = 正在尋找對話… 已發現 { $count } 個檔案
conversation-read-progress = 已讀取 { $completed } / { $total } 個檔案
conversation-refresh-progress = 正在刷新 { $completed } / { $total } 個檔案
conversation-project = 選擇工作目錄
conversation-project-search-placeholder = 搜尋專案
conversation-project-search-empty = 沒有相符的專案
conversation-open-folder = 開啟資料夾…
conversation-untitled = 未命名對話
conversation-idle = 空閒
conversation-loading = 正在打開
conversation-running = 正在執行
conversation-failed = 需要處理錯誤
conversation-waiting = 等待輸入
conversation-search = 搜尋對話
conversation-refresh = 刷新對話目錄
conversation-actions = 對話操作
conversation-sidebar-new = 新增對話…
conversation-sidebar-projects = 專案
conversation-sidebar-refresh = 重新整理對話目錄
conversation-sidebar-project-new = 在此專案新增對話
conversation-sidebar-project-actions = { $project } 的專案操作
conversation-sidebar-session-actions = { $session } 的對話操作
conversation-sidebar-show-project = 顯示專案資料夾
conversation-sidebar-copy-project-path = 複製專案資料夾路徑
conversation-sidebar-show-session = 顯示對話檔案
conversation-sidebar-copy-session-path = 複製對話檔案路徑
conversation-sidebar-expand-project = 展開專案對話
conversation-sidebar-collapse-project = 收合專案對話
conversation-sidebar-collapse-keep-current = 收合其他對話，保留目前對話
conversation-sidebar-project-unread = { $count } 則未讀對話
conversation-show-sidebar = 展開對話側欄
conversation-hide-sidebar = 收起對話側欄
conversation-scan-failed = 對話目錄加載失敗
conversation-search-placeholder = 搜尋名稱、消息或項目路徑
conversation-search-empty = 沒有匹配的對話
conversation-rename = 重命名…
conversation-delete = 移到廢紙簍
conversation-delete-failed = 無法刪除對話。請查看詳情後再試。
conversation-copy-path = 複製路徑
conversation-clone = 複製對話
conversation-export = 導出對話為 HTML…
conversation-exported = 對話已導出至 { $path }
conversation-stop = 停止生成
conversation-stopping = 正在停止…
conversation-stop-failed = 無法停止生成。
conversation-close-run = 結束執行
conversation-show-less = 收合清單
conversation-show-more = 再顯示 { $count } 則
conversation-continue = 從此處繼續
conversation-fork = 從這裡另開對話
conversation-preview = 正在預覽其他分支
conversation-return-current = 返回當前分支
conversation-welcome = 開始一段對話
conversation-welcome-project = 你想在 { $project } 中做些什麼？
conversation-empty-history = 此對話還沒有消息。
conversation-bottom = 返回底部
conversation-copy = 複製
conversation-compaction = 上下文壓縮摘要
conversation-branch-summary = 分支摘要
conversation-working = 正在處理…
conversation-process = 查看處理過程
conversation-details = 展開或收起細節
tool-detail-offset = 起始行：
tool-detail-line-limit = 請求的行數上限：
tool-detail-timeout = 超時（秒）：
tool-detail-output = 輸出
tool-detail-input = 輸入
tool-detail-additional = 附加資訊
tool-detail-error = 錯誤
tool-detail-glob = 檔案匹配模式：
tool-detail-ignore-case = 忽略大小寫：
tool-detail-literal = 按字面文本搜尋：
tool-detail-context = 上下文行數：
tool-detail-result-limit = 請求的結果數量上限：
tool-detail-old-text = 請求匹配的原文
tool-detail-new-text = 請求替換的內容
tool-detail-truncated = Pi 已截斷輸出，當前顯示的內容並非完整結果。
tool-detail-lines-truncated = Pi 已縮短部分結果行。
tool-detail-match-limit = 已達到匹配數量上限：
tool-detail-results-limited = 已達到結果數量上限：
tool-detail-entries-limited = 已達到目錄條目數量上限：
tool-detail-full-output = 完整輸出檔案：
tool-detail-full-output-error = 無法儲存完整輸出。
tool-detail-image-unavailable = 無法顯示此圖片。
conversation-role-user = 使用者消息
conversation-role-assistant = 助手消息
conversation-role-tool = 工具結果
conversation-event = 對話事件
conversation-close-history = 收起對話歷史
conversation-source = 查看來源對話檔案
conversation-reconnect = 重新連接
conversation-interrupted = 本次執行已停止；已保留現有內容。
conversation-no = 否
conversation-submit = 提交
conversation-input = 輸入消息
composer-placeholder = 輸入訊息，/ 使用指令，@ 新增檔案
conversation-model = 模型
conversation-load-options = 連接 Pi 以加載可用模型
conversation-thinking = 思考等級
conversation-unknown = 暫不可用
conversation-context = 當前執行分支上下文
conversation-auto-compaction = 自動壓縮
conversation-on = 已開啓
conversation-off = 已關閉
conversation-tokens = 累計輸入 / 輸出
conversation-cache = 累計緩存讀取 / 寫入
conversation-cache-hit = 最近緩存命中率
conversation-cost = Pi 統計費用
conversation-statistics = 用量統計
conversation-send = 發送（Enter）；Alt+Enter 等待本輪結束後發送
conversation-sending = 正在發送…
conversation-graph-current = 當前執行
conversation-graph-preview = 預覽
conversation-graph-left = 查看左側軌道（也可橫向滾動）
conversation-graph-right = 查看右側軌道（也可橫向滾動）
conversation-graph-reveal = 定位選中
conversation-graph-column = 分支
conversation-graph-message = 消息
conversation-catalog-empty = 暫無對話

conversation-thinking-content = 思考過程
conversation-thinking-running = 正在思考
conversation-tool-group = 工具調用（{ $count }）
conversation-tool-group-read = 讀取檔案（{ $count }）
conversation-tool-group-bash = 執行指令（{ $count }）
conversation-tool-group-search = 搜尋專案（{ $count }）
conversation-tool-group-edit = 修改檔案（{ $count }）
conversation-tool-line = { $action } { $summary }
conversation-tool-action-read =
    { $state ->
        [running] 正在讀取
        [complete] 已讀取
        [failed] 讀取失敗
        *[unfinished] 未完成讀取
    }
conversation-tool-action-write =
    { $state ->
        [running] 正在寫入
        [complete] 已寫入
        [failed] 寫入失敗
        *[unfinished] 未完成寫入
    }
conversation-tool-action-edit =
    { $state ->
        [running] 正在編輯
        [complete] 已編輯
        [failed] 編輯失敗
        *[unfinished] 未完成編輯
    }
conversation-tool-action-bash =
    { $state ->
        [running] 正在執行
        [complete] 已執行
        [failed] 執行失敗
        *[unfinished] 未完成執行
    }
conversation-tool-action-search =
    { $state ->
        [running] 正在搜尋內容
        [complete] 已搜尋內容
        [failed] 搜尋內容失敗
        *[unfinished] 內容搜尋未完成
    }
conversation-tool-action-find =
    { $state ->
        [running] 正在尋找檔案
        [complete] 已尋找檔案
        [failed] 尋找檔案失敗
        *[unfinished] 檔案搜尋未完成
    }
conversation-tool-action-list =
    { $state ->
        [running] 正在列出目錄
        [complete] 已列出目錄
        [failed] 列出目錄失敗
        *[unfinished] 未列完目錄
    }
conversation-tool-action-other =
    { $state ->
        [running] 正在調用 { $name }
        [complete] 已調用 { $name }
        [failed] 調用失敗 { $name }
        *[unfinished] 未完成調用 { $name }
    }

conversation-processed = 已處理 { $duration }
conversation-processed-failed = 處理失敗 { $duration }
conversation-processed-stopped = 已停止 { $duration }
conversation-copied = 已複製
conversation-copy-failed = 複製失敗，請重試
conversation-usage-title = 本次請求用量
conversation-usage-model = 模型
conversation-usage-request-model = 請求模型
conversation-usage-response-model = 回應模型
conversation-usage-response-indicator = 回應 { $model }
conversation-usage-provider = 服務商
conversation-usage-input = 輸入 Token
conversation-usage-output = 輸出 Token
conversation-usage-cache-read = 緩存讀取 Token
conversation-usage-cache-write = 緩存寫入 Token
conversation-usage-total = 總 Token
conversation-usage-cost = 費用

composer-context-used = 已佔用 Token
composer-context-limit = 上下文容量
composer-context-percent = 佔用比例
composer-token-input = 累計輸入 Token
composer-token-output = 累計輸出 Token
composer-token-cache-read = 累計緩存讀取 Token
composer-token-cache-write = 累計緩存寫入 Token
composer-token-usage = 對話 Token 用量

conversation-model-search = 搜尋模型…
conversation-model-empty = 沒有匹配的模型
conversation-thinking-off = 關閉
conversation-thinking-minimal = 最小
conversation-thinking-low = 低
conversation-thinking-medium = 中
conversation-thinking-high = 高
conversation-thinking-xhigh = 超高
conversation-thinking-max = 最大

conversation-model-reasoning = 推理
conversation-model-vision = 視覺

conversation-history-reply = 助手回復
conversation-history-brief = 簡略：使用者消息與最終回答
conversation-history-detailed = 詳細：消息、工具和摘要
conversation-history-progress = 助手過程
conversation-history-thinking = 思考
conversation-history-calls = 工具調用
conversation-history-failed = 執行失敗
conversation-history-stopped = 已中斷
conversation-history-empty = 無正文回復
composer-model-thinking = 模型與思考等級
composer-model-refresh = 重新讀取模型與思考等級
composer-thinking-unavailable = 不支持思考調節
composer-model-loading = 正在讀取模型列表…
composer-thinking-loading = 正在讀取思考等級…
composer-model-confirming = 正在確認模型設定…
composer-stats-loading = 正在讀取用量…
composer-stats-retry = 重新讀取用量
conversation-checking-file = 正在檢查對話檔案…
conversation-connecting = 正在連接 Pi…
conversation-history-loading = 正在讀取對話歷史…
conversation-history-refreshing = 正在刷新對話歷史…
conversation-fork-options-loading = 正在讀取另開對話選項…
conversation-fork-options-retry = 重新讀取另開對話選項
history-canvas-zoom-in = 放大
history-canvas-zoom-out = 縮小
history-canvas-fit = 查看全圖（0）
history-canvas-current = 定位當前執行節點
history-canvas-expand = 展開 { $count } 個節點
history-canvas-collapse = 收起 { $count } 個過程節點，保留當前定位
history-canvas-empty = 暫無可顯示的歷史節點
history-canvas-help = 對話樹畫布：滾動或拖動平移，捏合或加減號縮放，方向鍵選擇，Enter 預覽，E 展開下一段

history-view-tree = 樹
history-view-list = 列表
history-level-brief = 簡略
history-level-detailed = 詳細
history-level-all = 全部
history-level-all-description = 全部：包括設定變化、標籤和自定義記錄
history-scope-all = 全部分支
history-scope-branch = 僅此分支
history-model-change = 模型變更
history-thinking-change = 思考級別變更
history-session-info = 對話資訊變更
history-label-change = 標籤變更
history-custom-record = 自定義記錄


history-content = 內容
history-range = 範圍

command-palette = 指令面板
command-focus-input = 聚焦對話輸入
command-model = 選擇模型與思考等級…
command-copy-last-answer = 複製最後回答
command-compact = 壓縮上下文
conversation-compacting = 正在壓縮上下文…
command-history-description = 查看歷史，或選擇使用者消息分叉
command-show-history = 顯示歷史
command-hide-history = 隱藏歷史
command-current-session = 當前對話：
command-unavailable = 當前狀態不可用
command-target-changed = 此對話已不可用，請選擇其他對話。
command-scanning = 正在加載對話…
command-loading = 正在加載 Pi 指令…
command-no-matches = 沒有匹配的 Pi 指令
conversation-reconnect-unconfirmed = 無法確認 Pi 進程已退出，請重啓 Gupi 後再連接。
action-retry = 重試

command-search-placeholder = 搜尋操作或輸入指令
command-empty = 當前對話沒有 Pi 指令

command-group-app = 應用程式
command-group-extensions = 外掛指令
command-group-skills = 技能
command-group-prompts = 提示詞範本
command-scope-user = 個人
command-scope-project = 項目
command-scope-temporary = 臨時
command-connection-unavailable = Pi 尚未就緒
command-dismiss = 退出
command-complete = 補全
command-send-text = 發送
command-execute = 執行

command-scope-current = 當前對話

conversation-working-duration = 正在處理 { $duration }
conversation-tool-group-skill = 讀取技能（{ $count }）
conversation-shell-line = { $shell } · { $action } { $summary }
conversation-tool-action-skill =
    { $state ->
        [running] 正在讀取技能
        [complete] 已讀取技能
        [failed] 技能讀取失敗
       *[unfinished] 技能讀取未完成
    }

# Unified settings
settings-page-general = 通用
settings-page-pi = Pi
settings-page-keys = 快速鍵
settings-page-skills = Skill
settings-page-prompts = 提示詞
settings-page-about = 關於
settings-key-reset = 恢復預設
settings-key-reset-all = 全部恢復預設
settings-key-reset-all-confirm = 恢復所有快速鍵的預設綁定？所有自定義快速鍵將被清除。
settings-key-clear = 清除快速鍵
settings-key-cancel = 取消本次修改
settings-key-unbound = 未設定快速鍵
settings-key-recording = 按下快速鍵，Esc 取消
settings-key-conflict = 快速鍵衝突或無效
settings-key-invalid = 請輸入有效的快速鍵；留空表示取消綁定
settings-resource-refresh = 重新讀取
settings-resource-reload-help = 僅管理個人資源。修改後，請手動刷新需要更新的對話。
settings-resource-working = 正在處理…
settings-resource-pi-required = 請先在 Pi 設定中儲存並檢查可用的 Pi 指令。
settings-resource-invalid-name = 請輸入合法檔名，不可包含路徑分隔符號。
settings-resource-register = 添加本地
settings-resource-create = 創建
settings-resource-empty = 沒有匹配的資源。
settings-resource-delete = 移到廢紙簍
settings-resource-save = 儲存正文
shortcut-save-task = 儲存
settings-resource-loading = 正在讀取正文…
settings-resource-confirm-remove = 僅將所選檔案移至垃圾桶，保留所在目錄。
settings-package-install = 安裝包
settings-package-update = 更新
settings-package-remove = 移除
settings-package-source-help = 包來源：npm:包名、Git 地址或本地絕對路徑。
settings-package-extensions = 擴展 { $count }
settings-package-skills = Skill { $count }
settings-package-prompts = 範本 { $count }
settings-package-themes = 主題 { $count }
settings-skill-search = 搜尋 Skill 名稱、說明、路徑或來源
settings-skill-collapse = 收起
settings-resource-edit = 編輯…
settings-about-gupi = 版本
settings-about-pi = 版本
settings-about-path = 實際路徑
settings-about-status = 檢查狀態
settings-about-unavailable = 尚未取得
settings-editor-discard = 放棄未儲存的正文修改嗎？
settings-package-confirm-remove = 從所選 Pi 作用域移除；本機來源目錄會保留。
settings-extension-heading = 獨立擴展
settings-template-heading = 指令範本
settings-system-heading = 系統提示詞
settings-config-heading = 設定檔
settings-config-open = 打開設定檔
settings-mode-help = 跟隨系統時，自動使用對應的淺色或深色主題。
settings-light-help = 淺色模式下使用此主題。
settings-dark-help = 深色模式下使用此主題。
settings-pi-unsaved = 路徑尚未儲存；檢查僅驗證當前輸入，不會儲存修改。
settings-pi-saved = 當前路徑已儲存。檢查可重新確認 Pi 是否可用。
settings-resource-location = 顯示位置
settings-package-source = 包來源
settings-package-empty = 尚未安裝個人 Pi 包。
settings-package-resources-empty = 未找到此套件宣告的資源。
settings-resource-name = 名稱
settings-resource-none = 尚無此類個人資源。
settings-resource-view = 查看
settings-resource-readonly-badge = 只讀
settings-source-personal = 個人
settings-source-external = 外部來源
settings-system-replace = 替換預設系統提示詞
settings-system-replace-help = 完整替換 Pi 的預設系統提示詞。
settings-system-append = 追加個人指令
settings-system-append-help = 保留預設系統提示詞，並在末尾追加這些指令。
settings-resource-success = 已完成對“{ $target }”的操作。已有對話需手動刷新。
settings-resource-failed = 對“{ $target }”的操作失敗。
settings-about-help = 顯示已儲存路徑最近一次檢查的結果；如需重新檢查，請進入 Pi 設定。
settings-key-reveal-session = 顯示對話檔案

settings-key-group-app = 應用程式
settings-key-group-conversation = 對話
settings-key-group-files = 對話檔案

settings-package-kind-extensions = 擴展
settings-package-kind-skills = Skill
settings-package-kind-themes = 主題
settings-package-kind-prompts = 範本

settings-template-search = 搜尋範本名稱、說明或來源
settings-template-collapse = 收起預覽

temporary-title = 臨時對話
attachment-add = 添加附件
attachment-remove = 移除附件
attachment-file = 檔案
attachment-clipboard = 剪貼簿圖片
image-preview-close = 關閉預覽
image-preview-open = 查看圖片
image-preview-zoom-in = 放大
image-preview-zoom-out = 縮小
shortcut-global = 全局快速鍵
shortcut-launcher = 臨時視窗
shortcut-add = 添加範本任務…
shortcut-edit = 編輯範本任務…
shortcut-delete = 刪除範本任務
shortcut-name = 名稱
shortcut-template = 指令範本
shortcut-source = 輸入來源
shortcut-selection = 選中文字
shortcut-clipboard = 剪貼簿
shortcut-fallback = 優先選中文字，否則剪貼簿
shortcut-model = 模型
shortcut-thinking = 思考等級
shortcut-default-model = Pi 預設模型
shortcut-default-thinking = Pi 預設思考等級
shortcut-personal = 個人
shortcut-template-required = 請選擇指令範本。
shortcut-reload-options = 重新讀取選項
temporary-prewarm = 預熱臨時對話
temporary-prewarm-help = 在背景保留一個 Pi 程序，實測約使用 60 MB 記憶體（隨擴充功能而異），以加快建立臨時對話。會提前執行擴充功能初始化、登入狀態更新及網路請求。
temporary-clean-released = 已釋放的工作目錄
temporary-clean = 清理
temporary-clean-help = 將已釋放的臨時工作目錄移到廢紙簍，保留仍在使用的對話。
temporary-cleaned = 已移到廢紙簍的工作目錄
shortcut-tasks = 範本快捷任務

shortcut-select-template = 選擇指令範本

temporary-search-placeholder = 搜尋臨時對話
temporary-search-empty = 沒有匹配的臨時對話
temporary-toggle-input = 切換輸入
temporary-hide = 隱藏
session-search-open = 打開對話

temporary-actions = 操作
temporary-paste-answer = 貼上最後回答
temporary-reveal-workspace = 定位工作目錄
temporary-search-actions = 搜尋操作…
temporary-switch-session = 切換臨時對話
temporary-paste-failed = 回答已複製，自動貼上未完成。請檢查輔助功能權限和目標應用程式，或手動貼上。
temporary-session-1 = 切換到第 1 個臨時對話
temporary-session-2 = 切換到第 2 個臨時對話
temporary-session-3 = 切換到第 3 個臨時對話
temporary-session-4 = 切換到第 4 個臨時對話
temporary-session-5 = 切換到第 5 個臨時對話
temporary-session-6 = 切換到第 6 個臨時對話
temporary-session-7 = 切換到第 7 個臨時對話
temporary-session-8 = 切換到第 8 個臨時對話
temporary-session-9 = 切換到最後一個臨時對話
temporary-send = 發送
temporary-trash = 移到廢紙簍（臨時對話）
settings-key-stop-or-hide = 停止生成 / 隱藏臨時視窗

conversation-queue-title = 待處理（{ $count }）
conversation-queue-steer = 本輪補充
conversation-queue-follow-up = 後續任務
conversation-queue-restore = 全部文字取回草稿
conversation-queue-clear = 清空全部排隊消息
conversation-queue-no-text = 無文字消息
conversation-queue-unavailable = 暫未獲取隊列內容
conversation-queue-text-only = 取回僅恢復文字，排隊圖片無法恢復。

conversation-retry-countdown = 第 { $attempt }/{ $total } 次重試，約 { $seconds } 秒後重試
conversation-retry-waiting = 第 { $attempt }/{ $total } 次重試，等待 Pi
conversation-summary-retry-countdown = 摘要第 { $attempt }/{ $total } 次重試，約 { $seconds } 秒後重試
conversation-summary-retry-waiting = 摘要第 { $attempt }/{ $total } 次重試，等待 Pi

message-details-open = 查看詳情…
message-details-copy-all = 複製全部
tool-detail-command = 指令
tool-detail-content = 內容
tool-detail-changes = 修改

settings-notifications = 通知
settings-notification-help = 系統通知只顯示通用描述，點擊返回來源對話。在前台打開對話後清除未讀標記。
settings-notification-waiting = 後台需要輸入時發送系統通知
settings-notification-failures = 後台任務失敗時發送系統通知
settings-notification-plugins = 將外掛提醒作為後台系統通知發送
settings-notification-attention = 後台需要輸入時請求系統注意力
settings-notification-completion = 回答完成通知
notification-off = 關閉
notification-background = 僅後台
notification-always = 始終
notification-waiting = 等待你的輸入
notification-completed = 回答已完成
notification-failed = 任務失敗，需要查看
notification-plugin = 外掛提醒
notification-unread = 未讀對話
notification-running = 執行中
notification-clear = 清除提醒
notification-session-notices = 對話提醒

settings-icon-theme = 應用程式圖標
settings-icon-theme-help = 更改應用程式內標記和執行時的 macOS Dock 圖標；Finder 與 Windows 任務欄保留打包圖標。
icon-theme-classic = 經典
icon-theme-classic-gradient = 經典漸變
icon-theme-color = Pi 彩色
icon-theme-color-gradient = Pi 漸變
icon-theme-pride = 彩虹
icon-theme-ukraine = 烏克蘭
icon-theme-ukraine-gradient = 烏克蘭漸變

language-traditional-chinese = 繁體中文
language-japanese = 日本語
language-korean = 한국어
language-german = Deutsch
language-french = Français
language-spanish = Español
language-portuguese-brazil = Português (Brasil)
menu-about = 關於 Gupi
menu-conversation = 對話
menu-edit = 編輯
menu-view = 顯示
menu-window = 視窗
menu-help = 幫助
menu-services = 服務
menu-hide = 隱藏 Gupi
menu-hide-others = 隱藏其他
menu-show-all = 顯示全部
menu-undo = 撤銷
menu-redo = 重做
menu-cut = 剪下
menu-copy = 複製
menu-paste = 貼上
menu-select-all = 全選
menu-minimize = 最小化
menu-zoom = 縮放
menu-fullscreen = 切換全屏
menu-docs = Gupi 使用指南
menu-pi-docs = Pi 文檔
menu-report-issue = 報告問題
menu-logs = 顯示日誌
menu-copy-diagnostics = 複製診斷資訊
settings-permissions = 系統權限
settings-accessibility-help = 讀取選中文字和向其他應用程式貼上可能需要輔助功能權限。在系統設定中允許 Gupi 後，重新執行操作即可。貼上失敗時仍可複製回答。
settings-accessibility-open = 輔助功能設定
settings-notification-permission-help = 若沒有通知或 Dock 角標，請在系統設定中允許 Gupi 的通知和角標。權限會在首次使用相關功能時請求。
settings-notification-permission-open = 系統通知設定
settings-native-language-help = 應用程式語言即時切換。macOS 系統對話框需重啓 Gupi 後生效；Windows 系統對話框跟隨 Windows 顯示語言。
settings-diagnostics-help = 包含應用程式版本、平台、Pi 指令及設定和日誌位置，不包含對話正文、憑據或環境變量。

setup-preferences-title = 語言與外觀
setup-preferences-step = 語言與外觀
setup-desktop-title = 快速鍵與通知
setup-desktop-step = 快速鍵與通知
setup-desktop-help = 稍後可以在設定中更改這些選項。
setup-page-skip = 跳過此頁
setup-skip-all = 使用預設設定
setup-pi-later = 稍後設定 Pi
action-open = 打開

setup-appearance-options = 選擇主題與圖標
setup-pi-install-guide = 安裝 Pi
setup-pi-model-guide = 設定模型訪問

conversation-plugin-message = 外掛訊息
conversation-session-info-command = 對話資訊…
conversation-session-info-title = 對話資訊
conversation-session-info-identity = 身分與位置
conversation-session-info-name = 對話
conversation-session-info-id = Pi 對話 ID
conversation-session-info-directory = 工作目錄
conversation-session-info-file = 對話檔案
conversation-session-info-not-saved = 尚未儲存
conversation-session-info-runtime = 執行設定
conversation-session-info-model = 模型
conversation-session-info-thinking = 思考等級
conversation-session-info-usage = 用量
conversation-session-info-input = 輸入 Token
conversation-session-info-output = 輸出 Token
conversation-session-info-cache-read = 快取讀取
conversation-session-info-cache-write = 快取寫入
conversation-session-info-cost = Pi 回報的費用
conversation-session-info-context = 目前上下文（Token / 視窗 / 使用率）
conversation-session-info-context-value = 已用 { $tokens } / 視窗 { $window } Token（{ $percent }）
conversation-session-info-counts = 對話統計
conversation-session-info-user-messages = 使用者訊息
conversation-session-info-assistant-messages = 助理訊息
conversation-session-info-tool-calls = 工具呼叫
conversation-session-info-tool-results = 工具結果
conversation-session-info-total-messages = 訊息總數

conversation-find = 尋找對話內文
conversation-find-placeholder = 尋找對話內文
conversation-find-count = { $current } / { $total }
conversation-find-previous = 上一處（Shift+Enter）
conversation-find-next = 下一處（Enter）
composer-find = 在草稿中尋找
composer-match-case = 區分大小寫
composer-replace = 取代
composer-replace-all = 全部取代
conversation-find-close = 關閉尋找（Esc）

# Composer resources
command-select-resource = 填入訊息
command-group-files = 檔案與資料夾
resource-files-loading = 正在搜尋專案檔案與資料夾…
resource-open-file = 開啟檔案
resource-skill-content = Skill 指令
resource-template-unreadable = 無法讀取提示詞範本。請重新載入資源後再試。
resource-template-unused-files = 此範本未使用全部檔案引用參數。請補上對應參數（例如 $ARGUMENTS），或移除這些引用後再傳送。
resource-search-files = 搜尋專案檔案與資料夾…
resource-choose-files = 選擇檔案或資料夾…

resource-edit-in-composer = 在這裡選擇資源，參數回訊息輸入框編輯。
resource-template-unclosed-quote = 範本參數中有未閉合的引號，請補全後再傳送檔案引用。

resource-answer-required = 請選擇一個答案後提交。

menu-check-updates = 檢查更新…
updates-title = 更新
updates-check = 檢查更新
updates-automatic = 自動檢查更新
updates-automatic-help = 每小時透過 GitHub 檢查新版本，由你選擇何時下載。
updates-idle = 檢查是否有新版 Gupi。
updates-checking = 正在檢查更新
updates-current = 已是最新版本
updates-unpublished = 尚未發佈正式版本。
updates-available = Gupi { $version } 已發佈
updates-release = 更新說明與下載
updates-install-help = 請使用原來的安裝程式或套件管理器更新 Gupi。
updates-error-network = 無法檢查更新，請檢查網路連線後重試。
updates-error-rate-limit = GitHub 請求次數已達上限，請稍後重試。
updates-error-response = 無法讀取版本資訊，請稍後重試。

updates-install = 下載並安裝…
updates-native-progress = 請在更新視窗中完成更新。
updates-install-failed = 無法完成更新。請重試，或重新開啟 Gupi 並查看日誌。
updates-installing = 正在更新至 Gupi { $version }
updates-install-failed-title = 無法安裝 Gupi { $version }
updates-install-failed-help = 目前版本仍可繼續使用。可以重試，或在日誌中查看原因。
updates-restart-help = 安裝時會儲存草稿、關閉 Pi 連線並重新啟動 Gupi。
updates-show-progress = 查看更新進度…

shortcut-screenshot = 截圖
screenshot-failed = 無法擷取螢幕，請重試。
screenshot-permission-required = 截圖需要螢幕錄製權限。請在「系統設定 → 隱私權與安全性 → 螢幕錄製」中允許 Gupi，然後重試。如系統提示重新啟動 Gupi，請先重新啟動。

# Project files and source preview
files-title = 檔案
files-panel = 工作區
files-close = 關閉面板
files-refresh = 重新整理目錄
files-preview = 預覽
files-readonly = 唯讀
files-wrap = 自動換行
files-reload = 重新讀取檔案
files-loading = 正在讀取…
files-expanded = 已展開
files-collapsed = 已收合
files-incomplete = 部分項目無法讀取，點擊重試
files-read-failed = 無法讀取檔案或目錄，請重試
files-unsupported = 無法預覽此檔案
files-too-large = 檔案超過預覽上限（1 MiB 或 20,000 行）
files-long-line = 存在超長行，已關閉語法醒目提示
files-no-session = 選擇對話以瀏覽專案檔案

files-actions = 檔案操作
files-directory-actions = 目錄操作
files-show-tree = 顯示檔案樹
files-hide-tree = 隱藏檔案樹
files-copy-path = 複製路徑
files-reveal = 在檔案樹中定位
files-close-source = 關閉檔案
files-focus-source = 聚焦原始碼
files-conversation = 對話
files-conversation-busy = 對話，正在回覆
files-view = 檢視
files-source = 原始碼

files-link-label = { $name } — 符號連結
files-link-directory-label = { $name } — 資料夾連結，{ $state }
files-link-unavailable-label = { $name } — 連結目標無法使用
files-link-unavailable = 連結目標無法使用

# Settings and shortcuts redesign
settings-page-packages = 套件
settings-app-language = 介面語言
settings-config-location = 位置
settings-temporary-storage = 臨時對話儲存
settings-accessibility = 輔助使用
settings-open-system-settings = 打開系統設定
settings-color-mode-label = 模式
settings-light-help-active = 淺色模式下使用此主題。目前正在使用。
settings-dark-help-active = 深色模式下使用此主題。目前正在使用。
settings-icon-theme-help-other = 更改應用程式內標記；工作列與檔案管理員保留封裝圖示。
settings-notification-background-heading = 背景活動
settings-notification-completion-heading = 回答完成
settings-notification-permission-help-windows = 如果收不到提醒，請在 Windows 設定中允許 Gupi 通知。首次使用該功能時會要求權限。
settings-pi-status-ready = 可用 · { $version } · { $path }
settings-pi-draft = 未儲存
settings-pi-saved-tag = 已儲存
settings-diagnostics = 診斷
settings-open-pi = 打開 Pi 設定
settings-resource-actions = 更多操作
settings-resource-delete-ellipsis = 移到廢紙簍…
settings-resource-from-package = 來自 { $package }
settings-resource-open-package = 顯示所屬套件
settings-key-customized = 已自訂
settings-key-customized-only = 僅已自訂
settings-key-group-system = 全域快捷鍵
settings-key-system-help = Gupi 執行時，這些快速鍵在其他應用程式中也可使用。
settings-key-group-workspace = 工作區與檔案
settings-key-reset-all-ellipsis = 全部恢復預設…
settings-key-confirm = 確定
settings-key-unsaved = 未儲存
settings-key-scope-any-window = 任一 Gupi 視窗
settings-key-scope-palette = 主視窗、臨時視窗與啟動視窗
settings-key-scope-conversation = 主視窗與臨時視窗中的對話
settings-key-scope-messages = 訊息列表取得焦點時
settings-key-scope-stop = 主視窗：停止生成 · 臨時視窗：隱藏
settings-key-scope-temporary = 臨時視窗
settings-key-scope-temporary-paste = 臨時視窗；單獨 Enter 在輸入框內不觸發
settings-key-search = 搜尋快速鍵
settings-key-search-keystroke = 依按鍵搜尋
settings-key-search-clear = 清除按鍵搜尋
settings-key-sessions = 切換到臨時對話 1–9
settings-key-sessions-expand = 展開
settings-key-sessions-collapse = 收合
settings-key-show-conflict = 顯示
settings-key-used-by = 已被「{ $command }」使用（{ $scope }）
settings-key-task-actions = 任務操作
settings-key-task-description = /{ $template } · { $source }
settings-key-task-enabled = 啟用任務
shortcut-delete-ellipsis = 刪除範本任務…

# Package catalog
packages-installed-tab = 已安裝
packages-browse-tab = 瀏覽
packages-search = 搜尋套件
packages-source-npm = 結果來自 npm 上帶有 pi-package 關鍵字的套件。
packages-directory = Pi 套件目錄
packages-loading = 正在載入…
packages-retry = 重試
packages-installed = 已安裝
packages-previous = 上一頁
packages-next = 下一頁
packages-back = 返回
packages-latest = 最新發布 { $version }
packages-publisher = 發布者 { $publisher }
packages-repository = 儲存庫
packages-npm = npm 頁面
packages-install-source = 安裝來源
packages-declared = 宣告的內容
packages-undeclared = 套件未宣告內容，安裝後列出。
packages-installed-version = 已安裝 { $version }
packages-files-missing = 檔案遺失
packages-trust = 套件會以你的權限執行程式碼。
packages-done = 已完成。重新載入現有對話或新建對話後生效。
packages-failed = Pi 回報了錯誤：
packages-install = 安裝
packages-copy-source = 複製安裝來源
packages-open-repository = 打開儲存庫
packages-open-npm = 打開 npm 頁面
packages-problem-network = 無法連線到 npm 登錄檔，請檢查網路後重試。
packages-problem-rate-limited = npm 登錄檔限制了請求，請稍後重試。
packages-problem-not-found = 找不到這個套件。
packages-problem-invalid = npm 登錄檔傳回了無法識別的內容。
settings-package-install-source = 從來源安裝…
settings-package-remove-ellipsis = 移除…

# Package browser layout
packages-source-short = npm · pi-package
packages-page = 第 { $page } 頁
packages-page-empty = 本頁無符合條件的套件。
packages-close = 關閉詳細資料
packages-local-unavailable = 本機套件資訊無法使用，請重新整理資源後再操作。
packages-refresh-details = 重新讀取

## Pi settings
settings-domain-label = 設定區域
settings-domain-gupi = Gupi
settings-domain-pi = Pi
settings-page-connection = 連線
settings-page-pi-conversation = 對話
settings-page-pi-network = 網路
pi-group-model = 預設模型
pi-group-context = 上下文
pi-group-queue = 訊息佇列
pi-group-images = 圖片
pi-group-proxy = 代理伺服器
pi-group-retry = 重試
pi-field-model = 預設模型
pi-field-model-help = 新對話的預設模型；模型範圍可能改變初始模型。
pi-field-model-auto = 自動
pi-field-model-unavailable = 此模型目前無法使用。
pi-field-thinking = 預設思考等級
pi-thinking-unsupported = { $level }（所選模型不支援）
pi-field-compaction = 自動壓縮
pi-field-reserve = 壓縮預留 token
pi-field-reserve-help = 壓縮時為模型回覆保留的 token。
pi-field-keep = 保留近期 token
pi-field-keep-help = 壓縮時不會被摘要的近期上下文。
pi-field-steering = 插話訊息
pi-field-follow-up = 排隊訊息
pi-delivery-one = 逐則
pi-delivery-all = 一次全部
pi-field-auto-resize = 自動縮小圖片
pi-field-auto-resize-help = 傳送前將圖片縮放到 2000×2000 以內。
pi-field-block-images = 不向模型傳送圖片
pi-field-proxy = HTTP 代理伺服器
pi-field-proxy-help = 只影響 Pi 發出的請求，不影響 Gupi。
pi-edit-in-global = 在全域中編輯
pi-value-unset = 未設定
pi-field-retry = 自動重試
pi-field-max-retries = 最大重試次數
pi-field-base-delay = 初始延遲（毫秒）
pi-field-max-delay = 最大延遲（毫秒）
pi-source-default = 預設
pi-source-global = 全域
pi-source-project = 專案
pi-unsaved = 未儲存
pi-changed-on-disk = 讀取後檔案中的值已被修改。
pi-invalid-count = 請輸入 0 或更大的整數。
pi-menu-inherit = 使用全域值
pi-menu-default = 恢復預設值
pi-field-actions = 欄位操作
pi-scope-global = 全域
pi-scope-label = 設定範圍
pi-trust-untrusted = 未信任
pi-trust-untrusted-help = 信任專案前，Pi 不會使用這些專案設定。
pi-trust-action = 信任專案…
pi-trust-title = 信任「{ $name }」？
pi-trust-body = Pi 將載入此資料夾的專案設定和資源、安裝專案套件並執行專案擴充功能。上層資料夾不會被信任。
pi-trust-confirm = 信任專案
pi-settings-save = 儲存
pi-settings-discard = 捨棄
pi-settings-file-actions = 更多操作
pi-settings-open-file = 開啟 settings.json
pi-settings-reload = 重新讀取
pi-settings-invalid = 請先修正標示的欄位再儲存。
pi-settings-conflict = 部分設定在讀取後被其他程式修改。請重新讀取後再儲存。
pi-settings-locked = 設定檔正被其他程序使用，請稍後再試。
pi-settings-unsaved-title = 儲存 Pi 設定？
pi-settings-unsaved-body = Pi 設定有未儲存的變更。
pi-settings-loading = 正在讀取…
pi-settings-unsupported = 在此編輯 Pi 設定需要 Pi 1.1.0 或更新版本。目前版本：{ $version }。
pi-settings-unavailable = Pi 無法使用，請檢查「連線」頁。
pi-models-loading = 正在讀取模型…
pi-models-retry = 重試
pi-project-settings = 專案 Pi 設定…

pi-scope-choose-folder = 選擇專案資料夾…
pi-scope-choose-folder-action = 選擇
settings-resource-group-project = 本專案
settings-resource-group-inherited = 繼承自全域
settings-source-project = 本專案
settings-resource-same-global = 與全域同名 · 專案優先
settings-resource-same-project = 與專案同名 · 專案優先
settings-resource-not-loaded = 未載入（專案未信任）
settings-resource-edit-global = 在全域中編輯
settings-resource-none-project = 此專案的 .pi 中尚無此類資源。
settings-system-project-file = 專案檔案
settings-system-uses-global = 使用全域
settings-system-use-global = 使用全域
settings-system-use-global-title = 改用全域 { $file }？
settings-system-use-global-body = 專案檔案將移至垃圾桶，Pi 改為回退到全域檔案。
settings-editor-changed = 檔案在開啟後已被修改，未儲存。可以重新讀取（放棄此處修改）或取消。
settings-editor-reload = 重新讀取
settings-editor-unsaved-title = 儲存對 { $file } 的修改？
settings-editor-unsaved-body = 正文修改尚未儲存。

pi-project-settings-folder = 專案 Pi 設定 — { $folder }

packages-install-project = 安裝到專案 { $folder }
packages-project-delta = 全域套件篩選設定 · 唯讀
packages-project-filtered = 在此專案中被篩選
packages-project-replaced = 由專案取代
packages-project-replaces = 取代全域套件

settings-resource-disabled = 已停用
settings-theme-heading = 獨立主題
settings-project-package-empty = 此專案沒有套件。

pi-model-scope = 模型範圍
pi-model-scope-help = 新對話從此範圍選擇初始模型：預設模型在範圍內時使用預設模型，否則使用第一個符合的模型。不限制對話中可選的模型。
pi-model-scope-add-model = 新增模型…
pi-model-scope-add-pattern = 新增模式
pi-model-scope-up = 上移
pi-model-scope-down = 下移
pi-model-scope-delete = 刪除模式
pi-model-scope-unrestricted = 不限制
pi-model-scope-unrestricted-project = 不限制（覆寫全域）
pi-model-scope-blank = 模式不可為空白。
pi-model-scope-malformed = 此值必須是字串陣列，請在設定檔中修正。

conversation-edited-files = 已編輯 { $count } 個檔案
conversation-edit-write = 寫入
conversation-edit-error = 錯誤
conversation-written-content = 寫入內容
conversation-edit-operation = 操作 { $index }
conversation-edit-more-files = 再顯示 { $count } 個檔案
conversation-edit-less-files = 收起檔案
conversation-edit-more-operations = 再顯示 { $count } 次操作
conversation-edit-previous-operations = 上一批操作
conversation-edit-stats-tooltip = 記錄修補合成後的淨增刪行數。不含寫入和無法合併的檔案，不代表工作區完整差異。
conversation-edit-file-label = { $path } — { $state }
conversation-edit-operation-stats-tooltip = 這次記錄修補的新增與刪除行數。
conversation-edit-uncombined = 無法合併，依操作顯示

# Advanced Pi settings
settings-page-pi-tools = 工具與環境
pi-group-tools = 工具
pi-group-shell = Shell
pi-group-package-command = 套件管理
pi-group-privacy-trust = 隱私與信任
pi-group-advanced = 進階
pi-group-provider = Provider 層重試
pi-field-default-tools = 預設工具
pi-field-codemode-mode = Codemode 模式
pi-field-codemode-budget = 宣告預算
pi-field-shell-path = Shell 路徑
pi-field-shell-prefix = 指令前綴
pi-field-npm-command = npm 指令
pi-field-telemetry = 安裝遙測
pi-field-project-trust = 預設專案信任
pi-field-model-thinking = 依模型思考等級
pi-field-model-overrides = 依模型壓縮參數
pi-field-budget-minimal = 極低
pi-field-budget-low = 低
pi-field-budget-medium = 中
pi-field-budget-high = 高
pi-field-cache-warming = 快取預熱
pi-field-transport = 傳輸方式
pi-field-http-timeout = HTTP 閒置逾時（毫秒）
pi-field-websocket-timeout = WebSocket 連線逾時（毫秒）
pi-field-provider-timeout = 請求逾時（毫秒）
pi-field-provider-retries = 重試次數
pi-field-provider-delay = 最大重試等待（毫秒）
pi-timeout-disabled = 關閉
pi-tools-startup-help = 擴充功能和 MCP 會另外啟用工具；這不是安全限制，也不是完整的即時工具清單。
pi-map-add-model = 新增模型
pi-map-remove-local = 刪除此範圍覆寫
pi-model-thinking-help = 啟動時明確等級和工作階段紀錄優先；切換模型時使用此值；模型範圍中的思考後綴優先。
pi-model-overrides-help = 兩個 token 參數分別繼承，只儲存修改的葉欄位。
pi-trust-always-title = 預設信任專案？
pi-trust-always-body = Pi 將信任沒有適用決定的專案，載入專案設定並執行專案擴充功能。既有明確決定和信任擴充功能仍然優先。
pi-telemetry-env-on = 環境變數 PI_TELEMETRY 生效：開啟
pi-telemetry-env-off = 環境變數 PI_TELEMETRY 生效：關閉
pi-codemode-help = Codemode 設定需要已啟用的內建 codemode 擴充功能，且 codemode 工具已啟用。
pi-thinking-budget-help = 僅對支援 token 預算的供應商和模型生效。
pi-cache-warming-help = 預熱請求會產生用量。
pi-telemetry-help = 控制安裝遙測，不影響更新檢查，也不是所有分析資料的總開關。
pi-provider-retry-help = Pi 建議保持 0。
pi-trust-always-confirm = 預設信任
pi-choice-ask = 詢問
pi-choice-always = 一律信任
pi-choice-never = 一律不信任
pi-choice-codemode-on = 直接工具與 Codemode
pi-choice-codemode-only = 僅 Codemode
pi-choice-streaming = 串流輸出時
pi-choice-idle = 亦於閒置時
pi-choice-auto = 自動

pi-thinking-budgets = 思考預算（token）
pi-model-unavailable-short = 無法使用
pi-models-unavailable = 無法讀取模型清單
pi-map-model = 模型
pi-map-reserve = 預留 token
pi-map-keep = 保留近期 token
pi-map-token-action = { $field }：{ $action }
pi-tools-add = 新增
pi-tools-custom = 自訂…
pi-tool-remove = 移除 { $tool }
pi-tools-preview = 啟動時：{ $tools }
pi-npm-invalid = 請輸入引號成對且首個參數非空的命令。
pi-timeout-off = 已關閉
pi-npm-help = 用 shell 引號保留空格和空參數。
pi-budget-input = { $level }思考預算（token）

pi-group-resource-paths = 資源路徑
pi-field-resource-extensions = 擴充功能
pi-field-resource-skills = Skill
pi-field-resource-prompts = 提示詞
pi-field-resource-themes = 主題
pi-resource-paths-help = 目前範圍檔案中的原始項目，依序儲存。
pi-resource-unsupported = 格式不支援 · 唯讀
pi-resource-absent = 未寫入此鍵
pi-resource-empty = 空陣列 []
pi-resource-up = 上移
pi-resource-down = 下移
pi-resource-remove = 刪除項目
pi-resource-add = 新增
pi-resource-clear = 清空陣列 []
pi-resource-remove-key = 移除此鍵
pi-resource-entry-actions = 項目操作

# Pi configuration files
pi-files-models = 模型與供應商
pi-files-mcp = MCP
pi-files-startup-only = Pi 在新工作階段啟動時讀取此檔案，現有工作階段不會重新載入。
pi-files-global-only = 此檔案僅適用於全域，請切換到全域範圍編輯。
pi-files-comments = 儲存會移除檔案中的註解。
pi-files-add = 新增…
pi-files-edit = 編輯…
pi-files-delete = 刪除
pi-files-override = 覆寫
pi-files-definition = 完整定義
pi-files-disabled = 已關閉
pi-files-duplicate = 名稱與現有項目衝突。
pi-files-invalid = 無法讀取或儲存此項目，請檢查欄位與設定檔。
pi-files-secret-set = 已設定 · 保留
pi-files-secret-keep = 保留
pi-files-secret-replace = 替換為新值
pi-files-secret-remove = 移除
pi-files-name = 名稱
pi-files-key = 鍵
pi-files-model = 模型
pi-files-add-model = 新增模型
pi-files-on = 開
pi-files-off = 關

# Structured configuration editor
pi-files-label-name = 顯示名稱
pi-files-label-id = 模型 ID
pi-files-label-baseUrl = 基礎 URL
pi-files-label-api = API
pi-files-label-apiKey = API 金鑰
pi-files-label-authHeader = 驗證標頭
pi-files-label-oauth = OAuth
pi-files-label-compat = 相容性
pi-files-label-models = 模型
pi-files-label-modelOverrides = 模型覆寫
pi-files-label-enabled = 啟用
pi-files-label-exposure = 公開方式
pi-files-label-type = 傳輸方式
pi-files-label-description = 描述
pi-files-label-command = 指令
pi-files-label-url = URL
pi-files-label-cwd = 工作目錄
pi-files-label-timeout = 逾時
pi-files-label-toolExposure = 工具公開方式
pi-files-label-args = 參數
pi-files-label-env = 環境變數
pi-files-label-headers = 請求標頭
pi-files-label-clientId = 用戶端 ID
pi-files-label-clientSecret = 用戶端密鑰
pi-files-label-callbackPort = 回呼連接埠
pi-files-label-callbackUrl = 回呼 URL
pi-files-label-scope = 權限範圍
pi-files-label-clientName = 用戶端名稱
pi-files-label-clientRegistration = 用戶端註冊方式
pi-files-label-authServerMetadataUrl = 驗證中繼資料 URL
pi-files-label-provider = 供應商
pi-files-label-reasoning = 推理
pi-files-label-contextWindow = 上下文視窗
pi-files-label-maxTokens = 最大輸出 token
pi-files-label-input = 輸入類型
pi-files-label-cost = 費用
pi-files-label-thinkingLevelMap = 思考等級對應
pi-files-label-inputLimits = 輸入限制
pi-files-label-promptCache = 提示快取
pi-files-label-samplingParams = 取樣參數
pi-files-label-samplingParamsByThinkingLevel = 依思考等級取樣
pi-files-label-autoEnableCodemode = 自動啟用 Codemode
pi-files-providers = 供應商
pi-files-servers = MCP 服務
pi-files-automation = Codemode
pi-files-empty = 尚無項目
pi-files-basic = 基本資訊
pi-files-connection = 連線
pi-files-exposure-section = 公開方式
pi-files-authentication = 驗證
pi-files-advanced = 進階
pi-files-back = 返回
pi-files-stage = 暫存變更
pi-files-secret-present = 已設定
pi-files-add-value = 新值
pi-files-confirm-add = 新增
pi-files-definition-kind = 定義方式
pi-files-provider-summary = { $models } 個模型 · { $overrides } 項覆寫

# Pi provider authentication
pi-auth-title = 驗證
pi-auth-help = 憑證儲存在 Pi 的 auth.json 中。變更在新工作階段中完整生效。Gupi 不會自動重新連線或同步現有工作階段的模型清單。
pi-auth-add = 新增 API Key…
pi-auth-replace = 取代 API Key…
pi-auth-api-key = API Key
pi-auth-oauth = OAuth
pi-auth-unknown = 無法辨識
pi-auth-missing = 未儲存憑證
pi-auth-set = 已設定
pi-auth-empty = 尚無供應商憑證。新增 API Key 以開始。
pi-auth-provider = 供應商 ID
pi-auth-key-placeholder = 輸入新的 API Key
pi-auth-saving = 正在儲存…
pi-auth-candidates = 選擇供應商
pi-auth-check = 檢查設定
pi-auth-checking = 正在檢查設定
pi-auth-ready = Pi 找到了可用的憑證設定。這不代表權杖有效。
pi-auth-not-ready = Pi 未找到可用的憑證設定。
pi-auth-invalid = Pi 回報設定無效。
pi-auth-check-failed = 無法檢查設定。
pi-auth-provider-not-found = 找不到供應商。
pi-auth-not-configured = 尚未設定憑證。
pi-auth-not-available = 憑證無法使用。
pi-auth-invalid-state = Pi 無法讀取驗證狀態。
pi-auth-copy-login = 複製登入指令
pi-auth-login-help = 已複製登入指令。請在 Pi 終端機中執行以重新登入。
pi-auth-oauth-help = 僅顯示本機記錄；Pi 使用憑證時可能嘗試更新，必要時請重新登入。
pi-auth-expired = 已超過記錄的到期時間
pi-auth-expires = 記錄的到期時間：{ $time }
pi-auth-remove = 移除憑證…
pi-auth-logout = 登出…
pi-auth-remove-title = 移除「{ $provider }」的憑證？
pi-auth-logout-title = 登出「{ $provider }」？
pi-auth-remove-help = 只刪除本機憑證，不會撤銷伺服器權杖；環境變數或 models.json 中的 apiKey 仍可能生效。
pi-auth-remove-env = 供應商的環境與設定值也會一併移除。
pi-auth-remove-confirm = 移除
pi-auth-logout-confirm = 登出
pi-auth-replace-title = 取代「{ $provider }」的憑證？
pi-auth-replace-help = 將以 API Key 取代整筆憑證，包括權杖與未知欄位。
pi-auth-replace-confirm = 取代
pi-auth-read-error = 無法讀取 auth.json。
pi-auth-parse-error = auth.json 必須是有效的 JSON 物件，目前禁止編輯。
pi-auth-busy = auth.json 忙碌中，請稍後再試。
pi-auth-conflict = 此供應商的憑證已在磁碟上變更，請重新讀取後再試。
pi-auth-write-error = 無法寫入 auth.json，請重新讀取以檢查目前狀態。
pi-auth-input-error = 請選擇供應商或輸入非空的單行 ID，並填寫 API Key。
pi-auth-login-select-help = 已複製登入指令。請在 Pi 終端機中執行 /login 並選擇供應商。

# Authentication and model provider settings
pi-files-auth-stored = 驗證頁已儲存憑證
pi-files-manage-auth = 在驗證頁管理
pi-files-api-key-auth-help = 驗證頁存在已儲存憑證時，Pi 不會改用此處的 apiKey。已儲存憑證不代表驗證有效。
pi-auth-models-help = 已儲存憑證會影響 Pi 對 models.json 中 apiKey 的使用；實際驗證由 Pi 按供應商規則處理。
pi-auth-edit-models = 在模型與供應商中編輯

pi-provider-empty-id = 〈空 ID〉
pi-auth-check-unavailable = Pi 無法檢查此供應商 ID。

settings-skill-name-help = 目錄名稱。Pi 建議使用小寫字母、數字和單個連字號，最長 64 字元。

settings-skill-name-warning = 名稱不符合 Pi 建議規則，仍可建立。此處不驗證 SKILL.md 中的 name。

settings-prompt-name-help = 用於 /名稱 呼叫；不可包含空白。

settings-prompt-invalid-name = 請輸入合法檔名，不可包含空白或路徑分隔符號。

shortcut-add-title = 新增範本任務

shortcut-edit-title = 編輯範本任務

shortcut-options-failed = 無法讀取範本或模型選項，請檢查 Pi 連線後重試。

pi-auth-row-action = { $provider }: { $action }

pi-auth-add-title = 新增 API Key

pi-auth-replace-editor-title = 取代 API Key

temporary-clean-title = 清理已釋放的工作目錄？

settings-package-remove-title = 移除「{ $name }」？

settings-resource-delete-title = 將「{ $name }」移至垃圾桶？

shortcut-delete-title = 刪除範本任務「{ $name }」？

settings-key-control-label = { $command }: { $binding }
settings-key-control-recording = { $command }: { $binding } — { $state }

# MCP CLI login and last-check results
pi-mcp-help = 這是 Pi 內建 MCP 的檢查與登入；替代內建 MCP 的擴充套件可能有不同的工作階段狀態。使用 auth.provider 的服務在檢查中可能需要登入，但在工作階段中可用。
pi-mcp-reconnect = 要讓執行中的工作階段完整載入已儲存的 MCP 設定，請在對話選單中選擇「重新連線」；新工作階段自動載入。
pi-mcp-global-cwd = 全域檢查在空白暫存目錄執行，使用相對路徑的服務結果可能與工作階段中不同。
pi-mcp-save-first = 請先儲存或放棄變更
pi-mcp-check = 檢查連線
pi-mcp-running = 正在執行…
pi-mcp-last-check = 上次檢查 { $time }
pi-mcp-config-error = 設定有錯誤
pi-mcp-untrusted = 專案未受信任，Pi 只使用全域設定
pi-mcp-resources = 有資源
pi-mcp-connected = 已連線（{ $count } 個工具）
pi-mcp-needs-auth = 需要登入
pi-mcp-connection-failed = 連線失敗
pi-mcp-disconnected = 未連線
pi-mcp-not-checked = 未檢查
pi-mcp-unsupported-name = Pi 無法透過命令列對此名稱登入或登出
pi-mcp-login = 登入
pi-mcp-logout = 登出
pi-mcp-login-title = 登入 MCP 服務「{ $name }」
pi-mcp-logout-title = 登出 MCP 服務「{ $name }」？
pi-mcp-login-help = 如需登入，Pi 會開啟瀏覽器，請在瀏覽器中完成。
pi-mcp-logout-help = 刪除本機儲存的憑證；不會撤銷伺服器端授權，也不會立即中斷執行中的工作階段。請重新連線這些工作階段以更新連線。
pi-mcp-login-terminal = 未出現瀏覽器時，取消後在終端機執行 pi mcp login -- { $name }。
pi-mcp-completed = 命令已完成
pi-mcp-cancelled = 已取消
pi-mcp-timeout = 操作逾時，結果不完整
pi-mcp-login-failed = 登入失敗；憑證可能已儲存，但連線失敗。請檢查連線。
pi-mcp-failed = 操作失敗
pi-mcp-close = 關閉
pi-mcp-scope-project = 專案
pi-mcp-disabled = 已停用
pi-mcp-check-failed = 檢查失敗
pi-mcp-check-timeout = 檢查逾時，結果不完整

workspace-changes = 變更
workspace-show-turn-files = 查看本輪檔案
workspace-hide-turn-files = 隱藏本輪檔案
workspace-latest-changes = 最近一輪變更
workspace-git-changes = Git 變更
workspace-close-tab = 關閉分頁
workspace-close-others = 關閉其他分頁
workspace-close-right = 關閉右側分頁
workspace-out-of-scope = 此回覆不在目前範圍內。
workspace-net-zero = 本輪變更已全部抵銷。
workspace-open-file = 在檔案分頁中開啟
workspace-next-operations = 下一批操作
workspace-open-change = 在工作區中開啟 { $path }

history-open = 開啟對話歷史
history-peek = 暫時查看歷史
history-close = 關閉對話歷史
workspace-return = 返回工作區
history-panel-title = 歷史
history-panel-options = 歷史選項
workspace-view-changes = 檢視變更

workspace-new-tab = 新分頁
workspace-all-tabs = 所有分頁
workspace-tools = 工具
workspace-recent = 最近
workspace-no-changes = 此對話還沒有變更。
workspace-recent-unavailable = 目前範圍內無法開啟這些變更。
workspace-just-now = 剛剛
workspace-minutes-ago = { $count } 分鐘前
workspace-maximize = 最大化工作區
workspace-restore = 還原工作區

# Direct Shell command output
shell-title = Shell
shell-running = 命令執行中
shell-stopping = 正在停止命令
shell-stop = 停止命令
shell-cancelled = 已取消
shell-exit-code = 結束代碼 { $code }
shell-completed = 已完成 · 未提供結束代碼
shell-excluded = 不加入模型上下文
shell-show-all = 顯示全部輸出
shell-show-less = 收合輸出
shell-open-full-output = 檢視完整輸出
shell-display-truncated = 僅顯示最近的輸出。

titlebar-git-branch = Git 分支：{ $name }
titlebar-git-detached = 分離 HEAD：{ $name }

# Diff reader
diff-worktree = Git
diff-unstaged = 未暫存
diff-staged = 已暫存
diff-untracked = 未追蹤
diff-filter = 篩選路徑…
diff-previous-file = 上一個檔案
diff-next-file = 下一個檔案
diff-unified = 統一
diff-split = 並排
diff-wrap = 自動換行
diff-actions = 檔案操作
diff-word = 字內差異
diff-context = 所有未變更行
diff-expand-file = 展開此檔案
diff-copy-path = 複製檔案路徑
diff-copy-patch = 複製 patch
diff-copy-content = 複製檔案全文
diff-external = 在外部編輯器開啟
diff-refresh = 重新整理 Git 變更
diff-show-git-list = 顯示 Git 變更清單
diff-hide-git-list = 隱藏 Git 變更清單
diff-refresh-failed = 無法重新整理變更，現有結果可能已過期。
diff-loading = 正在載入變更…
diff-not-repository = 此資料夾不在 Git 工作樹中
diff-empty = 沒有變更
diff-no-results = 沒有符合的檔案
diff-retry = 重試
diff-recorded-context = 本輪變更 · 僅提供記錄中的上下文
diff-added = 新增
diff-deleted = 刪除
diff-modified = 修改
diff-conflict = 衝突 · 唯讀
diff-special = 特殊檔案 · 唯讀
diff-binary = 二進位檔案
diff-too-large = 此檔案超出文字閱讀限制
diff-git-unavailable = Git 無法使用，請安裝 Git 後重新整理。
diff-files = 檔案
diff-conflicts = 衝突
diff-direction-staged = HEAD → 暫存區
diff-direction-unstaged = 暫存區 → 工作樹
diff-direction-untracked = 空 → 工作樹
diff-updating = 正在更新舊版本…
diff-collapse-file = 摺疊此檔案
diff-update-failed = 此版本尚未更新
diff-reading-options = 閱讀選項
diff-reading-options-narrow = 閱讀選項：正文區域過窄，無法並排顯示；擴大後恢復並排偏好
diff-view = 檢視
diff-display = 顯示
diff-list-view = 列表
diff-tree-view = 樹
diff-stats-incomplete = 統計不完整

workspace-back-conversation = 返回對話
workspace-back-content = 返回內容
workspace-open = 開啟工作區
workspace-close = 關閉工作區

diff-invalid-path = 檔名不是有效 UTF-8，無法讀取
diff-no-text-changes = 沒有文字變更

resource-open-failed = 無法開啟檔案。檔案可能已不存在，或沒有可用的應用程式。
link-not-opened = 此處不支援開啟這類連結。
resource-shown-runnable = { $name } 可以執行程式，已在所在資料夾中顯示。

diff-conflict-label = 衝突
diff-read-failed = 讀取失敗，請重試。

# Conversation navigation
conversation-navigation-jump = 跳至第 { $number } 則使用者訊息：{ $question }
conversation-navigation-current = 目前區間。跳至第 { $number } 則使用者訊息：{ $question }
conversation-navigation-no-text = 無文字內容

error-technical-details = 技術詳情
conversation-load-failed = 無法載入對話內容。
conversation-refresh-failed = 無法重新整理對話內容，目前顯示的內容可能不是最新的。
history-load-failed = 無法載入對話歷史。
history-refresh-failed = 無法重新整理對話歷史，目前顯示的歷史可能不是最新的。
conversation-runtime-failed = Pi 執行時發生問題。
conversation-storage-failed = 無法存取本機對話資料。請查看詳情，檢查相關檔案的位置和權限。
conversation-workspace-unsaved = 無法儲存未傳送的草稿
conversation-workspace-corrupt = conversations.toml 已損毀。備份後，Gupi 會改用新檔案儲存草稿。
conversation-workspace-inaccessible = 無法讀取或備份 conversations.toml。請檢查檔案及其所在資料夾的權限。
conversation-workspace-recover = 備份並重設
conversation-workspace-backup-title = 已備份 conversations.toml
conversation-workspace-backup-message = 原始檔案已儲存為 { $filename }。
composer-model-load-failed = 無法載入模型清單。
composer-thinking-load-failed = 無法載入思考強度選項。
composer-model-change-failed = 無法確認模型或思考強度的切換結果。
command-load-failed = 無法載入命令清單。
resource-files-failed = 無法尋找檔案。請檢查路徑後重新搜尋。

quote-in-composer = 引用到輸入框
quote-select-text = 請選取要引用的文字。
quote-select-diff-lines = 請從行號選取同一側的內容。
quote-composer-unavailable = 目前無法編輯一般訊息草稿。
quote-message-title =
    { $role ->
        [user] 使用者 — 選取時的內容：
       *[assistant] 助理 — 選取時的內容：
    }
quote-file-title = 檔案 — 選取時的內容：{ $path }，{ $start }–{ $end } 行
quote-turn-title = 本輪變更 — 選取時的內容：{ $path }、{ $side ->
        [original] 舊側
       *[modified] 新側
    }、{ $start }–{ $end } 行
quote-staged-title = Git · 已暫存 — 選取時的內容：{ $path }、{ $side ->
        [original] 舊側
       *[modified] 新側
    }、{ $start }–{ $end } 行
quote-unstaged-title = Git · 未暫存 — 選取時的內容：{ $path }、{ $side ->
        [original] 舊側
       *[modified] 新側
    }、{ $start }–{ $end } 行
quote-untracked-title = Git · 未追蹤 — 選取時的內容：{ $path }、{ $side ->
        [original] 舊側
       *[modified] 新側
    }、{ $start }–{ $end } 行
quote-disabled-menu =
    { $reason ->
        [selection] 引用到輸入框 — 請先選取文字
        [diff] 引用到輸入框 — 請從行號選取同一側
       *[composer] 引用到輸入框 — 訊息草稿目前無法編輯
    }

quote-action = 引用
quote-line-count = { $lines } 行
quote-more-lines = … 還有 { $lines } 行
quote-comment-placeholder = 新增評論（選填）…
quote-comment-prefix = { "評論：" }
quote-message-short =
    { $role ->
        [user] 你的訊息
       *[assistant] 助理回覆
    }
quote-file-short = { $name } · { $start }–{ $end } 行
quote-diff-short = { $name } · { $side ->
        [original] 舊側
       *[modified] 新側
    } · { $start }–{ $end } 行
quote-command-unavailable = 此命令暫不支援附帶引用。請改寫為一般訊息，或移除引用後傳送。
quote-invalid-boundary = 請將引用移到包住它的程式碼區塊、註解或其他 Markdown 區塊之外，再傳送。

quote-count =
    { $count ->
       *[other] { $count } 則引用
    }
quote-selected-text = 所選文字：
quote-list-source = { $source }：
quote-user-comment = 使用者評論：
quote-edit-comment = 編輯評論
quote-delete-number = 刪除引用 { $number }：{ $source }
quote-clear = 清空引用
quote-edit-label = 編輯評論 { $number }：{ $source }
files-unavailable = 無法預覽
files-open-external = 用預設應用程式開啟
image-preview-fit = 符合視窗
image-preview-actual-size = 原始尺寸

shell-placeholder = 輸入要執行的命令
shell-command = Shell 命令
shell-include = 加入上下文
shell-context-help = ! 加入模型上下文，!! 不加入；進入 Shell 時連按 ! 可切換為不加入。命令不會觸發模型回覆。
shell-return-help = 返回訊息；有任務時，Esc 優先停止任務。
shell-return = 返回訊息
shell-run = 執行
shell-input-running = 命令執行中，可在對話中停止
shell-history-previous = 上一條命令
shell-history-next = 下一條命令

conversation-input-handled = 已交由擴充功能處理

tool-nested-calls = 巢狀呼叫
tool-nested-show-all = 顯示已記錄的全部呼叫
tool-nested-recent = 僅顯示最近 8 筆
tool-nested-incomplete = Pi 的記錄不完整：可能省略了呼叫或參數，或仍有未完成的呼叫。
tool-nested-arguments-omitted = Pi 已省略這些參數。
tool-nested-duration = { $milliseconds } 毫秒
tool-trace-duration = 耗時 { $milliseconds } 毫秒

pi-settings-newer-edits = 設定已寫入檔案，但仍有較新的編輯。請先放棄已儲存頁面的新編輯，再次儲存。
pi-settings-refresh-conflict = 檔案在外部發生了變更，本機編輯已保留。可儲存以採用本機值，或放棄這些編輯。
pi-map-refresh-draft = 本機對應表和無效輸入已保留。請修正或放棄無效輸入，再重新讀取以合併其他鍵。
pi-settings-refresh-rejected = 無法套用此次重新整理，編輯已保留。

settings-search = 搜尋設定
settings-search-empty = 沒有相符的設定
settings-search-empty-description = 在 { $domain } 中找不到與「{ $query }」相符的設定。
settings-clear-search = 清除搜尋

# Owned settings pages
settings-connection-description = 檢查和儲存 Gupi 使用的 Pi 執行檔。
settings-key-table-command = 命令與說明
settings-key-table-binding = 快捷鍵與操作
settings-pi-current = 目前連線
settings-pi-saved-connection = 已儲存的 Pi
pi-list-item-action = { $action }{ $field }第 { $index } 項

pi-files-open-file = 開啟 { $filename }
settings-key-app-heading = 應用程式內快捷鍵
settings-key-app-help = 在 Gupi 內使用，具體生效位置請見命令說明。
settings-key-launcher-help = 顯示臨時視窗；Gupi 在背景時也可使用。
settings-theme-preview = Gupi · 主題預覽

# Conversation tool previews and records
tool-detail-view-record = 查看完整記錄…
tool-detail-copy-command = 複製指令
tool-detail-copy-output = 複製輸出
tool-detail-copy-section = 複製本節已記錄全文
tool-preview-first-lines = 開頭 { $shown } 行，共 { $total } 行。
tool-preview-last-lines = 末尾 { $shown } 行，共 { $total } 行。
tool-preview-first-fragment = 僅顯示開頭片段。
tool-preview-last-fragment = 僅顯示末尾片段。
tool-preview-images = 已記錄圖片：{ $count } 張
tool-preview-patch = 已記錄修補內容
tool-preview-nested = 已記錄子呼叫：{ $count } 項
tool-preview-nested-failed = 失敗的子呼叫：{ $count } 項
shell-no-output = 無輸出
tool-preview-failed-steps = 失敗步驟：{ $count } 項
