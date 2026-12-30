# 运行过程、工具详情与 Shell

## 运行过程

首字等待和纯思考使用“正在思考”占位。当有工具调用或已确认的非最终助手正文时，整轮显示累计过程，包含此前思考。没有工具的直接回答不会因思考产生多余过程。暂未判定用途的助手正文可实时阅读，阶段确认取自可用的 Pi 消息语义。单条 `message_end` 与工具收尾不会结束整轮，普通运行结束以 `agent_settled` 为准。 [轮次投影](../../../crates/gupi-conversation-ui/src/home/messages/activity.rs) · [运行终态](../../../crates/gupi-conversation/src/conversation/execution.rs)

有明确最终阶段前过程保持展开。完成且有最终回答时默认收起，保留用户随后选择；失败、中止或缺少最终回答时保留展开。两段正文间只有一个活动项就直接呈现，多项才形成默认收起的分组。活动组可独立滚动，汇总按实际活跃工具或思考显示。只有 pending 思考才标作正在思考，已有正文可展开。保留过程中的原始顺序，最终答案的复制取最终呈现文字。 [过程呈现](../../../crates/gupi-conversation-ui/src/home/messages/presentation.rs) · [工具行](../../../crates/gupi-conversation-ui/src/home/messages/tools.rs)

耗时从 Pi 用户消息的时间起算，只有 agent_start 时用本地启动时间暂代，历史缺用户时间时用首条助手消息。展示贯穿工具和最终输出，结束冻结在记录的消息完成时间。普通重试和摘要重试各自保有截止时间，本地按秒更新所属提示。倒数到零等待 Pi 的实际阶段事件。计时器不参与消息投影、RPC 轮询或目录扫描。 [计时](../../../crates/gupi-conversation-ui/src/home/progress.rs) · [重试事件](../../../crates/gupi-conversation/src/conversation.rs)

## 停止生成

