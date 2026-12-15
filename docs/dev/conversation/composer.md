# 输入、资源与引用

## 草稿与编辑

`Session` 持有带修订号的有序 `Draft`。文字保留原字节，文件、目录、Skill 和模板引用保留发送文字与资源身份，引用卡片保留冻结的快照与已保存评论。会话视图负责焦点、选区、原生 IME、几何和撤销。普通草稿以版本化 `document` 保存节点，旧的 `draft + quotes` 读取时按旧发送顺序迁移为引用在前、正文在后。重启恢复文档，选区几何、IME、撤销栈及来源高亮属于视图生命周期。临时会话的草稿和普通输入历史留在内存。 [草稿模型](../../../crates/gupi-conversation/src/draft.rs) · [持久化和提交](../../../crates/gupi-conversation/src/conversation.rs)

编辑器使用 Kit 公开的编辑宿主、文本几何和原生输入接口。文字按原文编辑，Markdown 渲染在发送后的阅读区发生。文件与命令节点作为原子编辑单元，引用独占一个块。添加、删除、补全和保存评论进入同一撤销历史，删除卡片仅移除节点并保留相邻原文字节。复制输出可读的发送文字。组合输入期间保留平台输入法的按键处理，绘制逐视觉行的预编辑下划线。光标按字形或节点可见边缘及软换行亲和性定位，物理像素对齐，按主题节奏闪烁，编辑、移动或预编辑后短暂常亮。 [编辑](../../../crates/gupi-conversation-ui/src/home/editor.rs) · [布局](../../../crates/gupi-conversation-ui/src/home/editor/layout.rs) · [原生输入](../../../crates/gupi-conversation-ui/src/home/editor/native.rs) · [光标时序](../../../crates/gupi-conversation-ui/src/home/editor/blink.rs)

普通输入框与消息列共用 51.25rem 最大宽度，正文为 0.875rem，行高 1.25rem，两至八行后内部滚动，底栏固定。左侧提供附件、模型和思考等级，右侧提供累计 Token、上下文圆环及发送控件，窄窗先收让 Token 读数。上下文圆环使用 Pi 当前上下文数据，百分比未知时显示中性轮廓。累计用量保留输入、输出、缓存读写和 Pi 统计费用，详情以最近助手条目的实际 usage 推导缓存命中率。空文档提示 `/` 命令与 `@` 文件。发送拒绝在输入区上方显示可关闭的提示，引用边界错误标记具体卡片。 [普通输入壳](../../../crates/gupi-conversation-ui/src/composer.rs) · [会话输入区](../../../crates/gupi-conversation-ui/src/home/composer.rs) · [用量](../../../crates/gupi-conversation-ui/src/home/composer/metrics.rs)

## 资源与补全

正文 `/` 和 `@` 从可编辑文本段触发补全，使用当前触发字形定位。全局命令面板仍使用 Dialog。命令面板区分选择输入资源和执行应用或扩展动作。选择 Skill 或模板只在输入框补入命令及一个普通空格，一次撤销可恢复原稿。已有合法开头命令只替换开头资源节点及分隔空格，保留参数和附件。未知命令按原文字保留。同名候选遵循 Pi 返回顺序，原始命令交给 Pi 的扩展、输入钩子与展开链路。 [命令面板](../../../crates/gupi-conversation-ui/src/command_palette.rs) · [斜杠入口](../../../crates/gupi-conversation-ui/src/home/slash.rs) · [命令识别和参数分析](../../../crates/gupi-resources/src/composer_resources.rs)

文件候选在后台发现，默认从会话 cwd 搜索，可用相对、绝对或 `~/` 目录前缀改变起点。扫描采用 ignore 与 `.fdignore`，可查隐藏项并沿符号链接搜索，排除 `.git`。最多呈现 20 项，完整路径保持候选身份，切换查询或会话后忽略旧结果。点选、系统选择器、拖入和粘贴均支持目录，文件引用就地替换选区或 `@查询`，正文和多个路径保留先后顺序。路径需要空格或引号时使用 Pi 兼容的参数引号，无法成为节点的路径保留可编辑原文。资源节点使用 Kit `InputToken::label`，外层保留打开动作、可访问名称与完整提示。 [候选文件](../../../crates/gupi-conversation-ui/src/command_palette/files.rs) · [资源插入](../../../crates/gupi-conversation-ui/src/home/resource.rs)

`@` 选到的图片仍为路径引用。选择器、拖入或粘贴获取实际支持的图片文件时走附件通道，形如 `pictures.png` 的目录仍是路径。图片列表沿用 Attachment、预览及独立删除。预览等比适配、可缩放和滚动，提交使用独立 RPC `images` 字段和原始图片字节。含文件节点的参数模板在后台检查实际使用的位置参数、全参数及切片。模板文件不可读、参数引号未闭合或模板未采用该文件参数时保留草稿和图片。Gupi 不为普通输入展开模板。快捷任务已经准备好的普通正文沿用其独立路径。 [附件](../../../crates/gupi-conversation-ui/src/home/attachments.rs) · [预览](../../../crates/gupi-conversation-ui/src/home/image_preview.rs) · [模板检查](../../../crates/gupi-resources/src/composer_resources.rs)

