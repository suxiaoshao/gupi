# 供应商、认证与 MCP

| 文件 | 作用域 | 写入单位 |
| --- | --- | --- |
| `models.json` | `<agent-dir>`，全局 | `providers` 中的供应商条目。编辑器内修改先暂存，页面显式保存。 |
| `auth.json` | `<agent-dir>`，全局 | 单个供应商的凭据。添加、替换、移除或本地注销经各自操作直接提交。 |
| `mcp.json` | `<agent-dir>` 或 `<cwd>/.pi` | `mcpServers` 中的服务器条目。全局 `autoEnableCodemode` 有未设置、启用、禁用三态。编辑器和行上修改进入同一待保存草稿。 |

MCP 和模型配置共用条目编辑器。添加参数等集合项时，Enter 确认当前项，Escape 取消当前项，焦点返回添加按钮。输入法仍有组词时，按键先留在输入框。整条配置通过对话框的暂存按钮进入页面草稿，页面保存才写入文件。

## 模型与供应商

供应商配置包含地址、API、认证选项、请求头和兼容性参数。`models` 用于新增或替换同 ID 的模型定义，`modelOverrides` 只更新已有模型的元数据。供应商级 `oauth` 是 Pi 接受的标量选项，MCP 的 OAuth 则有独立对象。选择会话使用哪个模型、限制新会话的初始选取范围，归[对话设置](pi-configuration.md#新对话的初始模型范围)。

`models.json` 读取兼容 BOM、行注释和尾逗号。保存生成标准 JSON，有注释的文件会提前提示。删除最后一个供应商保留空 `providers` 对象。`mcp.json` 按普通 JSON 解析。保存两类文件时比较所改条目的原始值，保留未编辑的其他条目和未知字段。同一条目已在外部改变时报告冲突，重新读取后可检查差异。

## 凭据操作

认证页展示供应商、本地条目类型、环境来源标记及适用的到期信息。已存值的 UI 只显示存在状态。新 API Key 在遮蔽输入中录入。替换 OAuth 或未知类型会覆盖整个该供应商条目，需要二次确认。更新已有 API Key 保留该条目的额外字段。删除或本地注销移除该供应商在 `auth.json` 中的记录，Pi 仍可能从环境等其他来源取得凭据。

`auth.json` 和凭据仍由 Pi 管理。Gupi 更新认证时使用 Pi 兼容锁和该供应商的内容版本，保留其他条目，并限制 Unix 上新建目录和文件的权限。模型与 MCP 编辑器对 API Key、请求头值、MCP 环境变量值、OAuth 客户端密钥等已知敏感字段使用保留、替换、移除的编辑语义。保留将原值留在原条目，既有秘密不会填入编辑控件。UI 诊断使用结构化状态及通用错误。

认证页可以复制 Pi 交互式 `/login` 指令，也可按供应商显式运行 `pi auth check --provider … --json --no-refresh`。该检查采用有界输出的状态投影，按 `--no-refresh` 执行。配置可用状态只反映 Pi 的配置解析，令牌能否通过服务端认证取决于实际连接。

## MCP 配置和运行检查

| 项目条目 | Pi 的处理 |
| --- | --- |
| 带 `command`、`url` 或 `type` 的完整定义 | 受信任项目的同名定义整体替换全局项。完整项目定义不能使用全局供应商认证 `auth.provider`。 |
| 三态或局部覆盖 | 省略传输身份，只可为同名全局服务器设置 `enabled`、`exposure`、`toolExposure`。其中 `toolExposure` 整体替换。 |
| 未受信任的项目 | Pi 加载全局配置，检查结果可提示未加载项目配置。项目项的登录及登出入口受信任状态限制。 |

可编辑 stdio 命令、参数与环境，或 HTTP 地址、请求头和适用的认证字段，以及暴露方式与工具暴露规则。可寻址的服务器名由 ASCII 字母、数字、下划线和连字符组成。工具命名空间将连字符映射为下划线，因此 `a-b` 和 `a_b` 不能并存为两个可寻址服务。

连接检查在明确操作、配置页已读盘且没有待保存的供应商或 MCP 草稿时执行 `pi mcp list --json`。全局检查在临时空目录中运行，项目检查以项目为 cwd。Pi 会连接作用域中启用的服务器、枚举工具，可能启动 stdio 进程、求值配置中的命令和环境引用或刷新令牌。Gupi 投影返回的服务状态、工具数、资源标记等信息，支持取消和超时。切换作用域或释放页面时，失效操作不能覆盖当前状态。检查只代表当次 CLI 结果。

MCP 登录、登出使用已保存且可寻址的 HTTP 定义，需要满足 Pi 的 OAuth 条件（例如未配置 `Authorization` 头和供应商认证）。登录由 Pi 发起浏览器授权。登出移除 Pi 存储的本地凭据，服务器端授权及现有 Pi 会话仍各自独立。保存文件和 CLI 操作都不会立即替换运行中会话的 MCP 连接。

实现见[认证持久化](../../../crates/gupi-resources/src/pi_auth.rs)、[认证检查](../../../crates/gupi-resources/src/pi_auth/check.rs)、[认证界面](../../../src/features/settings/auth.rs)、[配置文件操作](../../../crates/gupi-resources/src/pi_config_files.rs)、[MCP 界面](../../../src/features/settings/config_files/mcp.rs)及 [MCP 命令](../../../crates/gupi-resources/src/pi_mcp.rs)。历史依据见[供应商认证与模型配置 #48](https://github.com/suxiaoshao/gupi/issues/48)与 [MCP #51](https://github.com/suxiaoshao/gupi/issues/51)。
