# Gupi 开发指南

从[桌面与 Pi 的职责](../gui-boundary.md)确定行为归属，再查[能力架构](engineering/architecture.md)和下表中的实现入口。运行与安装见[产品说明](../../README.zh-CN.md)，打包和签名见[发行指南](../releasing.md)。

## 按任务查找

| 要改什么 | 从哪里开始 |
| --- | --- |
| 启动、配置、恢复与退出 | [运行时](engineering/runtime.md) · [应用更新](engineering/updates.md) |
| Pi 进程、请求与历史数据 | [连接生命周期](pi/lifecycle.md) · [协议及缺口](pi/protocol.md) · [会话目录](pi/catalog.md) |
| 窗口中的项目、文件和会话 | [工作区](workspace/README.md) |
| 输入引用、消息、工具、查找和扩展问答 | [会话](conversation/README.md) |
| 偏好、快捷键、模型、认证和 MCP | [设置](settings/README.md) · [表单与冲突](settings/form-editing.md) |
| 项目文件、包、Skill 与提示词 | [资源](resources/README.md) |
| 单实例、菜单、临时窗口、截屏、通知和语言 | [桌面平台](platform/README.md) |
| 依赖、性能与验收 | [依赖基线](engineering/dependencies.md) · [性能采集](engineering/performance.md) · [验证边界](engineering/verification.md) |

## 文档怎样更新

开发中按版本和任务在本地保留方案、交互原型与验证材料。重要行为和接口随实现更新到对应主题。发版前对照实际变更查漏，按[发行前整理](../releasing.md#review-the-release-scope)完成归并。具体存放和清理规则见[项目约定](../../AGENTS.md)和[计划技能](../../.agents/skills/implementation-plan-design/SKILL.md)。

[路线图](../roadmap.md)记录后续选择与前提。[历史依据](../history/README.md)保留有复查价值的测量、协议研究和旧设计入口。
