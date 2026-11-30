# Gupi v0.1.14 与共享 gpui 升级方案

**Gupi 与共享 gpui 的升级方案。** 共享库 PR #275 已合并，Gupi 的八个直接 Git 依赖指向合并提交 `2afbc9fcfbe551483bed6e3a7db65484992ef198`。两仓统一到 Kit 0.11.0、gpui-pre 0.3.14、Rust 1.100.1。macOS 最低版本定为 12，采用 Sparkle 2.10.1。全程两个 PR，共享库一个、Gupi 一个。[任务 #150](https://github.com/suxiaoshao/gupi/issues/150) · [逐包清单](dependencies.md) · [自写实现与上游缺口](adapters.md)

## 升级范围与例外

所有直接依赖和工具链默认升到核对日的最新稳定版，包括跨主版本和需要改代码的升级。最新按上游正式发行判断，排除预发布及已撤回的包。已有新版但目标较低时，列出当前阻碍和解除条件。

两仓各有 63 个直接 registry 包，交集 31 个，按真实包名去重共 95 个。含普通、平台、开发和构建依赖。主动升级 34 个，均提高 Cargo.toml 的直接约束并更新 lock；其中 27 个原范围也允许新版，本次仍提高声明的最低版本。直接包只刷新 lock 的有 0 个。另有 2 个从 Gupi 直接依赖中移除。统计包含共享仓升级，Gupi 的兼容线例外见下文。构建元数据按发行包展示。 另有 47 项工具、Git 输入和资源，其中主动升级 16 项，被动跟随上游 10 项。按两张表的统计单位，合计主动升级 50 项。

Cargo 中没有正主版本 N→N+1 的直接升级。5 个 0.x 包跨越不兼容次版本：gpui-kit、gpui-component、gpui-kit-assets（0.9→0.11），global-hotkey（0.9→0.10），tray-icon（0.26→0.27）。工具端跨主版本的是 Node 24→26、install-nix-action 31→32、Apple silicon Xcode 26→27。Windows CI / 发行镜像 2022→2025，Ubuntu CI / 非打包 job 22.04→26.04。

