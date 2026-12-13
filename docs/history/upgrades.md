# 桌面依赖升级依据

本页仅用于追溯版本决策。[当前依赖与取舍](../dev/engineering/dependencies.md)以主仓声明和锁文件为准。

## v0.1.18 的两次迁移

2026 年 12 月的全量升级先更新[共享仓](https://github.com/suxiaoshao/gpui/commit/04581cb174a80190ee42cbfb5424341b7a23f2bc)，随后 [Gupi 的升级提交](https://github.com/suxiaoshao/gupi/commit/9ce6ad8) 接入 Kit 0.13.0 与 gpui-pre 0.3.16。两个仓库的 serde_json 升到 1.0.157。初次评审统计去重后 99 个直接 Rust 包，20 个有升级目标，79 个当时无需上调。该数字只描述调查基线，具体变化以[应用差异](https://github.com/suxiaoshao/gupi/compare/ca2cd23...9ce6ad8)和[共享差异](https://github.com/suxiaoshao/gpui/compare/b0fa3d7e...04581cb1)为准。

当时的 Nix 快照已提供目标 Fontconfig，两个仓库移除了手工下载和重复固定；FreeType 仍保留覆盖。检查了异步临时窗口、凭据对话框身份、Diff 滚动以及 Pi 1.8 的隔离握手、恢复会话和离线 MCP 列表。应用最终锁定版本当次 macOS 工作区 627 项测试通过。macOS 交互式 IME 和 Windows 混合 DPI 截屏没有随该次自动化得到验证。

其后[共享接口精简](https://github.com/suxiaoshao/gpui/commit/25a40989af5ea814d5ef33e80e1c75765f154ead)与[应用接入](https://github.com/suxiaoshao/gupi/commit/dedc058)进一步更换了配置观察、资源操作和显示器标识。因此不能把第一步固定的共享提交直接视为发行依赖。

## 早期取舍

- [Kit 0.9 的依赖、发布记录和适配核对](https://github.com/suxiaoshao/gupi/tree/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/gpui-kit-0.9-upgrade)记录了早期上游能力缺口。判断是否仍需某个适配时须重新核查当前源码。
- [Kit 0.11 的升级与替换清单](https://github.com/suxiaoshao/gupi/tree/c1ad8d5784583b2a27b222ff12aa5291bdb12490/docs/dev/issue-150)保留版本范围、工具链、平台例外和当时验证。它可用于复盘升级方法。