从输入区、会话菜单或快捷键发起停止后，输入区显示「正在停止…」，同一会话只发送一个在途的停止请求。模型轮次以 Pi 的 `agent_settled.aborted` 区分取消和正常结束。成功回包本身不代表轮次被中止。独立压缩可以由结束事件或成功回包确认，本地准备则直接取消。Pi 已生成的内容继续显示。 [会话状态](../../../crates/gupi-conversation/src/conversation.rs) · [Pi RPC 命令](https://github.com/earendil-works/pi/blob/v1.8.0/packages/coding-agent/docs/rpc-commands.md#abort)

提示已发往 Pi 后，第一次 `agent_start` 会接续仍在途的停止请求。如果 Pi 在轮次开始前就已回报停止成功，轮次真正开始时会重新启用停止操作，用户可以再次点击。首次开始后才到达的成功回包仍需等待结算。Pi 明确返回此提示未启动轮次时，撤下等待状态。

拒绝请求时显示停止失败和技术详情，运行仍在进行时可以重试。下一次成功确认会撤下停止失败，模型及其他运行错误仍按各自来源显示。正常结束和连接更换使旧回包失效。停止生成不清空排队内容，直接 Shell 仍使用自己的停止入口。

## 工具和摘要详情

会话和历史记录用灯泡表示思考过程。检索项目时，`grep` 搜索内容，`find` 按模式查找文件，`ls` 列出目录。三者在工具行使用不同的图标和动作文案，在折叠的工具组中合并计数。查看完整记录时，内容搜索和文件查找均保留查询模式。 [工具分类](../../../crates/gupi-conversation/src/tool_presentation.rs) · [工具图标](../../../crates/gupi-conversation-ui/src/tool_icon.rs)

顶层工具按 toolCallId 合并调用、实时活动和持久结果，持久结果优先。缺调用记录的结果仍有入口，未取得结果的中断调用保持未完成。读取的文件名是 `SKILL.md` 时使用可用父目录作 Skill 名，图标语义由消息、面板和历史共用。压缩摘要保留独立的 Dialog。Read/Skill/Write 以路径和内容为主，Edit 优先用 Pi 返回的实际 diff，Shell 命令放在输出前。自定义结果按 Pi 内容块顺序显示。详情展示留存事实，查看不会重新执行工具或读取当前文件来补历史。 [详情 Dialog](../../../crates/gupi-conversation-ui/src/home/messages/details.rs) · [工具内容转换](../../../crates/gupi-conversation-ui/src/home/messages/tool_details.rs) · [图标](../../../crates/gupi-conversation-ui/src/tool_icon.rs)

Trace 的每条完成或失败工具行可以显示本次执行耗时。结果消息到达前读同一调用的 `tool_execution_end.durationMs`，结果到达后只读 `toolResult.durationMs`，重开历史使用同一规则。零毫秒有效，缺值、无效值、运行中和未完成省略。窄窗先缩短标题参数和失败摘录，工具动作和时间无法同行时，将耗时放到同一工具行的下一行。折叠或展开不改变耗时，子调用仍按各自的记录在详情中显示。父项、分组与整轮各自按自己的来源显示，直接 Shell 无工具行耗时。 [工具事件](../../../crates/gupi-conversation/src/conversation/execution.rs) · [工具行投影](../../../crates/gupi-conversation-ui/src/home/messages/tools.rs)

过程区用 [Trace](../../../crates/gupi-conversation-ui/src/components/trace.rs) 区分静态行和可展开行。仅有状态的工具没有操作入口。有补充内容时，点击标题在原处展开或收起，允许同时展开多项。开合状态跟随工具身份，追加输出、结束或失败不会自动打开完整记录。多项组共用一个最高 224 px 的纵向滚动区，预览默认折行。

[行内预览](../../../crates/gupi-conversation-ui/src/home/messages/tool_details/preview.rs) 最多显示 1 个逻辑行、120 个字素的输入。标题完整显示的单行路径或查询模式不再占用这部分空间。窗口变窄或字体放大使标题截断时，展开工具行即可查看被省略的输入。即使工具没有输出，也能找回完整路径或查询模式。输入超出预览上限时，可在“查看完整记录”中选取原文。

Bash 和 PowerShell 命令即使没有输出也能展开、查看和复制。已有输出时，标题中的单行短命令省略重复展示，复制命令的按钮放在输出栏。结果最多 4 个逻辑行、320 个字素，任一先到就截取。命令输出和失败结果取尾部，文件和搜索结果取开头。自动折行不增加逻辑行数。预览省略与 Pi 截断分别提示。长内容、混排、补丁、图片和嵌套调用可通过“查看完整记录”进入详情。

Bash 工具的行内预览和完整记录都显示 Pi 在 `details.fullOutputError` 提供的保存失败原因。实时更新、最终结果和重开的工具记录共用这个显示规则。命令状态依旧取 Pi 的工具结果。复制保留 Pi 返回的输出正文，单独的保存提示不会附加到复制文本。旧记录缺少保存原因时沿用已有的截断和路径提示。

[CodeBlock](../../../crates/gupi-conversation-ui/src/components/code_block.rs) 预览的复制按钮取该节全部已记录文本，选区复制只取选中文字。图片编码和额外元数据不进入复制。详情只订阅来源会话相关变化，复用已打开的文本状态，累计输出按可追加的前缀更新。滚动停在底部才跟随，选中文字或向上阅读时暂停。复制取点击时的完整当前文本，关闭 Dialog 释放观察并保留消息列表阅读位置。 [详情局部更新与回归](../../../crates/gupi-conversation-ui/src/home/messages/details.rs)

嵌套调用的实时活动沿显式 `parentToolCallId` 归属当前父工具，支持多级关系与并行父调用，未知父归属不猜测。父结果到达后用 Pi 的 `nestedCalls` 扁平摘要替代实时列表，重开后也以此为准。默认最近八条，可展开已记录的全部条目。名称、参数、状态、耗时和错误只使用 Pi 已提供的值，区分省略、未完成与摘要记录不完整。附加 JSON 的 `details.calls` 继续独立展示，不参与归并或身份匹配。 [嵌套归属及回归](../../../crates/gupi-conversation-ui/src/home/messages/nested_calls.rs)

## 独立 Shell

普通 Composer 聚焦、光标在起点、无选区且无 IME 组合时，ASCII `!` 进入独立 Shell 编辑器。紧接的第二个 `!` 切为不加入上下文，正文输入、选区调整或失焦结束这次机会。起点粘贴 `!`／`!!` 只消费本次粘贴的前缀及入口分隔空白。例如原草稿不动，粘贴 `!! pwd` 只把 `pwd` 放入 Shell。全文替换、历史召回和非入口位置保留文字行为。原普通草稿、附件、焦点恢复和撤销历史与 Shell 独立。 [Shell 入口与回归](../../../crates/gupi-conversation-ui/src/home/shell.rs)

Shell 使用 Kit Bash Editor 固定高度卡片和同一底栏。cwd 为实际执行目录，路径仅显示缩略，完整路径可通过提示查看。中性 Shell 标记与“加入上下文”开关指明执行模式。Enter 运行、Shift+Enter 换行，入口接受后清空本次输入并留在 Shell，拒绝时保留。已有浮层和 IME 先处理 Escape，Shell 的 Escape 依次处理查找、模型忙时的 `abort`、运行中的 Shell 停止及空闲返回。返回按钮及空输入 Backspace 亦可回普通输入。准备就绪后 Shell 可与模型运行并存，一个会话只允许一个活动 Shell。 [输入卡与键位](../../../crates/gupi-conversation-ui/src/home/shell.rs) · [Shell 提交](../../../crates/gupi-conversation/src/conversation/shell.rs)

“上一条命令／下一条命令”从命令面板调用。会话视图在内存保存最多 100 条已接受的命令和上下文选项，连续相同的正文与选项去重，浏览结束恢复此前编辑和选区。Editor 的上下方向键仍是光标移动。切换会话保持对应视图的 Shell 草稿，主动退出清空当前未提交 Shell 输入。Shell 及其召回不写入普通 DraftFile。

执行使用 Pi 的 `bash` 与 `abort_bash` RPC。`excludeFromContext` 只影响是否放进模型上下文，仍按 Pi 规则记入历史且不会发起模型回复。实时输出只接纳当前 binding 和请求 ID 的增量，缺 ID 的流事件不用于当前请求。缓存最近 64 KiB 并保留 UTF-8 边界，紧凑预览截到最近 80 行。直接 Shell 的复制按钮取命令、两个换行和去除终端控制符的全部已记录输出，预览截短不改变复制范围。停止确认后先显示停止中，最终响应决定退出码与取消，缺退出码保持未知。读取成功的同一绑定空闲历史才撤下其覆盖的临时结果。Pi 历史的 `bashExecution` 以原 ID 呈现，保留截断、排除上下文提示和可用的完整输出路径。连接失败或晚到结果遵循既有所有权和反馈，从不据此重新运行命令。 [RPC 请求](../../../crates/pi-rpc/src/client.rs) · [实时 Shell 与历史校准](../../../crates/gupi-conversation/src/conversation/shell.rs) · [输出行](../../../crates/gupi-conversation-ui/src/home/messages/shell.rs)

独立 Shell 从实时回包和历史 `bashExecution` 读取 `fullOutputError`。命令退出结果、取消、截断和保存失败原因各自显示。只在 Pi 返回非空完整输出路径时显示打开入口。旧记录缺少原因时保留原来的截断提示，复制仍包含现有输出。

自动化验证覆盖工具的实时归属到历史摘要、详情分区和复制、滚动跟随、Shell 结果接纳、重连复用请求 ID 与缓存边界。既有隔离 Pi 测试验证 Shell 无需模型回合也能回读历史，macOS 浅深色检查覆盖输入卡片、前缀、运行、停止和回正文。模型与 Shell 同跑时的原生 Escape 顺序、真实 IME 与其它键盘布局以各自实测为准。
