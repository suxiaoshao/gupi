# 验证边界

按本次变更选择会受到影响的路径。记录版本、环境、实际操作和可见结果，并明确哪些结论来自历史记录。构建、自动化、原生交互与正式分发各自提供不同证据。命令入口见[项目约定](../../../AGENTS.md)，发行验收见[发行指南](../../releasing.md)。

## 隔离交互复测

在 macOS 或 Linux 上，从仓库根运行 [Gallery](../../../crates/xtask/src/gallery.rs)。复用已构建且与本次改动一致的可执行文件时加 `--no-build`。仅准备夹具时用 `--prepare-only`，这一步不验证窗口。

- `cargo xtask gallery runtime` 使用[离线测试模型](../../../tests/fixtures/runtime-gallery.ts)。在测试项目发送文字，观察流式思考、工具、停止以及切回会话后的状态。加 `--changes` 检查每轮改动。运行夹具在退出后保留。
- `cargo xtask gallery ui` 用于[扩展问答](../conversation/extension-ui.md)。需要本地更新源时选择[更新场景](updates.md#gallery-更新场景)。

## 停止生成

用正式输入区停止按钮和受控 Pi RPC 子进程验证在途提示、重复请求保护、拒绝后重试、结束事件与回包先后互换，以及正常结束后忽略迟到的成功回包。会话状态回归另覆盖保留无关错误、独立操作、旧回包与下一次请求隔离。用户可见状态见[停止生成](../conversation/tools.md#停止生成)。

这些结果来自 GPUI 测试窗口及会话状态测试。原生输入、真实模型或插件的取消，以及长工具任务中的停止延时需要分别实测。

## 原生和平台覆盖

| 场景 | 既有证据与复测重点 |
| --- | --- |
| [全局任务](../platform/temporary.md)和[截屏](../platform/capture.md) | 已覆盖窗口隐藏重建、会话隔离、停止、键位录制与保存。修改平台链路时，分别检查实体键盘派发、重复热键、外部取词与回填、权限拒绝、跨屏和混合 DPI。 |
| [通知](../platform/notifications.md)、Dock 与托盘 | 既往确认过完成提醒与数字显示。投递和未读回归不能证明系统点击回源、请求注意、权限变化或小尺寸图标在各桌面的表现。 |
| [输入](../conversation/composer.md)、[扩展](../conversation/extension-ui.md)与队列 | 有特定中文输入、资源标签、图片和标准问答的交互证据。编辑器、焦点或连接变化时，按实际输入法复测组词、整队取回与清空。真实模型压缩及不保留历史的情况需单独验证。 |
| [过程、工具和正文查找](../conversation/tools.md) | 测试窗口覆盖 Trace 展开、工具预览及复制、调用归属、虚拟列表定位与折叠命中。含真实输入法、读屏、缩放或系统剪贴板的原生组合按实际复测记录。 |
| [侧栏、历史和工作区](../workspace/README.md) | 测试窗口覆盖折叠保留当前项、焦点与菜单、历史浮层边界和独立滚动、空白标签关闭、过渡中途反向和减少动态。跨平台窗框、触控板和系统设置需要对应的真实窗口。 |
| [大规模会话](performance.md) | 2,000 条消息的 [Debug 与 Release 对照](../../history/performance.md#正文连续滚动对照2026-12-15)测到测试窗口事件到绘制完成的时间。原生 Release 连续滚动需要实体输入和显示刷新证据。并发任务、隐藏恢复和 CPU/RSS 另有历史记录。 |
| [安装与升级](updates.md) | Apple 芯片签名包启动、早期 macOS 隔离升级和 Windows 首装、启动、偏好持久化与卸载各有不同的验证范围。Windows 真实旧版升级、渠道更新、Intel、Linux 和旧 macOS 的桌面行为要有对应环境的记录。 |

原始范围可查[平台验收记录](https://github.com/suxiaoshao/gupi/tree/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/issue-223)、[安装试验](../../history/updates.md)和[升级依据](../../history/upgrades.md)。每次发版仅保留仍会影响判断的缺口，不将历史未测项自动列为本轮交付条件。
