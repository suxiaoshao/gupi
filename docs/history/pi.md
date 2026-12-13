# Pi 协议研究依据

本页用于解释已知版本差异，应用行为见[协议接入](../dev/pi/protocol.md)。

历史协议研究（2026-10-04）基于 Gupi `69728ad`、Pi v1.0.2 `cd32f7725fdbddbaecdff5b1e68491563394e0ca` 和当时 main `200387122ca450d6387f033949423114a270b96c`；当时本机 Pi 为 1.0.2。

## 历史协议基线（2026-10-04）

| 检查 | 结论 |
| --- | --- |
| v0.99.1 → v1.0.2 | RPC 目录、静态 TUI 内置命令表、SessionManager、嵌套调用记录及 agent-loop 无差异；仍为 33 个命令、24 种事件名、9 类扩展 UI 和 24 项 TUI 内置命令。SDK/AgentSession 的工具装载与扩展工具渲染接口有变化，不能将数量不变理解为全部行为不变 |
| v1.0.2 → 已核对 main | 上述 RPC、SDK、AgentSession、扩展类型与内置命令表无差异；当时 main 的未发行日志不构成额外 RPC 能力 |
| SDK 与实验协议 | `sdk.ts` 仍构造 `new Agent(...)`；实验 Harness 的队列 ID、完整消息与 cancelQueued 不能作为标准 RPC 可用接口。底层 durable/protocol/server 不改变当前接入契约 |
| 当时的 Gupi 接入核对 | disposition、parentToolCallId、nestedCalls 已有正式消费者；structuredContent 尚无专用展示，插件参数查询仍无 RPC |

