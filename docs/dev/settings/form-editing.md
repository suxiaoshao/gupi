# 设置表单与保存

Pi 对话、网络和工具与环境各使用独立的 `Entity<Form<_>>`。控制项经强类型路径读写，Form 保存基线、已解析值、原始输入草稿和版本。Pi 配置层持有原始文件及作用域，并投影文件、解释继承、生成实际 JSON 叶差量。Gupi 的 Pi 命令草稿也使用 Form，应用的即时偏好仍按各自命令提交。

| 情况 | 编辑行为 |
| --- | --- |
| 输入可解析 | 更新该路径的草稿值。对于共用一个映射项的两个 token 控件，映射更新基于接纳时的最新值，仅改本控件所属的叶。 |
| 输入暂时无效 | 存为路径和稳定 `EditorKey` 下的原始文本，保留最后一次成功解析的值。返回页面或重建绑定会恢复原文，准备提交时给出具体问题。 |
| 磁盘字段缺省或不可读 | `Unset` 用于继承或默认值，`Unreadable` 保留无法投影的原始 JSON。应用按字段决定改写资格，避免把无法展示的值当成空值保存。 |
| 多个页或同一个模型项有草稿 | 当前页保存只读该页的差量。放弃页草稿只重置该页，移除动态行只处理相应路径的状态。切换 Pi 作用域或直接进入其他凭据页时，存在未保存内容会先确认。 |
| 重新读取、资源操作写入同一文件 | 普通字段以磁盘新值为基线，保留本地编辑并报告冲突。工具页已有未保存的路径数组时，资源刷新仍保留其旧冲突基线。对发生冲突的项目，用户可检查新值再决定如何继续。 |

## 写盘与结果接纳

保存先执行 Form 校验及应用领域检查，再用准备好的模型和 `FormVersion` 生成差量。新磁盘基线只接纳到对应的表单版本。重新读取使用 `rebase_preserving_edits`，已有输入和新磁盘值一起处理。按模型的思考和压缩映射用稳定业务键合并，保留未知数据，既有项沿磁盘顺序，本地新增项追加。压缩项的 reserve 与 keep 独立比较。

文件层在 Pi 兼容锁下重新读取，比较待改叶的原始基线，然后对最新文件应用变更。叶冲突时停止整次写入。未触及的同级键和未知字段保留，配置损坏会报告读取错误。这里的版本负责界面草稿接纳，文件锁和原始基线负责外部写入检测。普通资源正文与供应商/MCP 条目各有不同的写入边界，分别见[项目资源](../resources/project-files.md)和[供应商、认证与 MCP](credentials-and-mcp.md)。

实现见[草稿与 typed path](../../../src/features/settings/pi_config/forms.rs)、[输入投影](../../../src/features/settings/pi_config/inputs.rs)、[映射控制项](../../../src/features/settings/pi_config/map_controls.rs)、[保存与刷新](../../../src/features/settings/pi_config.rs)和[JSON 叶写入](../../../crates/gupi-resources/src/pi_settings.rs)。回归入口见[表单接纳与冲突测试](../../../src/features/settings/pi_config/tests.rs)和[磁盘更新测试](../../../crates/gupi-resources/src/pi_settings/tests.rs)。页面迁移和编辑会话的历史依据见 [#54](https://github.com/suxiaoshao/gupi/issues/54) 与 [#139](https://github.com/suxiaoshao/gupi/issues/139)。
