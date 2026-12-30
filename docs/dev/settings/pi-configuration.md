# Pi 配置与覆盖

Pi 全局目录取 `PI_CODING_AGENT_DIR`，缺省为 `~/.pi/agent`。Pi 项目作用域是启动 Pi 使用的工作目录，可以是 Git 仓库、其子目录或普通目录。对话、网络和工具与环境编辑 `<agent-dir>/settings.json` 或 `<cwd>/.pi/settings.json`。项目目录须存在，目录内缺少的 `.pi` 可在写入时创建。打开页面或选择作用域只读配置。

## 继承与项目可信状态

通常逐个 JSON 叶显示项目值、全局继承值或默认值，并标明来源。项目范围下用「使用全局值」移除项目叶，全局范围下恢复默认时移除全局叶。对话默认模型的供应商和模型 ID 分别保存，UI 汇总两者的来源。按模型配置与资源路径具有各自的覆盖规则。

Pi 会在项目受信时加载项目设置。Gupi 仍允许检查和编辑本地文件，并标记未加载的项目值。项目包命令和项目 MCP 操作分别有额外的准入检查。Gupi 的信任状态按 Pi 记录中的规范化路径从工作目录向上查找，最近的明确允许或拒绝优先。全局 `defaultProjectTrust` 是无匹配记录时的回退。显式信任只为当前目录写入一条允许记录，Pi 运行时仍可应用扩展自己的信任判断。保存更新磁盘配置。需要重新载入配置时，可为会话手动重连，或启动新的 Pi 进程。当前连接和会话模型的归属见 [Pi 连接与进程生命周期](../pi/lifecycle.md)。

## 字段归属

| 页面 | 可编辑的主要字段 | 特殊规则 |
| --- | --- | --- |
| 对话 · 模型与压缩 | `defaultProvider`、`defaultModel`、`defaultThinkingLevel`、`enabledModels`、`modelThinkingLevels`、`thinkingBudgets`、`compaction` 的开关及 token 参数、`compaction.modelOverrides` | `cacheWarming` 仅写全局。按模型压缩覆盖可分别继承 reserve 和 keep，缺失时回退到通用设置。思考预算由支持相应预算的供应商和模型使用。 |
| 对话 · 输入与图片 | `steeringMode`、`followUpMode`、`images.autoResize`、`images.blockImages` | 队列模式控制 Pi 消费输入的方式。 |
| 网络 | `httpProxy`、`transport`、`httpIdleTimeoutMs`、`websocketConnectTimeoutMs`、Agent 重试与 `retry.provider` 的超时和重试 | `httpProxy` 仅写全局。HTTP 空闲和 WebSocket 连接超时可设为 `0` 或 `disabled` 来关闭。Agent 重试和供应商重试分别配置。 |
| 工具与环境 · 工具 | `defaultTools`、`codemode.mode`、`codemode.inlineBudget` | 上层列表全部为 `+name` 或 `-name`（空列表亦然）时，Pi 把增减项叠加到下层列表；出现普通名称时整体替换。Codemode 字段由启用的对应扩展和工具使用。 |
| 工具与环境 · Shell、包与信任 | `shellPath`、`shellCommandPrefix`、`npmCommand`、`enableInstallTelemetry`、`defaultProjectTrust` | `npmCommand` 是 argv，空数组回退到 `npm`。Pi 以已设置的 `PI_TELEMETRY` 环境变量优先判断遥测。项目信任默认值仅写全局。 |
| 工具与环境 · 资源路径 | `extensions`、`skills`、`prompts`、`themes` | 两个作用域分别配置各自的有序数组。路径来源、过滤和启停见[项目资源](../resources/project-files.md)。 |

Gupi 仅投影自己支持的字段。Pi TUI 的主题、快捷键和终端显示偏好继续由 Pi 管理，已有值随其他未知键一同保留。字段及数据类型以[字段定义](../../../src/features/settings/pi_config/fields.rs)为准。

## 新对话的初始模型范围

`enabledModels` 是有序模式列表。可以从已发现模型加入 `provider/id`，也可以录入原样传给 Pi 的 glob 或带 `:thinking` 后缀的模式，之后可排序或删除。Pi 在无显式模型的空会话启动时使用该范围。已保存的默认模型在范围内则优先使用，否则使用第一个匹配模型。会话内模型选择器继续使用 Pi 报告的可用模型列表。有模型的旧会话恢复时沿用该会话的模型。

默认模型、启用范围、思考等级及压缩模型覆盖的候选行显示供应商提供的可选标签和完整键。它们与会话及全局快捷键选择器共用搜索顺序。查询先比较完整 `provider/id`、精确字段、前缀、词首，再比较其余连续命中，同档按 Pi 的 `rank` 升序，缺值按零。无查询时会话列表保留供应商分组，设置列表平铺。勾选和确认以原始供应商与模型 ID 为准，过滤或移动键盘游标不提交。启用范围仍按确认顺序追加，两个按模型映射各自排除已有键。 [模型候选](../../../crates/gupi-conversation-ui/src/home/pickers/models.rs) · [设置列表](../../../src/features/settings/pi_config/model_choices.rs)

| 项目 `enabledModels` | 效果 |
| --- | --- |
| 缺省 | 继承全局范围。 |
| 显式 `[]` | 覆盖全局范围，新对话不限范围。 |
| 非空数组 | 项目模式按原顺序整体替代全局数组。 |

全局范围删去最后一行时移除该字段，项目范围删去最后一行时保留显式空数组。空白模式阻止保存，类型错误的已有字段保留并提示修复。模式内显式思考等级优先于按模型覆盖，已有会话的显式或已记录等级仍由 Pi 恢复。

实现见[作用域与保存](../../../src/features/settings/pi_config.rs)、[模型模式编辑](../../../src/features/settings/pi_config/model_scope.rs)、[按模型合并](../../../src/features/settings/pi_config/model_maps.rs)及[项目记录](../../../crates/gupi-resources/src/pi_settings/trust.rs)。Pi 启动解析和高级字段的历史核对见[分层设置 #2](https://github.com/suxiaoshao/gupi/issues/2)、[工具与环境 #49](https://github.com/suxiaoshao/gupi/issues/49)和[按模型覆盖 #50](https://github.com/suxiaoshao/gupi/issues/50)。
