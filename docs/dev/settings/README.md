# 设置

设置窗口分为 **Gupi** 和 **Pi** 两区。Gupi 区包含通用、外观、通知、快捷键和关于。Pi 区包含连接、对话、网络、工具与环境、模型与供应商、认证、MCP、包、Skill 和提示词。

| 内容 | 持久化与生效 |
| --- | --- |
| 界面语言、主题、通知、快捷键等 Gupi 偏好 | 保存在 Gupi 的 `config.toml`。目录取 `GUPI_CONFIG_DIR`，缺省为系统配置目录下的 `gupi/`。即时偏好在操作确认后提交。 |
| Pi 可执行文件 | 同样保存在 Gupi 的 `config.toml`，但路径草稿需要显式保存。留空使用 `pi`，也可填 PATH 中的单个命令名或绝对路径。连接页可单独检查草稿路径，已保存配置的检查结果另行展示。 |
| Pi 对话、模型选择范围、网络与环境 | 写入当前作用域的 Pi `settings.json`。每页可保存、放弃或重新读取，多页草稿各自保留。参见 [Pi 配置](pi-configuration.md)和[表单编辑](form-editing.md)。 |
| Pi 的供应商、认证及 MCP | 分别用 Pi 的 `models.json`、`auth.json`、`mcp.json`。页面的写入和检查语义见[供应商、认证与 MCP](credentials-and-mcp.md)。 |
| Pi 包、Skill 和提示词 | 共用 Pi 的作用域，管理文件或包声明。参见 [Pi 资源](../resources/README.md)。 |

## 导航、搜索与布局

`SettingsView` 持有设置区、页面身份、查询和滚动状态。查询匹配当前区的页名、分组、字段标题、说明和关键词。当前页无匹配时可跳到首个匹配页。整个区无匹配时显示空态，侧栏仍可使用，选择侧栏页面会清空查询。搜索只改变可见内容与导航，草稿由各页面的实体持有。快捷键页还有自己的命令、按键和自定义绑定筛选。

页面使用自有的 `SettingsPage`、`SettingsSection`、`SettingsRow` 组合。通用的设置行保留标题、说明、状态与操作，列表、编辑器及详情可为整宽内容。宽度不足时控件可换行或改为上下布局。作用域、保存与检查等独立入口应保持可达。仅图标操作提供可访问名称，录制状态和当前绑定在快捷键控件中保留可访问文本。

实现入口见[页面列表与导航](../../../src/features/settings/layout.rs)、[页面组合](../../../src/features/settings/composition.rs)、[本机配置持久化](../../../crates/gupi-settings/src/config.rs)与[配置目录](../../../crates/gupi-resources/src/paths.rs)。已有[设置窗口测试](../../../src/features/settings/tests.rs)覆盖窄宽度、搜索空态与恢复导航。交互依据见[设置搜索 #134](https://github.com/suxiaoshao/gupi/issues/134)、[自有设置页 #138](https://github.com/suxiaoshao/gupi/issues/138)与[统一设置 #231](https://github.com/suxiaoshao/gupi/issues/231)。

## 相关专题

- [Pi 配置与覆盖](pi-configuration.md)
- [设置表单与保存](form-editing.md)
- [供应商、认证与 MCP](credentials-and-mcp.md)
- [应用与全局快捷键](shortcuts.md)
