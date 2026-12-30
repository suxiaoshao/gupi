# 消息呈现、事件与诊断

## 消息来源与顺序

`ConversationState` 管理会话、当前连接归属和变更批次，`Session` 持有历史、实时消息及工具活动。`HomeView` 为当前会话与预览路径生成显示行，阅读状态归会话视图。普通消息使用稳定身份投影。保存的 Pi 条目与实时内容收敛时，同一次工具调用仍可从原详情入口读取。MessageScroller 在底部跟随新增与流式文字，向上阅读时保留行和行内偏移，行消失时走组件的替换语义。返回底部可恢复跟随。 [会话状态](../../../crates/gupi-conversation/src/conversation.rs) · [历史投影](../../../crates/gupi-conversation/src/history.rs) · [消息行](../../../crates/gupi-conversation-ui/src/home/messages.rs) · [滚动锚点](../../../crates/gupi-conversation-ui/src/home/messages/row_sync.rs)

用户消息使用靠右的 Kit 消息气泡，气泡内正文左对齐。完整的 Skill 指令显示名称、来源和默认收起的快照，用户参数正常呈现。“打开文件”读当前磁盘版本，展开的历史原文取自该消息。模板历史通常只有展开后的正文，使用实际身份资料，避免按正文猜模板。完整路径引用行和明确的本地文件链接可显示资源按钮，普通段落中的任意 `@文字`、代码和未知命令按原样展示。发送后的 B1 引用使用 Kit 的标准 `blockquote_style`，按来源、原文、评论呈现并保留子块来源映射、跨块选择复制与查找。整条消息复制使用原文。用户图片可独立预览，远程图片地址不产生网络读取。 [资源投影](../../../crates/gupi-conversation-ui/src/home/messages/resources.rs) · [Markdown 与高亮](../../../crates/gupi-conversation-ui/src/home/messages/markdown.rs) · [消息图片](../../../crates/gupi-conversation-ui/src/home/messages/images.rs)

Pi 插件的 `custom_message` 条目以稳定 entry ID 投影。仅 `display:true` 进入正文，隐藏条目仍留在 Pi 历史并保有原业务含义。实时 custom 消息结束和条目追加驱动所属会话合并回读，未使用普通消息的 role、时间或正文匹配这些条目。相同文本的不同条目可同时显示。独立插件消息以 customType 标识类别，保留文字与图片的块顺序，处在折叠过程之外。消息分段保持 Pi 轮次、工具关联和最终回答选择。附加 details 不混入正文复制，插件消息不进入正文查找。未落盘不影响已有权威 entries 的呈现。 [历史解析](../../../crates/gupi-conversation/src/history.rs) · [实时消息](../../../crates/gupi-conversation/src/conversation/messages.rs) · [插件消息](../../../crates/gupi-conversation-ui/src/home/messages/plugin.rs) · [轮次投影](../../../crates/gupi-conversation-ui/src/home/messages/activity.rs)

压缩摘要及历史中的分支摘要保留独立条目。压缩摘要入口打开专用 Dialog，查看可选择的 Markdown、“复制全部”使用原始摘要，查看不会改动运行或折叠其它消息。历史定位打开必要的过程或分组并定位实际消息入口，详情由用户随后打开。 [摘要与详情](../../../crates/gupi-conversation-ui/src/home/messages/details.rs) · [历史定位](../../../crates/gupi-conversation-ui/src/home/history.rs)

从历史列表或树主动定位时，已露出的目标左侧显示一条短线并在默认 280 ms 内淡出。唯一可展开的工具定位到标题，组内滚动完成后才显示短线。其他定位标示消息行的可见起点。短线随本次定位结束，滚动、切会话或返回当前分支后消失。被遮住的目标和减少动态模式直接沿用即时定位。 [落点提示](../../../crates/gupi-conversation-ui/src/home/messages/landing.rs)

## 事件与局部更新

会话变更在同一个 GPUI 更新批次合并，区分来源会话、正文、控件、统计、导航和目录。正文的结构更新确实改变时才更新投影，折叠、图片加载和解析后的尺寸变化按稳定消息行标识重测。后台会话的正文变化留在其所属视图。正文高亮和运行计时走各自的局部通知，保留必要的布局与绘制。 [事件路由](../../../crates/gupi-conversation/src/conversation.rs) · [消息视口](../../../crates/gupi-conversation-ui/src/home/messages/viewport.rs)