主窗和临时窗的附件栏在仍藏有内容的一侧显示 1.5rem 的渐隐，颜色与输入框底色一致。边缘提示默认在 200 ms 内显隐，减少动态时直接显示静态提示。滚动、调整宽度和移除附件后会重新判断还有哪一侧可滚动。 [附件栏](../../../crates/gupi-conversation-ui/src/home/attachments.rs)

## 引用捕获与评论

对话正文单个 TextView、只读文件预览，以及 Pi Changes 或 Git Diff 的单侧行号选区可以引用。鼠标拖选松开后出现浮动工具条，锚在松开点并受来源视口约束，滚动、失焦、切会话或来源失效时消失。主入口添加卡片并打开评论，右键与命令面板为仅添加的备用入口。键盘选择可走备用入口。Diff 字符选区、跨侧选择或没有可靠路径和行号的 fallback 不产生引用。Shell、扩展问答占用及只读预览维持各自准入。 [捕获](../../../crates/gupi-conversation-ui/src/home/quote.rs) · [选区工具条](../../../crates/gupi-conversation-ui/src/home/quote/toolbar.rs)

进入菜单或弹层前冻结已加载选区、来源标题、路径和一基行号或 Diff 侧别，提交动作重新核对目标 session key、binding 和可编辑状态。卡片插入目标草稿最后有效插入点，有选区时使用光标端点并保留原文。卡片显示来源和有限行数的预览，完整快照可在 Popover 中选择复制。保存或 Enter 提交评论，取消、Escape、外点丢弃未保存评论。保存或删除后回正文，撤销可恢复卡片及已保存评论。

只在编辑当前评论时高亮仍显示且版本相符的来源。正文由 Markdown 状态合成引用、普通匹配和当前匹配三层高亮。文件使用独立范围装饰，Diff 使用当前 owner 的 path、side 和行范围。结束编辑、来源重载或失效会清除高亮。恢复的草稿保留快照，来源几何随旧视图释放。 [引用卡片](../../../crates/gupi-conversation-ui/src/home/quote/attachments.rs) · [来源高亮](../../../crates/gupi-conversation-ui/src/home/quote/highlight.rs)

## 提交与召回

发送入口按节点顺序序列化一次。新生成的引用以标准 Markdown 顶层 blockquote（B1）包含冻结来源、原文引用或围栏和可选评论，生成时仅补足必要块边界。发送前验证实际全文中的每个引用区间独立解析成一个顶层 blockquote。若围栏、HTML 注释等结构吞掉引用，提示移动该卡片并保留整个草稿。引用可独自发送。需要 Pi 分派的命令、Skill 和仍含参数的模板遇到引用时拒绝本次提交，已准备的普通模板正文可带引用。显式非草稿命令不消费当前草稿。 [序列化](../../../crates/gupi-conversation/src/draft.rs) · [引用格式](../../../crates/gupi-conversation/src/quotes.rs)

Pi 成功回执中的 `handled` 表示被扩展接管，显示一次非阻塞提示。`queued`、`started`、成功但缺失或未知结果均沿用队列或运行反馈。接受只消费对应草稿修订和本次附件，保留提交期间的新编辑。失败保留草稿。运行、结束和排队各以 Pi 事件与快照为准。运行中可选择本轮补充或后续任务，停止动作独立。队列默认折叠，支持整队清空或取回文字。按 `clear_queue` 实际返回顺序拼接 steering、follow-up 和响应时最新草稿，以空行分隔并保留已有草稿节点及附件。旧 binding 的响应丢弃，队列事件与校准快照避免晚到响应擦掉新入队信息。当前协议只返回文字，逐条编辑、撤回和恢复排队图片需要稳定队列身份与完整内容。 [提交与回执](../../../crates/gupi-conversation/src/conversation.rs) · [队列](../../../crates/gupi-conversation/src/conversation/queue.rs) · [队列界面](../../../crates/gupi-conversation-ui/src/home/composer/queue.rs)

Up/Down 优先在视觉行内移动。到第一视觉行时，Up 在空文档、已有浏览或光标位于起点时召回更旧记录，其余情况移到行首。到最后视觉行时，Down 在浏览中取较新记录，越过最新项恢复原完整草稿与位置，否则移到末尾。组合输入、已有选区与补全保有按键优先级。历史按会话最多 100 条，忽略纯空白记录，对连续完全相同的记录去重，保留非空记录的首尾空格。首次恢复从当前路径的 user 文本填充，新记录记在提交入口，和模型是否执行成功无关。召回不恢复历史图片。

Pi `set_editor_text` 的整段回填与上/下召回复用 B1 识别。完整无歧义的引用还原为可编辑卡片，其余字节原样。整段回填实际替换正文时，原有引用按发送顺序前置，新正文里的未编辑引用和分隔字节在再次发送时保持原样。历史模糊引用保留为 Markdown。 [召回](../../../crates/gupi-conversation-ui/src/home/input_history.rs) · [回填和还原](../../../crates/gupi-conversation/src/draft.rs)

既有 macOS arm64 隔离验证走过拼音预编辑与上屏、引用插入及撤销、评论发送、重启查找和跨块复制。原样召回重发对照了 Pi 会话文本。自动化覆盖 CRLF、尾随空格、围栏、原子边界、资源候选身份、模板参数和输入历史。闪烁时序与 1×／2× 光标几何由组件测试覆盖。键盘布局、其他平台的原生输入与完整缩放矩阵以实际验证记录为准。
