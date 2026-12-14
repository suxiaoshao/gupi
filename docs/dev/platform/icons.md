# 应用图标、菜单栏与界面资源

选择图标时先区分用途。切换外观中的图标主题，只改变应用品牌标记及支持动态替换的平台图标。功能图标、模型供应商标识、菜单栏模板和安装包默认图标有各自的来源。

## 运行时

| 用途 | 来源和行为 |
| --- | --- |
| 应用内品牌 | [`app_logo`](../../../crates/gupi-settings/src/assets.rs) 按已应用的主题选择 SVG。经典款随 GPUI 的明暗模式使用黑、白两份明确填色的路径。其余款用各自的彩色矢量资源。预览图为对应 PNG。 |
| macOS Dock | [`icons::apply`](../../../crates/gupi-settings/src/icons.rs) 在经典款恢复 bundle 默认，其他款优先请求 `Assets.car` 中的具名图标。未加载到具名资源时回退到内嵌 PNG，适用于开发运行。原生调用出错会记录警告，应用内偏好仍可生效。 |
| macOS 菜单栏 | [托盘](../../../src/app/tray.rs)用 [36 × 36 的透明模板](../../../assets/brand/tray-template.png)，按 18 pt 显示，让系统决定前景色。收紧留白的模板独立于 Dock 主题。 |
| Windows 与 Linux | 两者都更新应用内品牌。Windows 托盘把基础 PNG 缩到 32 px。Linux 不创建该托盘。图标主题不会改写任务栏或启动器的安装资源。 |
| 界面操作和供应商 | [资源入口](../../../crates/gupi-settings/src/assets.rs)导出 `gpui_lucide::IconName`，直接传给 `Icon::new` 或按钮。图标常量随锁定的 Kit assets 生成，无需在应用中再维护一份目录。自有 [供应商 SVG](../../../assets/provider-icons/) 用 `SvgIcon` 内嵌，未知供应商返回 `None`。[应用启动](../../../src/app.rs)注册组合资源，未命中的默认图标交给 Kit。 |

[引导页](../../../src/features/settings/onboarding.rs)和[设置的外观页](../../../src/features/settings/layout.rs)共用七个单选预览。默认经典，另有经典渐变、Pi 彩色、Pi 渐变、彩虹、乌克兰、乌克兰渐变。彩虹用六个纯色填十格。[配置](../../../crates/gupi-settings/src/config.rs)按字段持久化 `AppConfig.icon_theme`，不顺带提交未保存的路径输入。[主题应用](../../../crates/gupi-settings/src/theme.rs)以最近应用值跳过重复原生调用，再刷新窗口。应用主题的深浅与系统控制的 Dock 图标外观可不同。

## 修改资源

1. 先查[图标来源、配色和派生步骤](../../../build-assets/icon/README.md)与[第三方声明](../../../THIRD_PARTY_NOTICES.md)。保持原始路径、许可记录、品牌衍生资产之间的对应关系。
2. 在配有 Xcode Icon Composer 的 macOS 上从仓库根运行 `cargo xtask icons`。[生成器](../../../crates/xtask/src/icons.rs)以经典款为模板派生各款。修改后一起核对 [`.icon` 目录](../../../build-assets/icon/)、图层、[运行时资源](../../../assets/brand/)和 `IconTheme` 的资源名。单独改托盘时按来源文档重新导出模板 PNG。
3. [macOS 打包](../../../crates/xtask/src/bundle/macos.rs)按 [`default-icon`](../../../build-assets/icon/default-icon) 选择 `Gupi`，全部主题一起编译到资产目录。普通平台图标从 [基础 PNG](../../../build-assets/icon/app-icon.png) 派生。打包中间文件留在暂存区，发行入口见[发行指南](../../releasing.md)。

检验时分别查看明暗模式下的应用内标记、未打包运行的 PNG 回退和打包运行的具名资源。切回经典并重启，确认配置和系统默认一致。运行时换图标不修改已签名包或 Finder 图标。加载成功也不能证明 Dock 保留了所有动态材质效果。
