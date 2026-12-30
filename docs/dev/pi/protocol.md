# Pi 协议与桌面能力

[连接与就绪](lifecycle.md) · [会话目录](catalog.md) · [后续安排](../../roadmap.md) · [历史比对](../../history/pi.md)

下表记录 Gupi 消费的接口和已知边界。上游能力调查以 2026-10-04 的 Pi 1.0.2 为基线。Pi 1.8.0 与 1.12.0 的 RPC 实现、类型和两份 RPC 文档逐字节一致，会话格式仍为 v3。该比对限于正式 stdio 接口和会话版本。判断新版本新增能力时，仍需检查相关实现。 [Pi 1.8.0 RPC](https://github.com/earendil-works/pi/tree/v1.8.0/packages/coding-agent/src/modes/rpc) · [Pi 1.12.0 RPC](https://github.com/earendil-works/pi/tree/v1.12.0/packages/coding-agent/src/modes/rpc)

只统计产品实际使用的命令和事件。文件、CLI 和扩展实现的同类功能单独说明。传输层的 `request_raw`、测试夹具以及实验 Harness 不计入产品入口。

## 已有协议能力与 Gupi 接入

| 能力 | 正式源码与实际传输 | 应用如何处理 |
| --- | --- | --- |
| 每次输入的处理结果 | prompt 返回 handled / queued / started；steer、follow_up 返回 handled / queued | Client::prompt 已返回 typed InputDisposition，应用提交分支已消费；保留会话绑定、草稿版本和附件清理保护 |
| 嵌套工具的实时父子关系 | tool_execution_* 携带 parentToolCallId 和独立 toolCallId | execution 与 nested_calls 已接入父子归属及实时展示 |
| 嵌套调用的历史记录 | 父 toolResult 保存 nestedCalls: { calls, complete }；不保存完整子结果 | 已投影为有限历史记录；complete:false 保留不完整语义，不能承诺重启后恢复完整子输出 |
| 工具结构化输出与费用 | 实时工具结果可带 `structuredContent`、`isError` 和 usage；MCP 工具提供结构化 CallToolResult，嵌套模型用量计入父结果及 `get_session_stats` | 可补工具详情对结构化输出的读取；现有详情主要读 content/details。`structuredContent` 未由普通 ToolResultMessage 持久化，不能承诺它与实时事件在历史中一致；累计费用继续以 Pi stats 为准，不重复累加 nestedCalls |
| 内置 MCP / codemode / tool_search | Pi 负责连接、工具发现、执行和权限钩子；`get_commands` 可返回 `sourceInfo.path = builtin:mcp` 的 `/mcp` 扩展命令。RPC 下无参数 `/mcp` 降级为 notify，login/logout/reconnect 子命令支持无 TUI 调用；图形管理器仍属 TUI | 已配置的 Pi 能通过既有 RPC 执行这些工具，无需 Gupi 自建 MCP runtime。MCP/codemode 配置及包浏览管理已有图形入口，仍保留作用域、信任和手动重连边界。`builtin:*` 是来源标识，不能当成文件路径 |
| 首条用户消息及时落盘 | SessionManager 在第一条 user 或 assistant 消息出现时创建文件，setup 元数据独自不落盘；不再等待第一条 assistant 回复 | 解除普通持久会话首次回复前退出导致输入未保存的问题。Gupi 沿用 Pi 存储即可；临时会话的 `--no-session` 不持久化边界不受此修复影响 |
| 虚拟模型、图片/分类模型与 HTML 导出 | 虚拟模型可经既有聊天模型选择，实际回答记录物理模型；图片生成/分类是 ModelRuntime 与扩展能力，没有新增对应 RPC 命令。HTML 导出新增 display:false 插件消息的手动显隐 | 模型选择和 export_html 可复用已有入口；实际模型展示、图片/分类专用界面是可选范围，不能视为新增 stdio API。新的 provider_stream_event 仅发给扩展，不新增客户端事件 handler |

`disposition` 描述这一份输入的结果：`handled` 不要求这份输入产生 agent_start/agent_settled，但插件可以独立启动其他工作；`queued` 不保证条目仍留在队列，也不携带 ID；`started` 表示启动已获接受，不代表模型回答完成。运行状态继续由实际事件和 `agent_settled` 决定，不能从 handled 响应强制将已有运行设为空闲。

## RPC 命令接入

按命令名列出直接调用、文件或 CLI 接入，以及仍有差异的行为。

| RPC 命令 | Gupi 当前接入 | 未覆盖内容／处理判断 |
| --- | --- | --- |
| `prompt` | 直接调用；文字、图片、streamingBehavior 与 typed disposition | 已区分 handled / queued / started，运行状态仍依据 Pi 事件 |
| `abort` | 直接调用，停止当前会话并等待 Pi 空闲 | Pi 的 `abort()` 同时取消重试、压缩和分支摘要。模型轮次使用 `agent_settled.aborted` 区分正常完成与停止，请求成功回包可能随后到达。见[停止生成](../conversation/tools.md#停止生成) |
| `get_state` | 直接调用；握手、模型与会话状态、排队数量 | `steeringMode`、`followUpMode`、`messageCount` 留在 extra 中，未提供配置/统计展示；自动压缩状态已有上下文 tooltip |
| `get_commands` | 直接调用；插件命令、模板、Skill 候选，含加载的内置扩展命令 | 参数补全和插件键位不在返回值内；`builtin:*` 来源不代表本地资源文件；不返回 TUI 内置命令表 |
| `get_available_models`、`set_model` | 直接调用；模型选择器及模板任务覆盖 | 模型范围管理不等同于模型选择器 |
| `get_available_thinking_levels`、`set_thinking_level` | 直接调用；模型对应思考等级及模板任务覆盖 | TUI 保存默认思考等级是另一项配置行为，不由当前会话选择自动完成 |
| `compact` | 直接调用；手动压缩及停止 | 未暴露可选 `customInstructions`；自动压缩失败详情另见事件表 |
| `get_entries` | 直接调用；完整条目、历史树、消息投影 | 未用可选 `since` 增量读取；这是优化候选，不是缺少历史功能 |
| `get_fork_messages`、`fork` | 直接调用；指定用户消息分叉 | 不等同于在原文件任意树节点继续，见 RPC 缺口 |
| `clone` | 直接调用；复制当前会话 | 由 Pi 修改会话数据 |
| `export_html` | 直接调用；系统保存窗口指定 `outputPath` | 未用 Pi 自动选默认输出路径；无需为此另加入口。JSONL 导出属于文件能力 |
| `set_session_name` | 直接调用；离线会话也先连接 Pi，再执行改名 | 由 Pi 修改会话数据 |
| `get_session_stats` | 直接调用；token、费用、context 用量 | 身份、路径及消息/工具计数已在会话信息弹窗展示 |
| `steer`、`follow_up` | 未直接调用；通过 `prompt.streamingBehavior` 接入运行中 steer/follow-up | 已有主要提交能力；独立命令返回 handled/queued，不返回 started；始终入队语义不与 prompt 的空闲直接执行混同 |
| `new_session`、`switch_session` | 未直接调用；Gupi 新会话/恢复使用独立或复用实例，以及 `--session` | 已有多会话新建/恢复；不为用满 API 而强切一个 runtime。`parentSession` 也未作为普通新建参数提供 |
| `cycle_model`、`cycle_thinking_level` | 未直接调用；已有显式模型/思考选择器 | 无循环切换动作；是否需要快捷操作待选，不影响现有选择能力 |
| `get_tree` | 未直接调用；由 `get_entries` 在本地构建历史树 | 已有历史预览，不重复新增读取；节点续聊通过内置扩展命令实现 |
| `get_messages` | 未直接调用；消息界面由 entries 和实时事件构建 | 已有消息展示；若要查看 Pi 精确模型上下文再评估此接口，历史视图不等同于模型当前上下文 |
| `get_last_assistant_text` | 未直接调用；从实际执行分支的原始历史提取最后回答 | 0.87 的此 RPC 从 Pi 的上下文投影取值，受 context_edit 省略/替换影响，不再假定与界面最后可见回答始终一致。现有复制/回填继续以用户看到的回答为准 |
| `abort_retry` | 未直接调用；通用 `abort` 已会取消重试 | 仅缺“只取消重试”的专用动作，不能列为无法停止重试 |
| `clear_queue` | 直接调用；清空全部、全部文字取回草稿 | 返回值仅含两类文字数组，排队图片无法恢复；逐条操作继续延后 |
| `set_steering_mode`、`set_follow_up_mode` | 队列模式已有设置入口，通过 Pi 设置文件管理 | 保留设置的保存与手动重连规则，不冒充纯临时会话字段 |
| `set_auto_compaction` | 自动压缩已有设置入口，通过 Pi 设置文件管理 | Pi 拥有执行和配置解释 |
| `set_auto_retry` | 自动重试已有设置入口，通过 Pi 设置文件管理 | Pi 拥有执行和配置解释 |
| `bash`、`abort_bash` | 已由 Bash Shell 接入用户命令执行、中止与输出流 | 独立 Shell 回包与 `bashExecution` 历史中的可选 `fullOutputPath` 和 `fullOutputError` 分别表示保存路径和失败原因。工具 Bash 从 `details` 读取对应字段。保留 ! / !!、excludeFromContext 和取消语义 |

## 实时事件接入

`pi-rpc::Event::Agent` 会保留原始 JSON，但 Gupi 只对部分 kind 更新状态。下表覆盖 24 种事件名（含 `extension_error`），不把原样传输当作界面已消费。

| 事件 | 当前行为 | 剩余内容／判断 |
| --- | --- | --- |
| `agent_start`、`agent_end`、`agent_settled` | start 更新运行状态；settled 定向校准并收尾；end 不单独触发回读 | 已有；不把 prompt 接受当作任务结束 |
| `turn_start`、`turn_end` | 没有单独 handler；消息和工具使用更细粒度事件 | 暂无独立轮次 UI 需求，不仅为了消费事件增加界面 |
| `message_start`、`message_update`、`message_end` | 接入消息增量、思考、文字、工具调用及结束校准 | 已有；特定消息种类的展示不能因此一概视为完整 |
| `tool_execution_start`、`tool_execution_update`、`tool_execution_end` | 已接入工具状态、结果卡片与 parentToolCallId 实时父子关系 | 历史 nestedCalls 展示有限记录；structuredContent 专用展示未接入，不继承 TUI renderer |
| `compaction_start`、`compaction_end` | 更新压缩状态并刷新历史；保留未取消且不再重试的自动压缩失败详情 | 手动压缩以 RPC 结果提示，避免与事件双报；中间重试/取消不增加最终失败通知 |
| `auto_retry_start`、`auto_retry_end` | 已更新 retrying、尝试次数、等待倒计时及原因 | 重试等待不回读正文；最终错误按提醒策略投递，中间重试不逐次通知 |
| `queue_update` | 已消费，实时同步两类文字和 pending 数量 | 队列可折叠查看；状态快照仅能补充数量，逐条操作和完整附件仍受协议限制 |
| `entry_appended` | 已接入来源会话的历史/用量同步 | Pi 0.87.0 的边界钩子还可追加 custom_message、context_edit、compaction；已有定向校准保留。display:true 插件消息已接入正文，不将所有结构条目都当成聊天消息 |
| `session_info_changed`、`thinking_level_changed` | 已接入名称、思考等级与定向状态校准 | 保留清空名称语义及模型设置请求与事件的竞态保护，不因此扫描全部目录 |
| `summarization_retry_scheduled`、`summarization_retry_attempt_start`、`summarization_retry_finished` | 已接入独立的摘要重试等待阶段 | 本地倒计时；实际尝试开始/结束清理本阶段，不误清普通模型重试或将其当作整个任务结束 |
| `bash_execution_update` | [会话事件入口](../../../crates/gupi-conversation/src/conversation.rs)按请求 ID 追加[独立 Shell](../conversation/tools.md#独立-shell)的输出增量 | ID 缺失或与当前命令不符时忽略。模型工具的输出使用 `tool_execution_update` |
| `extension_error` | 来源会话保留错误详情并按插件提醒路由 | 不改变任务结果；实现与原生验证边界见 [通知设计](../platform/notifications.md) |

### 事件同步、错误提示与局部刷新

消息投影和刷新边界见[消息呈现](../conversation/messages.md)。错误、扩展提示、待答与完成事件归入应用提醒，阅读计数独立于业务状态。点击通知回到来源，不隐式重连。

## 扩展 UI 接入

四类问答和五类内容更新的路由、超时与恢复规则见[扩展交互](../conversation/extension-ui.md)。问答回复使用原请求 ID 和 `value`、`confirmed` 或 `cancelled`。回复信封 `extension_ui_response` 不计入 33 个命令。

`set_editor_text` 替换编辑内容，按[草稿召回规则](../conversation/composer.md#提交与召回)处理已有引用。扩展通过 `pasteToEditor` 请求粘贴时，RPC 也会降级为整段回填，不能按当前光标插入。

## 队列边界

- **已经提供**：运行中提交 steer/follow-up、每份输入的 disposition、`queue_update` 两类排队文本、`clear_queue` 清空并返回文本、两个队列模式 setter。用户已确认逐条返回草稿、编辑和删除的设计目标，详见[队列接口研究](../../history/pi.md)；disposition 不提供队列身份，现有接口尚不足以直接实现完整目标。
- **没有专用 RPC**：无副作用主动读取队列的 `get_queue`、按消息 ID 修改/删除某一项、包含图片等附件的完整队列快照。事件和清空结果只有字符串数组，不能声称能够无损恢复排队图片。
- TUI 的“编辑排队消息”实际是将全部队列取出、拼接进编辑器，不是任意逐条在线编辑 API。不要把候选功能写成上游已经提供。
- 当时的 Pi 实验 Harness 已有 entryId、完整消息与 cancelQueued，但 coding-agent RPC 尚未接入；公开扩展 API 也不能操作已排队单条。具体可行性、消费竞态和推荐契约见[队列接口研究](../../history/pi.md)，不据此维护第二套客户端队列。
- TUI 在压缩期间另有界面层 `compactionQueuedMessages`；Gupi 当前压缩时限制发送。若允许此时暂存输入，需要另行设计客户端队列与失败恢复。

## 原生 RPC 的主要缺口

| 能力 | 源码事实 | Gupi 的影响 |
| --- | --- | --- |
| 插件子命令／参数补全 | v1.0.2 的 `get_commands` 仅返回名称、描述、来源；TUI 直接调用插件 `getArgumentCompletions(argumentPrefix)`，标准 RPC 没有对应查询，`addAutocompleteProvider` 仍为空实现 | Gupi 已能补全命令名，参数仍需手动输入；[Gupi #19](https://github.com/suxiaoshao/gupi/issues/19) 的参数补全等待正式 RPC 契约，不硬编码插件参数或自建私有桥接 |
| 插件自定义快捷键 | RPC 不枚举、不触发 `registerShortcut` 的回调；`onTerminalInput` 为空实现 | 无法自动继承插件快捷键；Gupi 自己的 action/keybinding 不受影响 |
| 插件自定义 UI | `custom` 返回 undefined；header/footer/editor 和 widget 组件工厂不传输 | 无法直接复用任意 TUI 弹层、阅读器和组件；插件需提供标准 RPC 降级路径 |
| 插件自定义消息／工具渲染 | `renderCall`、`renderResult`、message renderer 及 1.0.1 新增的 `registerToolRenderer` 都提供本地 TUI 渲染，RPC 只传输事件数据 | 可显示文本、工具数据，无法自动继承插件渲染函数 |
| 组合问卷 | `select` 是字符串选项和单字符串返回，没有原生多选、附加说明、多字段 schema | 不能通用推断问卷结构；只能由插件顺序调用标准交互或解析输入文本 |
| 插件读取输入、粘贴语义 | `getEditorText` 返回空字符串，`pasteToEditor` 降级到 `setEditorText`；AbortSignal 取消问答不发送专用撤销事件 | 插件读不到宿主正文；粘贴退化为替换文字；当前处理已传 timeout 和来源关闭，不能即时感知未传输的插件主动撤销 |
| 插件控制显示细节 | 工作提示／动画、隐藏思考标签、主题查询／切换、工具展开 API 在 RPC 下为空或不支持 | 插件设置无法驱动宿主；Gupi 自己实现对应显示能力仍可行 |
| 同文件树节点续聊 | 有 get_entries/get_tree/fork，没有直接 navigate_tree RPC | 历史预览、用户消息 fork 与同文件节点续聊已有；后者通过随 Gupi 加载的公开扩展命令调用 navigateTree；导航总结／标签未接入 |
| 进程内资源重载 | 没有直接 reload RPC | Gupi 采用重启连接，不能完整保留原进程插件内存及生命周期 |

树导航和 reload 已在 RPC 模式的扩展命令上下文中绑定到 Pi 核心。因此“缺直接 RPC”不等于核心不支持；Gupi 的内置 `gupi-continue` 扩展命令现已调用公开 `ctx.navigateTree`，通过标准 `prompt` 与 `set_editor_text` 接入历史节点续聊；进程内 reload 尚未接入。扩展不修改用户 Pi 配置、不增加私有 RPC 消息，也不直接写会话文件。

### Pi 源码入口

- `packages/coding-agent/src/modes/rpc/rpc-types.ts`：客户端命令及九类扩展 UI 消息。
- `packages/coding-agent/src/modes/rpc/rpc-mode.ts`：空实现、get_commands，以及扩展上下文的 navigateTree/reload 绑定。
- `packages/coding-agent/src/core/extensions/types.ts`：插件补全、快捷键和 TUI 渲染函数契约。
- `packages/coding-agent/src/modes/interactive/interactive-mode.ts`：TUI 补全与快捷键接入。

## 文件、CLI 与应用管理入口

| 能力 | 可用基础与边界 |
| --- | --- |
| 插件／包管理 | 通过 [Pi CLI 和作用域配置](../resources/packages.md)管理个人与项目包的安装、更新、移除及资源启停 |
| Skill、模板、全局提示词管理 | 使用[资源文件与配置](../resources/project-files.md)管理个人和项目资源以及 SYSTEM.md/APPEND_SYSTEM.md；包内资源只读，修改后由用户手动刷新会话 |
| Pi 设置、模型范围管理 | 已由 Pi 文件和共享 Form 管理，保留继承、冲突与保存边界；不依赖通用设置编辑 RPC |
| MCP、codemode 配置 | 已接入 mcp.json、defaultTools/codemode 与 pi mcp CLI；保留作用域、信任和手动重连规则 |
| 登录／退出登录、信任管理 | API Key 文件管理、项目信任及 MCP 检查/登录已有入口；提供方 OAuth 仍由 Pi TUI 完成，没有完整标准 RPC 授权工作流 |
| JSONL 导入导出、分享 | 可由应用提供文件管理或发布能力；不属于复用一个现成 RPC 的工作 |
| 参数表单、必填项及忙碌可用性 | get_commands 缺少结构化元数据，无法自动生成可靠 UI；不自行猜测 |

## TUI 客户端能力差距

| 功能 | Gupi 当前情况 | 判断 |
| --- | --- | --- |
| 输入历史、外部编辑器、路径补全 | `@` 文件/目录候选和原子路径标签、系统选择器/拖入/粘贴、图片附件均已接入；[按会话召回输入](../conversation/composer.md#提交与召回)已支持 | 外部编辑器仍是独立候选 |
| 工具统一展开、思考显示切换、历史树筛选 | 已有逐项折叠、三级历史详情与树预览；TUI 的特定全局动作/仅用户/仅标签筛选不完全对应 | 现有能力可用，是否增加这些操作待选，不因快捷键名字不同判缺失 |
| 会话选择器命名筛选、排序切换、路径显示 | 已有目录分组、搜索、时间排序、路径操作 | 不需新 RPC；额外筛选/排序选项属于体验候选 |
| 正文搜索、会话信息页、`hotkeys` 别名、Pi changelog 入口 | 当前执行分支的正文查找、会话信息弹窗和快捷键设置均已有；别名与 changelog 入口未接 | 后两项为未选择的入口完善，见 [命令与动作](../workspace/commands.md)；无障碍定位的复测条件见[路线图](../../roadmap.md) |
| 终端挂起、终端主题/按键协议/全屏与滚屏控制 | 原生桌面窗口已有自身的窗口、主题和剪贴板机制 | TUI 专属机制，不列为桌面缺陷 |

## 实验协议的边界

Pi 的 `packages/protocol`、`packages/server`、`packages/durable` 和实验 Harness 是另一层架构。标准 coding-agent stdio 仍走 RPC mode；研究这些设施时应检查实际 SDK 接线、发行入口与协议契约，不以目录存在、包版本号或底层 JSONL 存储支持推断 Gupi 已可使用。当前使用标准 RPC 与 Pi 的公开扩展接口，不采用社区 fork 或自建 RPC 协议。内置扩展的唯一新增能力为[同文件历史节点续聊](../workspace/history.md#预览之后如何继续)。

## 代码入口

应用入口：[typed RPC](../../../crates/pi-rpc/src/protocol.rs)、[Client](../../../crates/pi-rpc/src/client.rs)、[会话事件与提交](../../../crates/gupi-conversation/src/conversation.rs)、[定向回读](../../../crates/gupi-conversation/src/conversation/reads.rs)、[输入区](../../../crates/gupi-conversation-ui/src/home/composer.rs)、[会话信息](../../../crates/gupi-conversation-ui/src/home/session_info.rs)、[全局模板任务](../../../src/app/shortcuts.rs)。
