# 验证边界

按本次变更选择会受到影响的路径。记录版本、环境、实际操作和可见结果，并明确哪些结论来自历史记录。构建、自动化、原生交互与正式分发各自提供不同证据。命令入口见[项目约定](../../../AGENTS.md)，发行验收见[发行指南](../../releasing.md)。

## 隔离交互复测

在 macOS 或 Linux 上，从仓库根运行 [Gallery](../../../crates/xtask/src/gallery.rs)。复用已构建且与本次改动一致的可执行文件时加 `--no-build`。仅准备夹具时用 `--prepare-only`，这一步不验证窗口。

- `cargo xtask gallery runtime` 使用[离线测试模型](../../../tests/fixtures/runtime-gallery.ts)。在测试项目发送文字，观察流式思考、工具、停止以及切回会话后的状态。加 `--changes` 检查每轮改动。运行夹具在退出后保留。
- `cargo xtask gallery ui` 用于[扩展问答](../conversation/extension-ui.md)。需要本地更新源时选择[更新场景](updates.md#gallery-更新场景)。

## 原生和平台覆盖

| 场景 | 既有证据与复测重点 |
| --- | --- |
| [全局任务](../platform/temporary.md)和[截屏](../platform/capture.md) | 已覆盖窗口隐藏重建、会话隔离、停止、键位录制与保存。修改平台链路时，分别检查实体键盘派发、重复热键、外部取词与回填、权限拒绝、跨屏和混合 DPI。 |
| [通知](../platform/notifications.md)、Dock 与托盘 | 既往确认过完成提醒与数字显示。投递和未读回归不能证明系统点击回源、请求注意、权限变化或小尺寸图标在各桌面的表现。 |
| [输入](../conversation/composer.md)、[扩展](../conversation/extension-ui.md)与队列 | 有特定中文输入、资源标签、图片和标准问答的交互证据。编辑器、焦点或连接变化时，按实际输入法复测组词、整队取回与清空。真实模型压缩及不保留历史的情况需单独验证。 |
| [大规模会话](performance.md) | 既往覆盖 2000 条消息、四任务重叠、隐藏恢复、受管退出和 CPU/RSS 采样。长消息的无障碍定位、精确冷启动、帧率与长期资源占用需要各自的测量。 |
| [安装与升级](updates.md) | Apple 芯片签名包启动、早期 macOS 隔离升级和 Windows 首装、启动、偏好持久化与卸载各有不同的验证范围。Windows 真实旧版升级、渠道更新、Intel、Linux 和旧 macOS 的桌面行为要有对应环境的记录。 |

原始范围可查[平台验收记录](https://github.com/suxiaoshao/gupi/tree/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/issue-223)、[安装试验](../../history/updates.md)和[升级依据](../../history/upgrades.md)。每次发版仅保留仍会影响判断的缺口，不将历史未测项自动列为本轮交付条件。
