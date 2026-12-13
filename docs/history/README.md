# 历史依据

这里保留能解释设计取舍的研究与测量。查当前行为请从[开发指南](../dev/README.md)进入。

| 主题 | 适用范围 |
| --- | --- |
| [Pi 协议](pi.md) | 特定版本的命令、事件、队列竞态和公开接口依据 |
| [性能](performance.md) | 会话同步、绘制和目录扫描的旧版数据与测量限制 |
| [依赖升级](upgrades.md) | 桌面组件与共享库迁移的基线和取舍 |
| [应用更新](updates.md) | 隔离安装、签名失败与当时的平台覆盖 |

## 早期设计与验证

Gupi 从多应用仓库独立时保留了应用标识和原有配置、凭据、会话格式。追溯仓库边界可查[独立过程](https://github.com/suxiaoshao/gupi/tree/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/standalone-project)和[最初的发行设计](https://github.com/suxiaoshao/gupi/tree/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/issue-5)。

早期工作区的[窄窗](workspace/workspace-narrow.png)和[宽窗](workspace/workspace-wide.png)记录布局演变。当前窗口与文件行为见[工作区](../dev/workspace/README.md)。会话的[引用来源设想](https://github.com/suxiaoshao/gupi/tree/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/issue-95)、[长消息与混排调查](https://github.com/suxiaoshao/gupi/tree/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/issue-242)需要结合后续的输入和查找实现阅读。

其余原始方案可在[专题归并前的完整开发目录](https://github.com/suxiaoshao/gupi/tree/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev)按工单编号查找。该链接固定在 v0.1.18 发布后的提交。
