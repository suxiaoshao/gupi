# 主题资源

直接打包 `longbridge/gpui-kit` 的 21 份主题 JSON，来源为 GPUI Kit v1.2.0。

- 上游提交为 `418ca9386eed10fc33e1d2bf778fb987180366b5`
- 来源目录为 [themes/](https://github.com/longbridge/gpui-kit/tree/418ca9386eed10fc33e1d2bf778fb987180366b5/themes)
- Gupi 独立打包这些文件。
- 上游已移除的 Matrix 不再打包。保存的预设不可用时沿用既有默认主题回退。

主题解析、选择、预览与 Material You/系统强调色生成由 `app-theme` 承担。应用主题统一使用
`app_theme::apply_theme_config`，同时同步组件主题和 Base 层的分隔条、滚动条及 Markdown 默认颜色。
