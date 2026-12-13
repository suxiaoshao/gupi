# 界面本地化与错误详情

## 从语言设置到平台资源

[语言表](../../../crates/gupi-settings/src/i18n.rs)把应用语言、[Fluent 资源](../../../locales/)、自称和 Kit 组件语言关联起来。应用支持 `en-US`、`zh-CN`、`zh-TW`、`ja`、`ko`、`de`、`fr`、`es`、`pt-BR`。系统中文先看 Hans 或 Hant，再按 TW、HK、MO 判断繁体，其他中文默认简体。葡萄牙语映射到巴西葡语。未知语言回退英语。

- 显示时以 `t` 或 `t_with_args` 取完整句子，当前语言缺失时查英语，仍失败才显示键名。新增或修改文案要同步九种语言的键和参数。切换时更新 Kit、菜单与托盘，避免缓存翻译后的错误字符串。
- [应用启动](../../../src/app.rs)先保存系统语言，macOS 在 AppKit 初始化前单独读取启动语言，为明确选择设置进程内语言覆盖。跟随系统时不覆盖。配置加载、修复和保存仍由配置控制器处理。应用文案即时更新，原生对话框可能要重启才变化，不因此自动中断任务。
- [打包声明](../../../Cargo.toml)和[平台映射](../../../crates/xtask/src/bundle/settings.rs)要与运行时语言对应。macOS 包含 [InfoPlist.strings](../../../locales/macos/) 与本地化声明，中文资源用 `zh-Hans`、`zh-Hant`。Windows 每种语言生成 MSI，安装流程用 [WiX 资源](../../../build-assets/locales/wix/)，本地 [`--install`](../../../crates/xtask/src/bundle.rs)优先英文包。Windows 公共对话框的系统文字跟随系统。

## 错误文案应说明哪一步失败

界面根据类型和发生位置给出本地化摘要。原始进程、文件系统和 RPC 错误放进[可折叠的技术详情](../../../crates/gupi-conversation-ui/src/diagnostic.rs)。按钮可获得焦点，报告展开状态，长文本可换行、限高滚动。保留原恢复动作，展开详情不触发重试。禁止通过英文子串猜测故障原因。模型回答、工具结果、Shell 输出和扩展正文保留原文。

| 入口 | 摘要和恢复边界 |
| --- | --- |
| [对话正文与历史](../../../crates/gupi-conversation-ui/src/home/content.rs) | 按内容类型区分首次加载失败、刷新失败。有旧内容时保留并提示可能过期。“重新连接”走连接和刷新流程。 |
| [输入区](../../../crates/gupi-conversation-ui/src/home/composer.rs) | 运行错误避免与正文重复提示。上次退出无法确认时使用重启提示。存储错误也可能来自读取目录或准备工作区，不承诺草稿已保存。 |
| [模型选择器](../../../crates/gupi-conversation-ui/src/home/pickers.rs) | 分开模型列表、思考等级读取和设置失败，沿用各自的刷新或选择入口。 |
| [会话搜索](../../../crates/gupi-conversation-ui/src/home/palette.rs)和[命令候选](../../../crates/gupi-conversation-ui/src/command_palette.rs) | 目录扫描重试与命令、文件候选读取分开，错误不能呈现为空搜索结果。 |
| [会话删除](../../../src/app/notifications.rs) | 失败提示保留详情直至关闭。无可用窗口时记录诊断，避免在渲染时重复写日志。 |

检查窄面板下的长路径、仅用键盘展开和收起、切换语言后保留操作目标、应用内容和原生安装资源之间的差异。
