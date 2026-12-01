# #104 富文本聊天输入与 #109 引用内联

**v0.1.14 的交付是同一个 Gupi PR 中的有界聊天编辑器与正文引用。** 迁移起点是 Gupi main `5021797`（#152），Kit 0.11.0、gpui-pre 0.3.14、Rust 1.100.1。上次阻止实施的软换行 caret 问题已在 Kit 0.9.1 修复。用 Kit 0.11 复测了两个布局和原生最小编辑宿主，证据见第一道关口。[Gupi #152](https://github.com/suxiaoshao/gupi/pull/152) · [Kit 修复 #3842](https://github.com/longbridge/gpui-kit/pull/3842)

| 已定决定 | 设计 |
| --- | --- |
| A1：有界聊天编辑器 | 基于 Kit 0.11 `editor_host`，原样文字 + file/skill 行内节点 + 原子引用块；不做完整 Markdown WYSIWYG。 |
| B1：标准引用格式 | 新引用使用标准外层 blockquote；旧 #95 历史仅投影无歧义部分，有歧义内容保留原 Markdown。 |
| C1：保留命令拒绝 | 需要 Pi 分派的命令、技能、参数模板与引用并存时拒绝并保留草稿；已准备为普通正文的模板可使用引用。 |

引用交互以 Codex 的正文引用、快照与可选评论为参考上限，编辑范围按已定 A1 执行。只使用 Kit 及其重导出的 GPUI 公开接口；遇到缺口，按下文关口停下并记录上游 issue。[Gupi #104](https://github.com/suxiaoshao/gupi/issues/104) · [Gupi #109](https://github.com/suxiaoshao/gupi/issues/109)

## 结果与边界

引用从 #95 的输入框上方聚合标签，迁到正文光标所在位置，成为可整体选择、删除、复制和撤销的原子块。原文仍是选中时的快照，标题保留来源、路径/行号/侧别；评论可编辑。多段引用与普通文字按正文顺序交错，发送时不再统一前置或后置引用。

“内联”在本设计中指**属于同一编辑文档的正文流**，引用独占一个块，文件/技能 chip 继续是行内节点；不是把多行内容挤在一行，也不是把旧附件区换个位置。已发送用户消息在标准 Markdown 引用块中依次显示来源、原文快照和评论。

Pi 仍只接收普通文本与现有图片参数，负责命令、技能、模板及会话持久化。图片附件本次维持现有附件区域和发送语义，不顺带做图片富文本编辑器。Shell、扩展请求输入框、源码 Editor 不替换。无批注线程、自动改文件、PR 评论、持久出处链接或新的 Pi 协议。

## 第一道关口 · 在 Kit 0.11 上跑通最小编辑链

由负责 `gupi-conversation-ui` 的 Gupi 实施者在功能分支完成下列两步，向协调者交付两种布局各自的结果、原生输入记录和通过或阻塞结论，再开始迁移草稿与提交入口。

1. **先复测 plain 和 mixed 的软换行。** 从本地 [探针源码](../../../build/issue-104-chain-evidence/editor_host_route.rs) 恢复临时集成测试，保留窄窗、纯文本段、带 file chip 的混排段和独立引用块。将点到偏移再到点的旧调用换成 `caret_for_position(hit)` → 保留完整 `Caret` → `position_for_caret(caret)`。在每种布局找到实际软换行的相邻两侧，分别命中上一行末尾及下一行开头。同一 leaf 的两个命中应有相同 `index`，分别为 `Upstream`、`Downstream`，回算后的点各在原视觉行对应的一端。记录 leaf、命中位置、index、affinity、回算位置与期望行。恢复测试目标后运行 `cargo test -p gupi-conversation-ui --locked --test editor_host_route -- --nocapture`。
2. **再验证可编辑宿主。** 在 macOS 的最小原生 GPUI 窗口中，挂载同一编辑宿主、焦点和 `EntityInputHandler`。实际点击换行两侧、键入普通文本，在 chip 邻侧用中文输入法组合、选词上屏并另试取消。检查候选窗和补全锚点跟随当前视觉行，组合时 Enter 由输入法处理，上屏只插入一次，撤销一次回到组合前的正文，再重做恢复；取消组合后正文和相邻节点完整。以真实键鼠跨块选择、删除引用并撤销/重做，核对前后文字、节点顺序、引用快照、评论与选区恢复。用上下键在首行、中间行和末行验证 #131 的边界，内部行移动不会召回历史。将真实输入的步骤和观察结果与 headless 几何日志分开记录。

**通过条件**是两个布局的关口断言和原生最小链均通过。任何一项失败，先区分宿主实现错误和公开接口缺口。后者保留最小复现、版本、期望/实际与对应上游 issue 链接，停止后续迁移。旧 `index_for_position` / `position_for_index` 仍保留原语义。不得用旧像素坐标、逐像素扫描、私有布局、fork 或隐藏 Textarea 镜像填补缺口。

### Kit 0.11 实测

2026-12-01 在 macOS 27.2.1 arm64、Gupi `5021797` 上复测。headless 探针保留 180 px 排版宽度、plain、file chip 混排与独立引用，普通 Cargo 执行的两组几何断言均通过。坐标为窗口内逻辑像素。[探针源码](../../../build/issue-104-chain-evidence/kit-0.11/editor_host_route.rs) · [测试日志](../../../build/issue-104-chain-evidence/kit-0.11/editor_host_route.log)

| 布局 | 命中点 | 完整 caret | 回算点 | 期望行顶 |
| --- | --- | --- | --- | --- |
| plain · leaf 1 | (179, 13) | 16 / Upstream | (153.6, 0) | 0 |
| plain · leaf 1 | (0, 39) | 16 / Downstream | (0, 26) | 26 |
| mixed · leaf 2 | (172, 181) | 11 / Upstream | (151.8, 168) | 168 |
| mixed · leaf 2 | (0, 207) | 11 / Downstream | (0, 194) | 194 |

原生窗口由 xtask Gallery 启动，输入走 `ElementInputHandler` 与系统简体拼音。宿主仅使用合成正文、file chip 和带固定快照及评论的引用。以下是实际键鼠结果。[原生探针源码](../../../build/issue-104-chain-evidence/kit-0.11/editor_host_native.rs) · [原生事件记录](../../../build/issue-104-chain-evidence/kit-0.11/editor_host_native.log)

- 点击换行两侧，plain 的补全锚点行顶分别为 16 和 42，mixed 分别为 132 和 158。同一布局内的两侧共用字节索引。点击 plain 次行并输入 `7`，正文只插入一次。
- 在 file chip 右侧组合 `nihao`。Return 由输入法消费，提交一次拼音，宿主的发送入口未触发。撤销后重新组合，用 Space 选择「你好」，一次上屏、一次撤销、一次重做。后续组合 `zhong` 并按 Escape，恢复到组合前的正文和选区。空闲时 Return 能触发宿主发送入口。
- AppKit 实际请求的候选锚点随混排段的视觉行从 y=132 到 y=158，和宿主取出的行顶一致。应用窗口截图记录了预编辑文字和上屏结果。系统候选浮窗本身的屏幕坐标未直接截图。[AppKit 坐标契约](https://developer.apple.com/documentation/appkit/nstextinputclient/firstrect%28forcharacterrange%3Aactualrange%3A%29)
- 鼠标从混排段末拖到下一段开头，整块引用高亮。Backspace 删除引用和所选分隔，前后文字和 file chip 保留。记录快照和评论的第二次运行确认，删除确实从状态移除引用，撤销恢复原文档、快照、评论和选区 `164..169`，重做再次删除。只选中引用的 `165..168` 时，删除后仍保留两侧分隔，撤销恢复引用和选区。[引用状态探针](../../../build/issue-104-chain-evidence/kit-0.11/editor_host_quote.rs) · [引用事件记录](../../../build/issue-104-chain-evidence/kit-0.11/editor_host_quote.log)
- 首行 Up 和末行 Down 到达历史边界，内部行移动在 y=16、42、68 间往返，末段和引用前一段之间也能往返。内部移动未进入历史边界回调。

软换行和原生最小编辑链通过。在已覆盖场景中未复现需要上游新增公开 API 的缺口。候选浮窗定位的证据来自实际平台回调，覆盖所请求的锚点坐标。

**旧证据。** 2026-11-06 在 `5a16025` / Kit 0.9.0 的探针中，plain 的第二行行首（offset 16）回到上一行末，mixed 的行末（offset 11）回到下一行首。该次验证停在几何处。#3842 从 0.9.1 起提供新接口。[旧日志](../../../build/issue-104-chain-evidence/editor_host_route.log) · [上游 #3832](https://github.com/longbridge/gpui-kit/issues/3832) · [0.9.1 发行说明](https://github.com/longbridge/gpui-kit/releases/tag/v0.9.1)

## 0.9 → 0.11 的公开能力与采用方式

| 能力 | 版本差异与设计落点 |
| --- | --- |
| 块渲染与命中 | 继续用 `BlockNode::render_with_id`、带 key 的段落、公开的 inline/block renderer 和 `collect_leaf_geometry`。0.9.1 新增 `Caret { index, affinity }` 与双向转换。宿主保留 leaf key 与完整活动端，在本帧用 `position_for_caret` 和 `caret_height` 生成插入光标及候选窗、补全锚点。现有 `atom_at` 可命中行内 chip。跨叶选择、视觉行导航策略、独立引用块的选中和删除仍归宿主，不能从一次点位往返推定它们已可用。[editor_host](https://github.com/longbridge/gpui-kit/blob/v0.11.0/crates/base/src/text/editor_host.rs) |
| 选区装饰 | 继续按 leaf key 交给 Kit 绘制范围背景；0.9.1 起需要选区前景色时直接用 `RenderContext::with_foreground_ranges`，免拆文本重画。范围按渲染叶的 UTF-8 字节计算，自定义行内对象占一个 U+FFFC（三字节）。宿主映射文档位置、叶内偏移和原生 UTF-16 选区，避免把文件路径的发送长度用作 chip 的布局长度。[#3754](https://github.com/longbridge/gpui-kit/pull/3754) |
| 编辑事件与 IME | `InputEditsEvent::edits()` 继续按发生顺序给出每次 edit 后的 Rope，早于 `InputEvent::Change`。0.10 修复保留预编辑文本时的变更通知与跨行候选窗定位，0.11 在原有 Input 控件失焦时结束组合。评论 Textarea 直接受益；事件是事后快照，自有宿主仍须接原生选区、marked text 和撤销事务。[输入状态源码](https://github.com/longbridge/gpui-kit/blob/v0.11.0/crates/base/src/input/base/state.rs) · [0.10 发行说明](https://github.com/longbridge/gpui-kit/releases/tag/v0.10.0) |
| file/skill chip 与 InlineToken | 两版的 Input/Textarea 都支持单行 token，text 必须等于 span 原文，text 和 label 都不能含换行；Editor mode 不支持 token。0.10 新增 `set_tokens`，可在文本相同时原位更新 tokens，保留选区与 undo；另开放 Textarea 文本装饰。适合原文本控件的派生标记，无法承载有多行快照和评论的独立 Quote。新宿主复用资源身份、发送文本与点击路由，用公开 inline renderer 呈现 chip。[InlineToken](https://github.com/longbridge/gpui-kit/blob/v0.11.0/crates/base/src/input/base/inline_tokens.rs) · [#3971](https://github.com/longbridge/gpui-kit/pull/3971) |
| 引用样式 | `TextView::blockquote_style`、`TextViewStyle::with_blockquote_style` 的引用样式契约沿用。已发送消息与宿主 `RenderContext::with_style` 可共享标准 blockquote 样式；来源、快照与评论从可识别的内容结构取得。普通 Markdown 引用保留通常外观和语义。[TextView](https://github.com/longbridge/gpui-kit/blob/v0.11.0/crates/base/src/text/text_view.rs) · [TextViewStyle](https://github.com/longbridge/gpui-kit/blob/v0.11.0/crates/base/src/text/style.rs) |
| InputGroup | 0.11 改进了 addon 的逻辑方向布局，`InputGroupControl` 仍仅接受 `Input`、`Textarea`。评论继续用 InputGroup + Textarea。正文宿主与底栏用公开布局和组件组合，Shell 继续用独立 Editor。[InputGroup](https://github.com/longbridge/gpui-kit/blob/v0.11.0/crates/component/src/input/group.rs) |

## #152 后的迁移起点

- 普通 Composer 仍在每个会话建 `TextareaState`（自动增高 2–8 行），以 `InputEvent::Change` 写回 `InputContent`，以 `PressEnter` 走现有发送策略。#131 的首末行判断目前取 Textarea 的 `display_map`。需要迁移的是这些聊天正文入口及按会话保存的编辑位置。[Composer](../../../crates/gupi-conversation-ui/src/composer.rs) · [SessionView 和输入订阅](../../../crates/gupi-conversation-ui/src/home.rs) · [输入历史](../../../crates/gupi-conversation-ui/src/home/input_history.rs)
- #152 已把附件聚合入口 `quote-list-open` 改为组件层 Kit `Button`，带 `track_focus`、可访问名称和 `aria_expanded`，清空是独立按钮。迁移后删除聚合入口和列表；每个正文引用的详情触发器沿用 Kit Button、Popover 与回焦行为。消息披露控件也已交给 Kit Button，无需自写 Enter/Space 转发。[附件与评论](../../../crates/gupi-conversation-ui/src/home/quote/attachments.rs) · [消息披露](../../../crates/gupi-conversation-ui/src/home/messages/presentation.rs)
- 来源与正文有各自的定位方式。来源工具条沿用手势锚点与已捕获的快照，消息/源码取公开选区，Diff 沿用现有单侧行范围和临时高亮。正文补全读取本宿主的 leaf caret。上游 #3669（通用可见选区矩形）、#3670（Diff 文本对、字符选区来源、视口锚点）都已按 *not planned* 关闭；此方案不要求它们，也不扩展双侧 Diff 或来源回跳。[来源捕获](../../../crates/gupi-conversation-ui/src/home/quote/toolbar.rs) · [高亮生命周期](../../../crates/gupi-conversation-ui/src/home/quote/highlight.rs) · [#3669](https://github.com/longbridge/gpui-kit/issues/3669) · [#3670](https://github.com/longbridge/gpui-kit/issues/3670)

## 已定编辑器范围

Gupi 复用 Kit 的块渲染、文本几何、原生平台接口和控件，实现官方明确留给宿主的编辑语义，不复制文本排版引擎。不接入外部 BlockEditor，不为未来编辑器建立注册系统或多后端抽象。

普通文字按用户输入原样编辑，引用与 file/skill chip 提供结构化呈现；不自动把 `# `、`- `、反引号变成文档节点，不附加格式工具栏、表格编辑或拖拽排序。Markdown 内容发送和已发送消息的 Markdown 显示继续支持。

## 所有权与文档模型

会话草稿拥有一份可序列化的文档及其 revision，概念上是保留顺序的 `Text`、`File/Skill` 行内节点和 `Quote` 块。文字保存原字节；token 保存原有发送文本与资源身份；Quote 保存现有 id、原文快照、冻结来源标题、路径/行号/侧别、评论。不存在另一份可独立修改的“纯文本草稿 + 引用数组”。

`gupi-conversation` 拥有会话草稿、接受/拒绝提交及持久化规则；UI 编辑状态归当前会话 `SessionView`，持有焦点、选择、IME、撤销/重做及布局。编辑事务修改同一会话草稿，渲染快照只读；实现时不引入两个互相订阅、循环覆盖的文档 owner。模型/序列化可由 conversation 能力独立使用，不能依赖 UI 控件。

引用捕获继续复用 #95 的来源 API、单侧 Diff、目标 key/binding 和快照格式化。来源跳转后添加到对应会话的最后有效插入点，没有编辑位置的新草稿从末尾插入；文稿有选区时使用光标端点，不删除原文稿选区。选区弹层期间保留目标文档位置，不能读取已失焦控件的全局最近选区。节点原文不重新读文件、不检测变化。当前 main 已实现 D1 单侧 Diff 高亮：依据 source owner、数据 revision、path/side/lines 与会话 binding，在编辑评论时临时装饰来源；关闭、切换或失效时清除。本设计保留这一生命周期，将评论编辑入口迁入正文引用 Popover；不增加来源回跳，重启不恢复来源几何。

### 引用交互

引用在正文位置呈现紧凑的来源标题、有限高度的原文预览及已保存评论，点击打开锚定到卡片的评论弹层，查看完整快照和编辑评论。长引用不展开占满输入框，也不截断实际发送内容。不新增编号气泡或来源跳转。

在段落内插入引用时分开前后文字，将光标放到块后可继续输入的位置；不把原正文移到引用末尾。一次添加/删除为一个可撤销事务，跨块选择也包含整个引用。复制对外输出可读 Markdown，不输出节点 ID 或对象占位符。文件/技能 chip 的打开行为继续走 #103 的资源入口。

评论沿用 #95 的 Save/Enter 提交、Cancel/Escape/关闭丢弃未保存评论；Save 将修改作为正文文档事务，回到正文可撤销。Popover 中的 Textarea 保留自己的局部编辑撤销。引用删除恢复时包含快照及已保存评论，不恢复临时来源高亮或旧焦点句柄。

## 发送与已发送消息

### 一次序列化，Pi 仍收普通文本

普通、临时窗口、队列/steer/follow-up、模板等草稿发送入口读取同一文档快照，按节点顺序序列化一次。普通文字不经 Markdown parse/serialize 重写；文件/技能沿用原有文本协议；引用仍输出来源与快照，只在块边界补足 Markdown 所需空行。只含引用可以发送。图片仍走 `images`，不将引用伪装成图片或使用 Pi 不支持的 content 数组参数。

发送前用完整的序列化文本校验本次生成的每个引用区间。每个区间必须独立对应一个顶层 blockquote。代码围栏或 HTML 注释等 Markdown 结构可能包住引用。校验失败时不发送，完整保留草稿，并提示用户把引用移到可解析的位置。插入引用时保留用户选择的位置与正文原字节。[边界复现](../../../build/issue-104-chain-evidence/phase-2/markdown_boundary.log)

按现有 #130 接受结果消费该次提交，拒绝保留全部内容；接受不等于模型完成或新增用户消息。保持 revision/身份契约，不清掉提交期间新编辑的文档，不根据扩展 handled 回执伪造历史消息。输入历史记录提交时的普通文本，Pi 事件/历史仍是已发送事实来源。

### 历史一致呈现需要明确文本边界

每个新引用使用一个**标准 Markdown 外层 blockquote**，包含冻结来源标题、内层原文引用或围栏、可选评论；不是隐藏的 JSON、HTML metadata 或 `:codex-annotation`。例如：

````markdown
请解释这段代码：

> **文件 — 选中时的内容：src/main.rs，12–14 行**
>
> ```rust
> let value = read();
> ```
>
> **评论：** 这里为什么要等待？

然后比较另一个实现。
````

对话来源的原文使用外层内的引用块；代码围栏长度继续按快照内容选择，避免原文反引号结束围栏。外层边界使引用、评论与后续正文可区分。标题/评论标签继续九语言并在捕获时冻结，内容不翻译。

已发送的 B1 引用从 Pi 保存的实际文本直接进入 Kit 的标准 Markdown blockquote，用 `blockquote_style` 应用主题样式。来源、原文快照和评论按原始顺序渲染，各子块仍属于同一 TextView，保留来源映射、查找跳转和范围高亮，以及跨块选择与复制。输入框内的引用继续显示为可编辑卡片。重启后和其它客户端仍可直接读取同一份文本。

Kit 0.11 的自定义 Markdown 块把所有内容映射到整块，范围高亮会跳过该块。公开的 block surface 可保留子块，但要求原文以 `[!name]` 标记开头。若后续需要已发送消息使用同样的卡片外壳，上游所需能力是让应用通过 Markdown AST 识别标准顶层引用并定制外壳，同时保留子块的来源映射、跨块选择与复制、范围高亮和跳转。待用户试用后决定是否提出。[映射对照](../../../build/issue-104-chain-evidence/phase-2/quote-projection.log)

旧 #95 历史没有统一的外层边界，尤其评论末尾与后续普通正文可能无法可靠分开。完整可识别的旧格式可以投影；有歧义时保留原 Markdown，不凭相似标题吞掉正文。不能承诺所有既有历史都无损恢复为结构化节点。旧未发送草稿有结构化 quotes，可精确迁移，不受此限制。

### 斜杠、技能与模板：编辑器升级不改变 Pi 解析

当前 Gupi 的 `Prompt` / `submit_text` 使用 `message: string` 与 images。提交先判断是否需要 Pi 分派，再按引用是否存在拒绝；拒绝发生在消费草稿之前。编辑器升级不改变这条契约，也不引入新的 Pi 协议。

保留现有规则：需要 Pi 分派的命令、`/skill:`、参数模板与引用共同存在时提示并保留完整草稿；已准备为普通正文的模板允许引用。普通文本中间的 `/word` 不变成新命令。不得静默将引用当参数、把命令变成普通提示、复制 Pi 插值器或分两条触发两个回合。解除命令与引用的拒绝规则不在本次范围。

## 现有能力保留

| 能力 | 迁移契约 |
| --- | --- |
| 文件/技能 chip | 保留文本序列化、原子删除/撤销与 #103 点击路由；换编辑器时不能直接沿用 Kit InlineToken 类型假定它支持新文档。 |
| `/` 与 `@` 补全 | 沿用当前目录/命令数据及菜单行为，查询当前可编辑文本段；接受补全作为局部事务。使用当前帧触发字符的几何位置，不用序列化 Markdown 偏移替代编辑位置；引用原文内部不触发补全。 |
| IME、选择、复制粘贴、撤销 | 组合输入不提交、不拆原子块；按 Unicode/平台输入契约处理。粘贴文字保留原文，图片/文件继续走现有入口；不因粘贴 Markdown 自动重排 prompt。节点添加、删除、评论 Save 和补全均进入同一正文撤销历史。 |
| 自动增高、键盘提交 | 保留普通 Composer 的最小/最大高度与内部滚动语义；Enter/Shift+Enter 以及用户键位设置继续有效。补全/弹层和 IME 先处理，正式 send 仍单一入口。 |
| #131 输入历史 | 保留首末视觉行、草稿/光标恢复、最多 100 条与连续去重。新编辑器需有正式视觉行接点，不能缩减成字节开头/末尾。浏览前保存完整文档含引用，返回无损；不重建历史图片。能完整识别的引用文本可投影为引用节点，其余保留文字。 |
| 草稿与会话隔离 | session key/binding、readonly/历史预览、异步补全失效边界保持；切会话不把旧输入或引用送入新会话。 |
| 扩展 UI、图片、模型选择等 | 扩展 Input/Editor 保留原组件；图片附件、模型/思考选择、状态和发送下拉保留能力，只重新组合普通聊天输入表面。 |

这些是正式编辑器的迁移契约，当前 main 尚未提供这套文档宿主。特别是跨块视觉行、IME、可访问性与原子节点事务，要在路线验证阶段确认可实现，不能作为上线后补齐项。

### 草稿查找与替换

输入框保留 Cmd+F、上一处/下一处、替换与 Escape 回焦。查找和替换只处理普通正文。file/skill chip 与引用卡片是原子边界，匹配不会跨过它们。评论从卡片打开编辑。已发送消息继续走全文查找。

面板用 Kit 公开的 `SearchMatcher` 与公开控件组成，外观采用 Kit 原生查找面板的布局和控件样式。Kit 0.11 的 `SearchPanel` 只能绑定 InputBaseState。以后 Kit 若公开可接入 editor_host 的 SearchPanel，就换回原生面板。

## Composer 外观与交互

| 决定 | 规格 |
| --- | --- |
| D1 · 外框与正文 | 与消息列共享 51.25rem 最大宽度和 1.25rem 外距。外框采用 Kit 的 `radius_2xl` 和 1px `input` 边。暗色背景用 `input/30%`，正文或底栏内聚焦时用 `ring` 边和 0.1875rem `ring/50%` 环。正文字号 0.875rem、行高 1.25rem，上与左右内距 0.625rem，两至八行后内部滚动。Kit 的叠加滚动条贴外框右缘，底栏固定。 |
| D2 · 底栏 | 左侧依次为添加附件、模型和思考等级。模型名称最长 16rem 后省略。右侧依次为 Token 用量、1rem 上下文圆环、1rem 高的竖分隔线和发送控件。窄窗先隐藏 Token 用量。组内间距及底栏与正文间距均为 0.5rem，左右和下内距 0.625rem，普通按钮高 2rem。 |
| D3 · 补全 | 自动触发的 `/` 和 `@` 使用 28rem 宽的 Kit Command，由 `anchored` 和 `popover_style` 定位在外框上方 0.25rem。左缘对齐触发字形并限制在消息列内。数据、分组、筛选和按键沿用原有实现，Escape 回到正文。全局命令面板仍使用 Dialog。 |
| D4 · 发送拒绝 | C1 和不可解析的引用在当前输入框上方显示可关闭的 Error Alert，间隔 0.5rem。外框使用 `danger` 边和 0.1875rem 环，亮色 20%、暗色 40%。边界错误只标出校验失败的引用。修改草稿或关闭提示即清除错误。 |
| D5 · 行内节点 | file/skill 节点高 1.25rem，使用 0.75rem 图标、左右内距和图文间距各 0.25rem、`muted` 底色、`border` 边和 Kit 中圆角。选中使用 `selection` 底和不透明边。悬停显示完整资源路径，仍走 #103 点击入口。Kit 公开独立于 `InlineTokenContext` 的构造后，换回 Kit InputToken。[Kit #4292](https://github.com/longbridge/gpui-kit/issues/4292) |
| D6 · 引用竖线 | 草稿与已发送引用共用 `quote_rule = muted_foreground/40%`。草稿引用上下间距各 0.25rem，使用 2px 左边线、0.9em 缩进、来源与总行数（行高 1rem）、最多三行快照（行高 1.125rem）及评论预览。标准已发送 blockquote 保留来源映射、查找、选择和复制。 |
| D7 · 光标 | 用 1px `caret` 颜色，x 与宽度按设备像素取整，宽度至少一个设备像素。光标贴字形前进终点或节点可见边，按软换行亲和性选行，在行盒内按 `LeafGeometry::caret_height()` 居中。闪烁读取 `Theme.cursor_blink`，默认 500ms，编辑、移动或预编辑后常亮 300ms。未聚焦或窗口未激活时隐藏。 |
| D8 · 预编辑 | 用 `LeafGeometry` 的首尾和软换行位置在各视觉行绘制 1px 的文字色下划线，系统候选窗继续使用原生字符范围定位。 |
| D9 · 占位文字 | 空草稿显示「输入消息，/ 使用命令，@ 添加文件」。九种语言都有对应文案。文本、节点、引用或预编辑出现时即隐藏。 |

草稿引用整体可聚焦和激活。评论使用 Kit Popover，在引用上方左对齐，相距 0.25rem，宽 28rem。弹层内依次显示来源、可选中的完整快照和一至四行的评论编辑框。Escape 或取消回到引用按钮，关闭弹层丢弃未保存评论。保存或删除回到正文的引用边界。查找面板位于外框内顶部，和正文共用 0.625rem 左右内距，非当前匹配用去饱和的 `selection`，当前匹配用完整的 `selection`。

原子引用在正文中独占一块。删除时保留正文中已有的换行。若引用插在同一句话中，删除后前后文字会直接相接，恢复原稿字节。

## 草稿保存与 Shell

`DraftFile` 增加版本化的文档字段，保存文字、token 发送文本/身份、引用快照/评论及文档顺序，不保存光标几何、IME marked text、undo 栈或 UI entity。旧 `draft: String + quotes` 文件按旧发送顺序迁移为前置引用块加正文，避免恢复时改变内容顺序；新文件以一份文档为权威，不让旧字段继续成为第二份可写模型。普通会话重启恢复节点，临时会话仍不落盘。

Pi 的 `UiMethod::SetEditorText` 整段回填普通输入框时，保留回填前已有的引用、快照和评论，按回填前的发送顺序放在新正文前面。已有引用的位置以新正文的开头为准，旧正文的偏移在回填后失效。

整段回填与 #131 的上下键召回复用同一 B1 识别规则。完整且无歧义的引用还原为可编辑卡片，其余文字原样保留。再次发送时，未编辑的卡片沿用原 Markdown 字节，回填片段内的文字与分隔符也保持原样。原有引用仍按上述规则放在回填片段前。正式发送回归测试比较回填原文与 Pi 将收到的回填内容，防止用户未编辑就重新发送时改变传输字节。

已发送历史不增加本地结构化附件存储，只从 Pi 文本投影。跨次启动不承诺恢复 undo；同次会话的正文编辑需保持撤销。文件/技能目录尚未加载时保留节点文字和身份，不用默认值重写用户草稿。

Shell 继续是 #82 的独立 Kit Bash Editor、上下文选项和命令历史。两种输入各自拥有文档与撤销栈；进入/退出 Shell 不把引用序列化成命令。现有 `!` action 与前缀粘贴只在普通编辑器的相应入口重接，保持位置 0、选区及 IME 条件。Shell 的固定高度不转为本项的富文本自动高度，不借此合并两个编辑器。

## 实施顺序与 PR 拆分

**一个 Gupi 功能 PR 同时交付 #104 和 #109。** #152 已提供依赖基线。第一道关口在同一工作分支先做，记录结果后再推进；不单独发布探针或仅能显示引用的输入框。按以下顺序组织可分别审阅的改动。

| 顺序 | 负责范围与交付条件 |
| --- | --- |
| 1 · 编辑链 | Gupi UI 实施者完成上文 plain、mixed 和原生最小链，将证据交协调者。发现 Kit 公开能力缺口则停在此步。 |
| 2 · 会话文档与发送 | `gupi-conversation` 先建立有序文档、一次序列化和旧草稿读取。覆盖正文原字节、引用交错、仅引用发送、旧草稿顺序、C1 拒绝与接受后的 revision。将普通、临时、排队及模板提交接到同一契约。[会话与提交](../../../crates/gupi-conversation/src/conversation.rs) · [旧格式与拼接顺序](../../../crates/gupi-conversation/src/quotes.rs) |
| 3 · 正文编辑与来源 | `gupi-conversation-ui` 接入正式 Composer、引用捕获与评论、补全、资源点击、输入历史和自动高度。保留图片、Shell、扩展 UI 及单侧来源高亮边界。[资源与模板](../../../crates/gupi-resources/src/composer_resources.rs) · [引用入口](../../../crates/gupi-conversation-ui/src/home/quote.rs) |
| 4 · 已发送呈现与收尾 | 验证 Pi 保存的 B1 文本通过标准引用块呈现，贯通复制、查找、重启恢复。验证正式入口后移除旧聚合列表和仅服务于旧正文 Textarea 的适配。运行受影响包 tests、Clippy、workspace fmt，在原生 Gupi 复验中文输入、引用撤销、发送与历史一致性，记录实测平台。[消息资源投影](../../../crates/gupi-conversation-ui/src/home/messages/resources.rs) |

## 正式 Composer 验证

macOS arm64 的隔离 Gallery 使用正式编辑器与离线 Pi。原生键鼠验证了两处草稿查找高亮及下一处、Escape 回到正文、拼音组合取消与上屏、一次撤销与重做。原生引用操作在前后正文间插入卡片，删除时保留两段文字，撤销恢复快照。保存评论后发送，核对 Pi 会话文件中的 B1 顺序。重启后从已保存消息查到评论，并跨普通正文、引用和评论复制。用 Up 召回含中文评论的引用卡片再原样发送，Pi 记录的两条文本各 120 字节，逐字节一致。正式发送回归覆盖 CRLF、尾随空格、围栏和中文评论标签。草稿替换回归覆盖普通正文、文件 chip 与引用同时包含搜索词的情况。

本轮在同一平台的隔离 Gallery 用亮色和暗色复查了宽度与底栏、补全、评论、删除与撤销、长稿滚动、查找、拼音预编辑、两类发送拒绝和已发送引用。真实拼音上屏与一次撤销均通过。窗口截图能看到预编辑下划线，系统候选窗独立于截图中的应用窗口。闪烁时序用测试时钟验证，1× 与 2× 的像素位置用正式编辑器测试窗口验证。[交互评审稿](http://127.0.0.1:8715/issue-104-109/review.html)

## 交互参考

原有[交互样张](http://127.0.0.1:8715/issue-104-109/pr2-review.html)覆盖正文插入和评论、长引用、命令冲突及旧历史降级；本地入口为 `build/design-src/src/pr2-review.tsx`。样张用于核对既定交互与范围。Rust 编辑链的验收以第一道关口与正式 Composer 为准。