当时的 [24 项 TUI 命令对照](https://github.com/suxiaoshao/gupi/blob/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/issue-226/builtin-commands.md)保留了各项命令的实现依据。后续新增了 [Pi 设置](../dev/settings/pi-configuration.md)和模型范围管理，当前应用入口见[命令面板](../dev/workspace/commands.md)。

## Pi 1.0 系列变化与边界

| 变化 | 对 Gupi 的意义 |
| --- | --- |
| MCP 项目覆盖 | `.pi/mcp.json` 可对个人服务器覆盖 enabled/exposure/toolExposure；仍是 Pi 配置能力，没有新增管理 RPC。Gupi 已按字段、继承和作用域接入配置界面 |
| 工具装载与 MCP 延迟连接 | Pi 修复恢复会话时尚未注册的工具装载，并在进程内 reload 时接入新增 defaultTools；非 direct MCP 连接可延后。Gupi 继续由 Pi 管理执行，不将自己的重启连接写成等价的进程内 reload |
| `registerToolRenderer()` | 扩展可为尚未注册的工具提供 TUI 渲染，包括恢复后的 MCP 工具。渲染函数仍不经 RPC 传输，未解除桌面宿主的自定义 renderer 缺口 |
| `samplingParamsByThinkingLevel` | v1.0.2 在 models.json 中支持按思考等级设置 OpenAI 兼容 API 的采样参数；由 Pi 解释配置，不增加客户端命令或要求 Gupi 复制 provider 规则 |
| OAuth、分类模型与安装方式 | MCP CIMD、登录修复、新分类模型与 Nix/安装渠道不提供新的标准 RPC UI；认证、安装和模型执行仍遵循已有职责边界 |

## Pi 0.99.1 的离线实验

2026-09-30 使用当时安装的 0.99.1、隔离 agent/cwd/session 目录、`--offline`、显式临时扩展和本地模拟 provider 完成协议检查，无真实模型或 MCP 网络请求：验证扩展命令/input handler 的 handled、输入变换后的 steer/follow-up queued、普通 prompt started、运行中 prompt queued，以及 clear_queue 返回变换后的文字；验证首条 user 在 assistant 回复前已落盘；验证子调用事件的 parentToolCallId/structuredContent 和 get_entries 中父结果的 nestedCalls。此为 Pi 协议验证，不是 Gupi 原生界面或应用适配验收。

## Pi 0.87 语义变化与接入

| 变化 | 当前代码核对与结论 |
| --- | --- |
| `context_edit` / canonical session context | Pi 用 append-only 记录省略或替换模型上下文贡献，原始历史不改。Gupi 的开放 SessionEntry 类型保留字段，历史“全部”中作为通用事件，正文不应用这些编辑，符合原始对话阅读语义。不要把它误当成删除聊天消息，也不另造上下文调度器；专门展示“对模型已隐藏/替换”属于可选产品范围。 |
| 可执行插件边界 | `turn_end` 新字段、`agent_before_settle` 和 `context_with_system` 属于扩展层；后两者不是新增的 stdio RPC 客户端事件。RPC 继续转发 AgentSessionEvent，不能因为 release 的 ExtensionEvent union 增加成员就给客户端虚构 handler。Gupi 继续以 agent_settled 收尾，符合插件可能延续运行的语义。 |
| `entry_appended` 的更多来源 | 边界提交可能包含 custom、custom_message、context_edit、compaction，失败恢复也会追加 context_edit。Gupi 已为任意 entry_appended 定向回读历史和用量；需区分“数据已同步”与“正文是否显示”。display:true custom_message 已独立展示，display:false 保留原历史但不显示正文；普通结构元数据不应一律变成气泡。 |
| retain-none 压缩 | Pi 将压缩记录自身 ID 作为 firstKeptEntryId。Gupi 展示原始历史和压缩摘要，不在 GUI 复刻 Pi 上下文裁剪；不据此删除压缩前消息。此新形态尚未单独进行运行中兼容验收。 |
| 按模型图片处理 | AgentSession 已根据当前模型 inputLimits.images.resize 和 images.autoResize 归一化 RPC prompt 图片，之后才构建持久用户消息；CLI/read/工具图片也复用 Pi 的策略。Gupi 继续发送原始字节、保留原图预览，不复制这些限制。恢复历史中的图像可能已由 Pi 处理，不能承诺一定等于导入原图。 |
| TUI `/bug` | 内置命令从 23 增至 24，没有对应 RPC。诊断上传/本地 ZIP 导出属于独立产品与数据范围，不自动给 Gupi 增加上报功能。 |

## 早期进程证据

[探测与启动研究](https://github.com/suxiaoshao/gupi/blob/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/issue-218/pi-evidence.md)来自静态阅读。另有 [Pi 0.85.1 的启动、扩展往返、双实例和关闭实验](https://github.com/suxiaoshao/gpui/blob/ca2c45f9bd96d24e06acfb7f445dcd2f6227273d/docs/dev/issue-219/README.md#实现依据与已知限制)。应用当前的就绪条件和退出时序见[进程生命周期](../dev/pi/lifecycle.md)。

## 上游参考

以下讨论用于追溯当时的设计选择。采用新能力前应重新核对正式版本。

| 缺口 | 历史方案／讨论 | 使用边界 |
| --- | --- | --- |
| 参数补全 | [#7621](https://github.com/earendil-works/pi/pull/7621) | get_argument_completions 的历史实现参考；正式 v1.0.2 和已核对 main 仍无该命令 |
| 同文件树导航 | [#1762](https://github.com/earendil-works/pi/pull/1762) | 区分导航与另建文件 fork；当前没有公开 navigate_tree RPC |
| 更广的 Web GUI/RPC 接口 | [#8840](https://github.com/earendil-works/pi/pull/8840) | 社区私有协议参考，不作为官方能力或替换依赖依据 |
| 输入处理结果 | [#9098](https://github.com/earendil-works/pi/issues/9098)、[#9803](https://github.com/earendil-works/pi/issues/9803) | 正式 0.99 已提供 disposition，以发布源码为准；该字段不携带逐项身份或完整队列，不作为单条编辑/删除接口 |

- 正式 [v1.0.2 release](https://github.com/earendil-works/pi/releases/tag/v1.0.2) 与 [CHANGELOG](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/CHANGELOG.md)。旧协议比较基线为 [v0.87.1](https://github.com/earendil-works/pi/tree/f07218c4d4bbc12bef056a7058c3dd49dfe41abe)。
- [RPC 类型](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/src/modes/rpc/rpc-types.ts)、[分发/扩展降级](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/src/modes/rpc/rpc-mode.ts)、[SDK](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/src/core/sdk.ts)。
- [AgentSession](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/src/core/agent-session.ts)、[SessionManager](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/src/core/session-manager.ts)、[扩展 API](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/src/core/extensions/types.ts)。
- [嵌套调用与记录上限](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/src/core/nested-tool-calls.ts)、[工具结果消息构造](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/agent/src/agent-loop.ts)、[MCP 扩展与 RPC 降级](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/src/extensions/mcp/index.ts)。
- [已核对 main](https://github.com/earendil-works/pi/tree/200387122ca450d6387f033949423114a270b96c)。官方协议文档为 [RPC commands](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/docs/rpc-commands.md) 和 [Extension UI](https://github.com/earendil-works/pi/blob/cd32f7725fdbddbaecdff5b1e68491563394e0ca/packages/coding-agent/docs/rpc-extension-ui.md)；字段可用性另以类型、实现和运行结果核对。

升级复核时先比较正式标签与 main 的 rpc-types/rpc-mode、SDK、事件及历史格式，再核对 Gupi 实际调用与消息投影。版本号、PR 合并日期和社区自述不能替代发布源码和针对性运行证据。

## 队列的逐项操作

当时的标准 RPC 只返回两类文本列表。相同文本可能来自不同输入，读取到修改之间队首也可能已被消费。按下标猜测身份、清空再重排都会改变正在执行的任务，附件也无法无损还原。逐项编辑需要稳定标识、内容快照和有明确竞争结果的原子操作。详见[当时的方案与竞态分析](https://github.com/suxiaoshao/gupi/blob/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/issue-222/queue-composer.md)。

## 图片与附件

2026 年 9 月核对的 Pi 0.87 会根据模型与配置处理 RPC 原图，再构建用户消息。这解释了[发送与恢复](../gui-boundary.md#图片从选择到恢复)的差异。独立建仓前曾在 macOS 隔离窗口验证原图加载、缩放、关闭、焦点恢复和临时文件释放。详见[原始验证范围](https://github.com/suxiaoshao/gupi/blob/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/gui-boundary.md#迁移前验证记录)。
