# 应用与全局快捷键

Gupi 快捷键页管理 Gupi 的命令及系统热键。Pi TUI 的 `keybindings.json` 由 Pi 单独管理。

| 类型 | 作用范围 | 配置 |
| --- | --- | --- |
| 应用命令 | 按命令的 GPUI 上下文生效。设置、显示主窗口与退出位于应用层。查找限定在消息区，临时会话切换、粘贴等限定在临时窗口。多数会话命令可在主窗口和临时窗口使用。 | `config.toml` 的 `keybindings` 按命令 ID 保存覆盖。缺省用内置绑定，空字符串解除绑定。 |
| 全局启动 | macOS 和 Windows 的系统热键，可从 Gupi 窗口以外唤出临时界面。 | `shortcuts.launcher`，缺省无绑定。 |
| 模板任务 | macOS 和 Windows 的系统热键。调用选定的 Pi 提示词模板，根据任务设置选择截图、选中文字、剪贴板，或优先选中文字再回退剪贴板。 | `shortcuts.tasks` 保存任务、模板文件、来源及可选模型和思考等级。停用任务保留其绑定，暂停注册。 |

应用命令的默认值由[命令表](../../../crates/gupi-settings/src/keybindings.rs)维护。常用例子有设置 `secondary-,`、命令面板 `secondary-shift-p`、快速打开 `secondary-p`、消息区查找 `secondary-f`、临时会话 1–9 的 `secondary-1` 至 `secondary-9`。`secondary` 由 GPUI 按平台解析，界面按当前平台显示。临时窗口默认的 Enter 粘贴由具体焦点上下文决定，输入框和弹出控件保留提交及选取的优先权。

## 编辑、冲突与恢复

应用命令分组显示绑定和作用范围，可按文本、键位和自定义状态筛选。录制捕获单个组合键，Escape 结束捕获并保留原有编辑状态，清空后仍须确认，取消会丢弃本轮编辑。单项恢复删除该命令的覆盖。「恢复全部默认」打开默认聚焦取消的确认框。直接按 Enter 或 Escape 保留绑定及当前草稿，只有选择恢复按钮才删除应用命令覆盖及全局绑定。模板任务保留，可重新指定按键。

应用命令之间检查同一首键。与组件已有绑定的冲突按可同时生效的上下文判断，命令恢复自身默认值有专门处理。冲突显示在录制行内，可定位到占用的应用命令。系统热键覆盖所有焦点，检查已启用的其他系统绑定、应用命令以及组件组合键的首键。系统注册还可能被系统或其他应用拒绝。提交会预检，并在持久化或注册失败时尝试恢复原注册，使运行时与已保存配置重新对齐。

实现见[页面与按键录制](../../../src/features/settings/keys.rs)、[全局快捷键](../../../src/features/settings/global_keys.rs)、[模板任务编辑](../../../src/features/settings/global_keys/editor.rs)、[绑定约束](../../../crates/gupi-settings/src/shortcuts.rs)与[注册事务](../../../src/app/shortcuts.rs)。呈现和适用范围的历史依据见[设置改进 #3](https://github.com/suxiaoshao/gupi/issues/3)和[设置页组合 #138](https://github.com/suxiaoshao/gupi/issues/138)。
