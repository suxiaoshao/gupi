# Gupi 开发文档

**[Gupi 全面升级（#150）](issue-150/README.md)**：Kit 0.11、共享库、Rust/Nix、Pi 1.7 和跨平台发行工具。

**[包列表统一分栏与 Diff 评论高亮（Gupi #143 / #110 D1）](issue-143-110/README.md)**：v0.1.13 PR1 的合并设计；已安装/浏览统一分栏、危险移除确认、窄窗返回与临时单侧来源高亮。

**[富文本聊天输入与引用内联（Gupi #104 / #109）](issue-104/README.md)**：基于 Kit 0.11 的正文编辑宿主、原子引用、查找替换、B1 发送和草稿回填。

**[GPUI Kit 0.9 全量升级](gpui-kit-0.9-upgrade/README.md)**：版本与 API 迁移、89 条 release 审阅、全量依赖和原生验证，以及 #105/#106 的能力边界。

**[自有设置页组合（Gupi #138 / #134）](issue-138/README.md)**：自有导航与可调分栏、SettingsRow 响应布局、T1 预览、快捷键胶囊、Pi 来源与草稿保存、零结果空态及验证。

**[共享 Form 编辑会话契约（Gupi #139）](issue-139/README.md)**：Form 草稿与映射绑定、字段级 map 合并、编辑器范围弃稿、刷新/保存凭据，以及迁移验证。

**[文件与技能引用打开及 Files 预览（Gupi #103）](issue-103/README.md)**：项目内外与临时窗口的打开路由、图片画布、Markdown 源码/阅读切换及本地图片加载。

**[临时会话预热（Gupi #102）](issue-102/README.md)**：默认关闭的单待命 Pi 会话、接管与补充、设置代价及退出清理。

**[选中文本引用到输入框（Gupi #95）](issue-95/README.md)**：对话、源码与 Diff 选区快照、聚合引用标签、评论浮动卡片、来源高亮，以及草稿保存和发送边界。

**[界面错误提示本地化（Gupi #92）](issue-92/README.md)**：四处界面错误的本地化摘要、原始诊断详情与既有恢复操作；Pi 会话内容保持原文。

**[对话导航条（Gupi #87）](issue-87/README.md)**：以 Codex 用户消息导航条为上限的只读定位、短预览、虚拟滚动与会话状态归属（设计方案）。

**[Diff 阅读器与工作区改动（Gupi #86）](issue-86/README.md)**：复用右侧 Changes 导航与 Kit Diff 的只读阅读能力，以及明确区分 Pi 轮次记录的未暂存、已暂存、未跟踪来源（开发方案）。

**[标题栏分支与 `@` 文件补全（Gupi #85）](issue-85/README.md)**：异步只读系统 Git 查询、可复用的仓库读取边界，以及保留操作面板和资源 token 的 Pi TUI 文件补全语义（开发方案）。

**[Pi 设置与项目级覆盖（Gupi #2）](issue-2/README.md)**：Pi 配置格式与接入研究、首批实施方案，以及 Gupi / Pi 分区下的 Pi 设置页面设计。

**[Pi 配置页迁移到 gpui-form（Gupi #54）](issue-54/README.md)**：Pi 设置页按页 Form 与领域边界；编辑会话、草稿和保存凭据按 #139 的当前契约。

**[退出收尾、原生窗口句柄与 Windows 显示器标识（Gupi #58）](issue-58/README.md)**：退出时等待资源变更完成、原生窗口操作绑定 GPUI 窗口存活期、按 `HMONITOR` 解析屏幕缩放比例（开发方案）。

**[项目 `.pi/` 文件管理](project-pi-files/README.md)**：共用 Pi 设置页的项目入口与作用域、项目文本资源及包管理分期、文件来源和保存规则（开发方案）。

**[Pi 包发现与设置页面改进（Gupi #3）](issue-3/README.md)**：已确认设计；按设置页面、快捷键、包浏览、目录来源及实现验证拆分，记录采用方案、取舍与待验证问题。

**[Windows / Linux 窗口菜单布局（Gupi #30）](issue-30/README.md)**：已确认的菜单置顶、常驻展开设计，GPUI Kit 组件选择及 Windows 开发交接。

**[项目目录文件浏览（Gupi #31）](issue-31/README.md)**：按需目录读取、只读文件预览及 [会话/源码工作区 UI 改造方案](issue-31/ui-redesign.md)。

**[主窗口工作区、历史面板与标题栏](workspace-layout/README.md)**：稳定的对话/工作区双区域外壳、工作区内部响应式布局与窄窗口单区；统一分隔比例、状态归属、历史面板边界及必要验证；[面板界面细节](workspace-layout/panel-polish.md) 规定标题栏与标签表现。

**[独立 Shell 输入框（Gupi #82）](issue-82/README.md)**：保留普通草稿的 `!` / `!!` 入口、单卡片 Bash 编辑器、上下文开关、运行/返回与内存命令召回。

**[Shell 命令](bang-commands/README.md)**：Pi 直接 Shell 命令的 RPC、实时输出、停止与历史展示；与独立输入卡片共用执行入口。

**[应用架构改造](capability-architecture/README.md)**：六个能力 crate 的当前职责、依赖和验证；[接口与依赖收敛](capability-architecture/refinement.md)记录官方 skill 核对结果。

**[全局快捷键截图（Gupi #18）](issue-18/README.md)**：截图能力 crate、平台选择、取消与草稿边界及实施验证设计。

**[截图选区覆盖范围、遮罩、十字光标与多屏冻结（Gupi #60）](issue-60/README.md)**：选区窗口完整覆盖显示器、压暗遮罩与尺寸标签、即时十字光标，以及多屏冻结的选区与取消规则（开发方案）。

**[查看本轮 agent 的文件改动（Gupi #33）](issue-33/README.md)**：GPUI Kit 0.7.3 依赖升级，以及按回复汇总编辑工具改动、差异组件审阅面板（开发方案）。

**[Pi 工具与环境、按模型覆盖与高级运行设置（Gupi #49、#50）](issue-49-50/README.md)**：新增工具页、对话页按模型组与网络页高级组，默认工具合并预览、按模型映射与默认信任确认（开发方案）。

**[Pi 供应商认证（Gupi #48）](issue-48/README.md)**：`auth.json` 的 API Key 设置/移除、OAuth 状态与注销、按需认证检查，以及与 Pi 文件锁兼容的写入（开发方案）。

**[项目资源路径与启停（Gupi #47）](issue-47/README.md)**：扩展、技能、提示词和主题路径的全局/项目配置，以及资源启停规则。

**[自定义模型与 MCP 配置文件编辑（Gupi #48、#51）](issue-48-51/README.md)**：`models.json`、`mcp.json` 的原样编辑、未知字段保留与保存边界。

**[设置页布局、无障碍与文案修正](settings-polish/README.md)**：最小窗口与长语言下的布局、控件无障碍名称与菜单勾号、模板任务对话框、资源命名规则、用词统一及 gallery 隔离（开发方案）。

**[MCP 登录与连接检查](issue-51/README.md)**：设置页调用 `pi mcp login/logout` 登录登出、用户触发的连接检查与安全的结果投影、运行中会话的重新连接提示（开发方案）。

**[性能采集](performance.md)**：开发专用全程时间线、真实 Pi 会话、发行隔离和前后对比。

面向用户的入口：[English](../../README.md) · [简体中文](../../README.zh-CN.md)。每份 README 完整介绍产品、安装与日常使用。

**[发行能力与中英文产品文档](issue-5/README.md)**：DMG、Homebrew、WinGet 和对外文档的职责、实施顺序及验证。

**[应用更新](app-updates/README.md)**：检查、下载、签名验证、安装与重启的实现，原生引擎的退出协调、发行配置和验证范围。

本地构建环境见 README 的[安装章节](../../README.zh-CN.md#安装)，可分发产物使用[发行指南](../releasing.md)中的原生工具链。UI 与 RPC 隔离体验入口分别为 `cargo run -p xtask --locked -- gallery ui`、`cargo run -p xtask --locked -- gallery runtime`；它们使用已有 Pi、临时配置和 `tests/fixtures/`，不会向日常 Pi 配置注册扩展。启动器不需要 Python/Node；Pi 仍需其自身运行时，macOS UI bootstrap 需要命令行工具的 `/usr/bin/cc`。UI 退出后删除临时目录（`--keep` 保留），`gallery ui --cleanup ROOT_NAME...` 删除点名的闲置目录；runtime 目录始终保留。仅支持 macOS 与 Linux。

历史 `issue-*` 目录及未注明仓库的历史编号沿用原 `suxiaoshao/gpui`；已关闭议题和关联 PR 保留在[原仓库](https://github.com/suxiaoshao/gpui/issues?q=is%3Aissue+is%3Aclosed+gupi)。新项目议题使用明确的 `Gupi #N` 链接。

**[独立项目记录](standalone-project/README.md)**：仓库分离、依赖归属、单产品工具和本次迁移验证。

**[Gupi 与 Pi 的职责边界](../gui-boundary.md)**：输入、附件、会话内容、资源与进程生命周期的归属。

**[剩余工作与能力边界](follow-ups.md)**：应用收尾、上游依赖、独立后续、能力候选与发行验证的统一入口。

**[Pi RPC/TUI 接入盘点与能力差距](pi-rpc-gaps.md)**：按 Pi 1.0.2 复核的 33 个 RPC 命令、24 种事件、9 类扩展 UI 接入表及 TUI 功能差距。

- [原生体验与应用图标](issue-223/README.md)：图标、菜单/Tray、Startup、九种语言、平台资源、单实例和验证边界。
- [通知与用户提醒](issue-241/README.md)：应用内/系统投递、会话未读、Dock/托盘计数与验证边界。
- [会话阅读与查找 #242](issue-242/README.md)：插件消息、会话信息和正文查找的实现、范围与键位；应用侧已完成，无障碍定位和中文混排缺陷由后续正式依赖升级承接。
- [GPUI Kit 0.7.0 升级与搜索](https://github.com/suxiaoshao/gpui/blob/ca2c45f9bd96d24e06acfb7f445dcd2f6227273d/docs/dev/dependency-refresh-0.7.0/README.md)：原多应用 workspace 的固定升级与原生验证记录。
- [消息摘要与工具详情的查看和复制](issue-238/README.md)：摘要/工具详情 Dialog、分区复制、运行中局部更新与已确认的历史定位交互。
- [事件同步、重试进度与会话局部刷新](issue-236/README.md)：Pi 事件契约、会话变更批次、定向目录发现与回读、消息局部测量、设置按需加载及验证边界；用户提醒体系归 #241。
- [队列交互与输入框布局](issue-222/queue-composer.md)：逐条返回草稿、编辑、删除；新会话项目选择器、累计用量及 Pi 接口限制与待确定项。
- [Pi 扩展 UI 体验环境](issue-222/README.md)：隔离 Gallery、标准扩展问答映射与公开接口边界。
- [临时窗口、全局快捷键与托盘开发计划](issue-221/README.md)：多临时会话、图片/文件输入、模板快捷任务、手动清理及平台接入。
- [临时窗口配置与生命周期](issue-221/temporary-window-comparison.md)：窗口配置、跨屏显隐、焦点与布局，以及窗口回收和会话保留的边界。
- [输入资源、Markdown 展示与扩展问答](issue-243/README.md)：正式 0.7.0 接口、Codex/Zed 资源交互对照、Pi 模板/问答边界与实施顺序；实现资源标签、文件候选、消息资源展示与标准扩展问答；记录受影响验证。
- [统一设置开发计划](issue-231/README.md)：分类导航、字段搜索、独立保存边界、快捷键与个人级插件、Skill、提示词管理；包含组件前置、数据契约和分步验证。
- [会话目录读取优化](issue-229/README.md)：顺序字节读取、sonic-rs 按字段解析；保留现有加载、排序与搜索，含性能依据和实施步骤。
- [运行状态与过程展示](issue-229/runtime-display-plan.md)：工作计时、过程折叠、工具组摘要、技能图标统一与验证边界。

- [第一阶段：应用骨架、启动引导与恢复入口](issue-218/README.md)
- [第二阶段：Pi RPC 与进程生命周期](issue-219/README.md)：内部 crate、应用多实例管理和现行退出契约。
- [第三阶段：会话页面功能与交互](issue-220/README.md)：功能要求与当前交互；早期范围、职责和实施验证见[原仓库记录](https://github.com/suxiaoshao/gpui/blob/ca2c45f9bd96d24e06acfb7f445dcd2f6227273d/docs/dev/issue-220/README.md)。
- [会话历史](issue-220/history.md)：树/列表、三级内容、列表分支范围、过程折叠、视口与必要验证。
- [数据获取与加载状态](issue-220/data-loading.md)：目录扫描进度、自定义状态机及会话数据加载边界的设计与实施安排。
- [统一标题栏](issue-220/titlebar.md)：单行窗口顶部、侧栏对齐、会话菜单、当前 session 刷新与原生窗口行为。
- [主窗口快捷键与命令入口](issue-226/README.md)：动作路由、会话快速打开、统一命令面板的双入口与刷新重连；含完整 Pi 内置命令能力对照。
