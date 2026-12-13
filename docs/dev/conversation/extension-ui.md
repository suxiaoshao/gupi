# 扩展交互与隔离验证

## RPC 接入与视图状态

Pi 的扩展 UI 有四类需要回复的交互，以及五类内容变化。会话拥有待答身份、顺序、期限和原始编辑值，窗口负责当前组件与焦点。回复核对请求 ID、来源会话和 binding，超时、完成或断连时清理。扩展占用输入区期间保留普通草稿，结束后还原输入焦点。连续 RPC 请求逐条处理。 [扩展协议](../pi/protocol.md) · [会话状态](../../../crates/gupi-conversation/src/conversation.rs) · [输入区映射](../../../crates/gupi-conversation-ui/src/home/composer.rs)

| 接口 | 当前处理 |
| --- | --- |
| `select` | Kit Questionnaire 单选，先选择再显式提交。请求内索引区分重复文字，返回 Pi 原选项。选项可换行，多选项列表独立滚动，保留向外绘制焦点环所需内边距 |
| `confirm` | 确认、否、取消分别回复 `confirmed:true`、`confirmed:false`、`cancelled` |
| `input` | 单行 QuestionnaireInput 使用 Pi placeholder。读取原始输入，空或纯空白可直接提交并与取消区分 |
| `editor` | 多行 Textarea，保留 prefill 与换行。Enter 提交、Shift+Enter 换行。该 RPC 请求没有 timeout 字段 |
| `notify` | 保留 info、warning、error 的语义，由既有会话提醒路径呈现 |
| `setStatus` | 按 status key 新增、更新或移除状态文字 |
| `setWidget` | 同一方法支持输入区上方与下方，按 key 更新或清除 |
| `setTitle` | 更新扩展提供的标题提示，保留与会话名称的区分 |
| `set_editor_text` | 走普通草稿回填与 B1 还原契约，见[输入专题](composer.md#提交与召回) |

四类问答共用 Kit GroupBox 描边，取消在左，提交或确认在右。选择状态和原始输入随请求保留，窗口重建可以继续现有待答。构建回执使用当前请求的明确提交事件。通用自定义弹窗、TUI 组件工厂、多选和选项附带说明属于插件自身 fallback 或 TUI 能力，RPC 的标准字符串回复未提供组合 schema。 `pasteToEditor` 通过 `set_editor_text` 表达整段回填。 [组件实现](../../../crates/gupi-conversation-ui/src/home/composer.rs) · [RPC 数据类型](../../../crates/pi-rpc/src/protocol.rs)

## 隔离体验

macOS 或 Linux 开发环境在仓库根目录运行 `cargo xtask gallery ui`。可用 `--pi /绝对路径/pi` 指定已安装 Pi，`--no-build` 复用构建，`--prepare-only` 仅准备，`--keep` 保留本次夹具。macOS 使用固定的 Gallery 标识 `top.sushao.gupi.ui-gallery`。启动器使用隔离配置、项目和 Pi wrapper，扩展仅注入本次进程。 [Gallery 参数](../../../crates/xtask/src/gallery.rs) · [启动器](../../../crates/xtask/src/gallery/launch.rs) · [测试扩展](../../../tests/fixtures/ui-gallery.ts)

在隔离实例输入 `/gupi-ui` 选场景，也可直接输入 `/gupi-ui select`、`/gupi-ui confirm`、`/gupi-ui input`、`/gupi-ui editor` 或 `/gupi-ui sequence`。测试扩展以真实 Pi 发请求并显示实际回执，普通未匹配输入由 fixture 拦截，避免调用模型。已有 macOS 记录覆盖四类交互、长列表首末焦点环、空白与换行回复。自动化核对重复选项、响应、焦点路由与窗口重建，实际输入法和其他平台以各自原生证据为准。
