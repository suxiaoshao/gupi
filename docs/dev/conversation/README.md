# 会话

Pi 负责执行、模型上下文与会话文件。Gupi 将同一会话的已保存条目、实时消息与本地草稿组合成桌面视图。主窗口与临时窗口共用会话内容组件，各自维持焦点、阅读位置与输入交互。

- [输入、资源与引用](composer.md)
- [消息呈现、事件与诊断](messages.md)
- [运行过程、工具详情与 Shell](tools.md)
- [正文查找与轮次导航](search.md)
- [扩展交互与隔离验证](extension-ui.md)

开发边界见 [能力架构](../engineering/architecture.md)、[Pi 协议](../pi/protocol.md)和 [Pi 生命周期](../pi/lifecycle.md)。

## 独立组件

[CodeBlock](../../../crates/gupi-conversation-ui/src/components/code_block.rs) 和 [Trace](../../../crates/gupi-conversation-ui/src/components/trace.rs) 可以只用 GPUI Kit 组合。运行 `nix develop -c cargo run --locked -p gupi-conversation-ui --example conversation_blocks` 查看[独立示例](../../../crates/gupi-conversation-ui/examples/conversation_blocks.rs)。示例沿用 shadcn/ui 的 [Code Block](https://ui.shadcn.com/docs/components/base/code-block) 和 [Trace](https://ui.shadcn.com/docs/components/base/trace) 的 Rhea 样式。换行、复制和另存为作用于同一段 TypeScript 源码。Replay 只重播本地数据，不执行 pnpm 命令、加载会话或启动 Pi。

CodeBlock 的正文、行号和行标记共用布局。复制按钮接收独立的原文，标题、页脚和操作由调用方组合。

TraceLine 只呈现内容和状态。`TraceTitle::on_truncation_change` 在标题首次布局、文本替换或截断状态变化后报告标题是否被截断。调用方据此决定是否补充显示原文。TraceCollapsible 默认收起，可用稳定 ID 保存本地开合值，或用 `open` 接收调用方提供的值与变更回调。用触发器的 `line` 插槽让箭头跟随行的错误状态。运行或失败状态不会改变开合值。
