# 会话历史与分支

[会话历史](../../../crates/gupi-conversation/src/history.rs)保留 Pi 返回的原始条目、父子关系、执行末端和修订号。[历史面板](../../../crates/gupi-conversation-ui/src/home/history.rs)只把它们投影成可见行或树。**选择节点、预览分支、移动执行位置、另开会话**有不同的后果。

## 查看哪些记录

默认列表、简略、全部分支。历史标题旁的选项显示当前视图和详略级别。列表限制到当前分支时额外标出范围。树视图不应用列表范围。展示方式、内容级别和列表范围属于[窗口](../../../crates/gupi-conversation-ui/src/home.rs)，关面板和切换会话后保留，不跨重启。画布位置、展开和预览属于各会话。

| [级别](../../../crates/gupi-conversation/src/history/nodes.rs) | 可见内容 |
| --- | --- |
| 简略 | 用户消息和助手最终回答。同一父子链上后继的助手或工具记录参与判断，不能把每条助手消息都当成最终回答。 |
| 详细 | 增加过程说明、思考、工具调用与结果、错误、中断、压缩和分支摘要。 |
| 全部 | 再加入空回复、设置、标签变化、自定义与其他条目。标签仍可附在目标节点上。 |

列表按追加顺序由旧到新显示，不折叠过程。[分支连线](../../../crates/gupi-conversation/src/history/graph.rs)复用已结束的轨道，每条边只存一次。[行内图](../../../crates/gupi-conversation-ui/src/home/history/graph.rs)最多同时显示五条轨道，可横向滚动，选中后使目标轨道可见。

“仅此分支”只约束列表。默认从根沿父链显示至执行末端。预览时与[正文](../../../crates/gupi-conversation-ui/src/home/messages.rs)使用同一 `preview_leaf`，共同祖先优先沿执行分支，否则取最近追加的后代。因此能看到被选节点之后的完整分支。切范围后以预览或执行位置的可见代表恢复选择。执行位置不在范围时不把预览末端标成执行位置。

## 树与画布

树总是覆盖所有分支。先按级别过滤，再[折叠过程链](../../../crates/gupi-conversation/src/history/canvas.rs)，虚线数量只算被折叠的可见记录。单条过程也可折叠。用户、最终回答、根、分叉、叶子以及选择、预览和执行位置都要保留。点连线展开整段，收起时继续保护定位点。展开意图按真实条目 ID 维护，切换内容级别不会清掉它。

[紧凑树布局](../../../crates/gupi-conversation/src/history/canvas/tidy.rs)采用迭代式 Buchheim 算法，多根共享不绘制的虚拟根。[画布](../../../crates/gupi-conversation-ui/src/home/history/canvas.rs)把世界坐标乘缩放再加平移，只绘制可见节点和穿过视口的边。缩放和平移不重排节点。折叠或重排尽量保住当前锚点。[命中测试](../../../crates/gupi-conversation-ui/src/home/history/canvas/geometry.rs)按屏幕坐标判定曲线距离，节点优先，拖动不会误展开。

- 滚动、拖空白或按空格拖动平移，捏合、修饰键滚轮或加减键缩放，0 适配全图。
- 上下选择父节点和首个子节点，左右选择相邻同级节点，E 展开选中点下方的折叠段，Enter 预览。执行位置与选中路径分别标记。
- 无稳定条目 ID 的实时消息不临时造节点。切换列表范围不应重建树。定位工具或摘要时只展开必要分组并滚到对应入口，无独立正文的元数据只显示历史摘要。

## 预览之后如何继续

1. **浏览**仅改变本地预览和滚动。预览其他分支时保留草稿、暂停普通发送。返回当前分支恢复执行视图。
2. **从此处继续**由行或节点菜单指定条目，预览栏的按钮则取预览分支末端。[导航动作](../../../crates/gupi-conversation/src/conversation/navigation.rs)限主会话，要求状态就绪、空闲、模型变更已确认，且 Pi 已注册扩展来源的 `gupi-continue`。不满足时禁用，避免普通模型请求。
3. [内置扩展](../../../crates/gupi-pi-runtime/src/extension.ts)调用 `navigateTree`，关闭总结。选用户或自定义消息时回到父节点，只回填文本，根用户消息回到空上下文。其他节点定位到所选处，清空编辑文本。目标已是当前末端或扩展取消时不回填。完成后即使取消也重新读取真实位置，旧代次回包不能覆盖它。保留原会话、进程和其他分支，不直接写 JSONL。未再发消息前的重启恢复以 Pi 为准。
4. **从这里另开会话**仅对 Pi 给出的可分叉目标启用，走[原生 fork](../../../crates/gupi-conversation/src/conversation.rs)创建独立会话，不改变上述预览规则。

针对性验证包括共同祖先、跨分支预览、过滤后执行标记、短链折叠、长链和宽分叉，以及导航被取消或命令缺失。[本机 Pi 导航测试](../../../crates/gupi-pi-runtime/src/extension.rs)可用 `cargo test -p gupi-pi-runtime installed_pi_navigates -- --ignored` 单独运行，核对会话身份、回填和未启动模型轮次。