Gupi 保持与共享库一致的 Kit 0.11.0 和 gpui-pre 0.3.14。Kit 0.12.0 已发布，需在共享库采用后再统一升级。Gupi 的 `tauri-bundler` 和 `tauri-utils` 不升级到 2.11，分别采用 2.10.x 的最新补丁版 2.10.6 和 2.10.4。 2.11 的 Debian 后端会无条件获取并装入 `libgsttauriasset.so`，缓存未命中时会下载。Gupi 不使用该插件，2.11 没有正式禁用开关。解除条件是上游提供 Debian 排除开关。[Tauri #16686](https://github.com/tauri-apps/tauri/issues/16686)

工具与资源有 5 项低于最新：WiX 受 MSI 后端约束，Lucide 随 Kit assets，Intel Xcode 受宿主架构限制，deb 构建保留 Ubuntu 22.04 的 ABI，libgbm 等待 Nixpkgs 的驱动栈协同更新。 解除条件与逐项来源见[版本对照和反向依赖清单](dependencies.md)。

应用基线为 [Gupi b6601c7](https://github.com/suxiaoshao/gupi/tree/b6601c7d033373fc06fbb5c3c3c14bc16618c1e2)。升级前的 Gupi 使用 [c3edcc0](https://github.com/suxiaoshao/gpui/tree/c3edcc047d42dd299a089655f0e2ea28b89384d7)。共享库以 [main 02b4aaf](https://github.com/suxiaoshao/gpui/tree/02b4aaf4e510f135a513e35dd8dab72611499f4b) 为升级前基线。

## 已确认的发行目标

v0.1.14 将最低系统从 macOS 11 提高到 12，更新 SDK 从 Sparkle 2.9.6 升至 2.10.1。Monterey 及以上继续提供 Intel 和 Apple silicon 包；Big Sur 停在上一兼容版。协调者汇总的 Homebrew 近 30 天 macOS 上报事件中，Big Sur 约占 0.2%，Monterey 约占 1.3%。[系统版本样本](https://formulae.brew.sh/analytics/os-version/30d/) · [Sparkle 2.10.1 公告](https://github.com/sparkle-project/Sparkle/releases/tag/2.10.1)

在 Gupi PR 内同步 xtask 的 SDK 名称、URL 和官方归档 SHA-256，将编译目标、bundle 默认值、两种架构的 appcast minimumSystemVersion、cask 和双语安装说明统一为 macOS 12。两种架构的 appcast 测试验证最低系统为 12.0。Big Sur 上的旧客户端筛选属于原生发行验证。[Gupi 发行指南](../../releasing.md)

按实际调用点，50 项中有 3 项能删或简化现有代码：gpui-pre 可删五个 IntoElement 实现，gpui-component 可删披露按钮重复的焦点和键鼠处理，Rust 1.100 的 DropGuard 可替换 Gupi MCP 的 CancelOnDrop，还可用标准库简化两仓的前后缀剥离。[逐项审查（34 个 Rust 包、16 项工具与资源）](adapters.md#50-项主动升级对现有实现的影响)

## 两个 PR 的工作与风险

| 范围 | 实施内容 |
|---|---|
| 共享 gpui 先行 | 将公开 API、三个应用和两项官方 skill 统一到 Kit/component/assets 0.11.0、pre 0.3.14，保留默认 pre、X11 和 Wayland。底层 Zed 快照随 pre 更新。DuckDB 1.20001.0 用临时 Feiwen 库验证读取和重开；syn 3.0.10、trybuild 1.0.125 复核宏诊断。[Kit manifest](https://github.com/longbridge/gpui-kit/blob/v0.11.0/Cargo.toml) · [pre 源包](https://docs.rs/crate/gpui-pre/0.3.14/source/Cargo.toml) |
| Gupi 消费共享库 | 八处 Git 依赖同指共享库合并后的完整提交。删去五个重复 IntoElement 实现与多余披露按钮事件转发，移除 chrono 的两个显示调用及 two-face 测试专用依赖。保留需要区分松手提交与中断回滚的主分栏，以及共享 Form 的草稿、校验和冲突处理。[45 项逐项审计](adapters.md) |
| 热键与托盘 | global-hotkey 0.10 在 macOS 会为冲突热键返回 AlreadyRegistered。保留失败回滚及原热键；tray-icon 0.27 切到 muda 0.22，核对菜单 ID 路由和 Control-click。[热键变更](https://github.com/tauri-apps/global-hotkey/releases/tag/global-hotkey-v0.10.0) · [托盘变更](https://github.com/tauri-apps/tray-icon/releases/tag/tray-icon-v0.27.0) |
| Pi 兼容 | 面向 1.7.0 检查 RPC 与 extension.ts 的 type-only 包名。Pi 1.7 已移除安装遥测；Gupi 对 1.7+ 隐去该设置并跳过写入，编辑其他设置时保留文件原字段。1.2–1.6.x 继续支持原行为。[Pi 1.7 公告](https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/CHANGELOG.md) |
| 开发与发行工具 | 两仓采用 Rust 1.100.1、Nixpkgs 26.11 与三平台 devShell。Apple silicon CI 采用 Xcode 27.2；Intel 原生包继续用 26.6。Gupi 的 Windows 检查和发行用 Server 2025，Ubuntu 普通 CI 用 26.04，deb 仍在 22.04 打包。共享仓保留已合并的 bundler 和 utils 2.11.0。Gupi 的 bundler 和 utils 约束在 2.10.x。WiX 7.0.1 待 bundler 能消费新版。[发行后端](https://docs.rs/crate/tauri-bundler/2.11.0/source/src/bundle/windows/msi/mod.rs) · [Xcode 宿主限制](https://developer.apple.com/documentation/xcode-release-notes/xcode-27-release-notes) |
| 主题、技能与品牌资产 | 两仓同步官方 skills 并更新本地技能中的旧 tag、API 文档链接。共享 main 仅有 app-theme 的主题代码，Gupi 的 21 个主题与 Kit 0.9、0.11 完全相同，更新来源文档即可。九套 Fluent 与平台文案按应用契约更新。Pi 标记遵循原许可；8 个 Simple Icons 品牌图与 16.39.0 相同，另 6 个按各自素材来源维护。修正 provider-icons README 的资源模块路径。[共享 app-theme](https://github.com/suxiaoshao/gpui/tree/02b4aaf/crates/app-theme) · [Kit 主题](https://github.com/longbridge/gpui-kit/tree/v0.11.0/themes) · [品牌归属](../../../THIRD_PARTY_NOTICES.md) |

### Lucide 的版本由谁决定

2026-04-18，共享仓引入 third_party/lucide 子模块。9 月 20 日 gpui-lucide/build.rs 改从 gpui-kit-assets 导出的 icons-dir 生成常量并嵌入 SVG；9 月 30 日删除 .gitmodules 和 gitlink。旧功能分支仍可能带有子模块，本次采用的共享 main 已走 Kit assets。[引入](https://github.com/suxiaoshao/gpui/commit/4f8576917d14401e64349426a211a8eaa5c3ad4c) · [切换生成来源](https://github.com/suxiaoshao/gpui/commit/f867d96baa99f4fa68555e6a66e3569bb919a837) · [删除子模块](https://github.com/suxiaoshao/gpui/commit/24d4c5af738d3c3aac12cb84e57c576c28a9b6f1)

Kit assets 0.9.0 和 0.11.0 均打包 Lucide 1.43.0，上游独立稳定版为 1.84.0。两个 Kit 包各有 1,818 个 Lucide 图标和 12 个自有图标；新增、删除、改名、同名内容变化均为 0，default-icons.txt 相同。Gupi 与共享 gpui 已使用的图标均受影响 0 个。两仓沿用原常量，待 Kit 更新打包版本再核对。[0.9 资源清单](https://docs.rs/crate/gpui-kit-assets/0.9.0/source/lucide.json) · [0.11 资源清单](https://docs.rs/crate/gpui-kit-assets/0.11.0/source/lucide.json) · [Lucide 上游](https://github.com/lucide-icons/lucide/releases/tag/1.84.0)

## PR 顺序与验收

共享库先合并，Gupi 集成与发行工具在同一 PR 更新。Gupi 的锁文件只包含一组 Kit/pre 核心类型。其余并存版本的升级前引入者见[反向依赖清单](dependencies.md#传递依赖的多版本145-个包名)。

- macOS arm64 通过工作区格式、构建、测试和全目标全特性 Clippy 检查。常规测试通过 582 项，另用 Pi 1.7.0 离线跑通两个默认跳过的 RPC 测试。Nix devShell 实际构建并启动，确认 Rust 1.100.1、Node 26.13.1 和 Python 3.15.2。
- 原生 Gallery 用临时配置和本地模型复查了诊断详情的鼠标展开与 Return 收起、工具与文件差异折叠、引用胶囊的打开、Escape 返回输入区与单独清空，以及 Pi 1.7 隐藏安装遥测。全局快捷键可在隔离设置中登记，系统触发、占用回滚、托盘 Control-click 和屏幕截图仍需实机复核。
- macOS arm64 开发 ZIP 和 DMG 通过完整性校验。Gupi.app 的 ad-hoc 签名通过验证，Info.plist 和 Mach-O 均声明 macOS 12.0。Sparkle 2.10.1 官方归档通过校验，arm64 和 Intel 二进制切片均声明 macOS 12.0。发行生成测试覆盖两种 macOS appcast 的最低版本与 Homebrew cask。Linux deb 的最终文件清单、Windows MSI、Intel 安装与 Big Sur 上旧客户端的更新筛选仍需对应环境验证。正式签名、公证和更新渠道验证随发行执行。

本次升级是 [#104](https://github.com/suxiaoshao/gupi/issues/104) / [#109](https://github.com/suxiaoshao/gupi/issues/109) 的前置条件。