| Pi 事件或读取 | 界面与数据边界 |
| --- | --- |
| `message_*`、`tool_execution_*` | 更新所属消息或工具活动。流式增量复用实时内容，最终按需要合并历史 |
| `entry_appended` 与 custom 消息事件 | 合并所属会话的历史回读。usage 条目另影响累计统计，保留未来条目的回读能力 |
| `session_info_changed`、`thinking_level_changed` | 更新来源会话名称或思考选择，必要时定向校准。模型设置命令仍有独立版本和最终读取 |
| `queue_update` | 更新文字队列、数量和控件。普通队列变化不刷新未变化的正文或使有效统计失效 |
| `compaction_*`、重试事件 | 维护所属阶段。压缩成功按来源校准历史和用量，模型重试与摘要重试各有自己的截止时间 |
| `agent_end`、`agent_settled` | 以 settled 为普通整轮收尾和定向校准点。独立命令、直接 Shell 等按实际响应收尾 |

核心读取区分 State、History 和 Full。读取任务捕获会话与连接 binding，并用不同修订保护读取所依赖的数据。运行期间若普通增量先到，可在绑定与历史版本仍有效时接纳 entries，保留较新的实时正文、工具及状态。较旧回包不写入切换后的会话。合并同一资源的在途与待补读，失败保留此前内容并呈现局部错误。会话完成只校准本会话；外部会话发现走目录专题。 [读取范围](../../../crates/gupi-conversation/src/conversation/loading.rs) · [统计和模型读取](../../../crates/gupi-conversation/src/conversation/reads.rs) · [会话目录](../pi/catalog.md)

## 会话信息与失败

会话菜单与命令面板可打开信息 Dialog，按来源会话读取已缓存的名称、Pi ID、cwd、文件位置、模型、思考、上下文和累计统计。路径可复制并按可用性提供定位。缺失数值显示未知或加载状态，临时及未落盘会话表达实际保存状态。Pi 累计统计涵盖该会话文件的分支历史与 usage，当前上下文使用量对应当前执行上下文。打开弹窗复用已有读取和事件，仅检查可用路径，不增加常驻轮询。 [会话信息](../../../crates/gupi-conversation-ui/src/home/session_info.rs)

某条有正文的成功回答确认结束后，若本条 `responseModel` 与 `model` 不同，页脚显示供应商报告的响应 ID，用量卡分别显示请求模型、响应模型及本条服务商。不同的 ID 即使用量缺失也可查阅。相同、空白或缺字段时沿用原模型信息。中止、失败和仅调用工具的快照不显示响应标记。切换会话模型、重试或看其他分支时，每个页脚只使用该条消息自己的最终快照。供应商报告值保留原来的 ID 结构，无法据此推断当时选中的虚拟模型或实际部署。 [回复元信息](../../../crates/gupi-conversation-ui/src/home/messages/metadata.rs) · [回复页脚](../../../crates/gupi-conversation-ui/src/home/messages/actions.rs)

启动、会话准备、异常退出、读取、提交拒绝与最终模型失败使用现有本地结构化日志。记录固定阶段、错误类别、进程实例和 binding，Pi session ID 已知时才记录，退出状态按已有值保留。内部路径型 key、RPC payload、命令、原始错误、stderr、提示正文、工具参数与凭据均在该诊断边界以外。主动停止、过期响应以及中间自动重试按其真实语义处理。界面错误和 Pi 会话文件继续使用各自原有路径。 [会话诊断与回归](../../../crates/gupi-conversation/src/conversation/diagnostics.rs) · [安全错误分类](../../../crates/pi-rpc/src/error.rs) · [本地日志](../../../src/app/logging.rs)

既有回归覆盖流式与历史回读交错、来源隔离、重复插件条目、局部重测及安全元数据。macOS 隔离 Pi 的扩展场景曾观察两条可见插件消息、交错文字和图片以及信息弹窗，未调用模型。运行中详情跟随及临时窗口详情的 Escape 主要由组件回归覆盖。整应用性能和其他平台实际交互按各自实测范围报告。
