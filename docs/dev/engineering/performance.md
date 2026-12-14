# 性能采集

`performance` 是显式启用的开发 feature。默认构建不包含 `tracing-chrome`、追踪初始化或应用埋点；GPUI 的 `profiling` 后端仅在此 feature 下启用。`release` / `release-fast` 不允许启用该 feature，发行任务使用 `--no-default-features --features bundled`，不会启用性能采集。

性能入口使用独立的 `target/profiling` 和优化的 `performance` profile，保留函数符号。该 profile 开启 debug assertions，以便发行 profile 拒绝性能 feature；前后对比必须使用同一 profile，绝对耗时不能直接视为发行版本耗时。

```sh
cargo build -p gupi --bin gupi --locked --profile performance --features performance --target-dir target/profiling
mkdir -p build/Work/unassigned/performance
GUPI_PERFORMANCE_TRACE="$PWD/build/Work/unassigned/performance/before.json" target/profiling/performance/gupi
```

使用日常配置、真实 Pi 和模型。前后对比记录会话历史规模；继续原会话时，后一次会包含前一次新增的历史，分析时需要考虑这一差异。

启动即记录，使用 Cmd+Q 完全退出后保存完整时间线。关闭窗口在 macOS 上可能只是隐藏，不代表退出。每次采集使用新的输出文件，已有 trace 不会被覆盖。进程被强杀时不能保证 trace 完整。

记录 RPC 事件类型、消息投影、历史快照、实时合并、行差异检测、区域 render、绘制阶段和 GPUI 已有性能区间。字段仅包含计数、长度、事件/区域类型、内部 Entity ID 和界面状态，不记录消息正文、工具参数和认证内容；普通日志保持原有文件输出。性能 feature 也必须提供 `GUPI_PERFORMANCE_TRACE` 才会安装时间线 subscriber。

`trace.json` 可在 Perfetto 中查看，无需 Chrome 浏览器。时间线区间反映操作的墙钟耗时；CPU 采样用于补充未埋点函数、分配和系统调用，二者不能等同。

前后对比尽量保持模型、请求、窗口尺寸和交互一致，分别保存到不同 trace 文件。记录事件数量、历史规模、消息同步每次耗时及总耗时、长帧和用户感受；历史规模或模型输出有差异时，按事件/更新数量解释结果。

消息展示保留已有行，以消息 ID 索引定位流式更新。仅处理一个连续版本的 `message_update` 时替换对应消息并重新测量该行；新增或结束消息、历史刷新、跳过版本、分支预览与强制同步仍重新投影。共享行避免复制未变化的历史内容。查找栏打开时仍同步完整查找来源。

## 绘制热点采集

使用同一性能构建，将 `GUPI_PERFORMANCE_TRACE` 指向新的文件，例如 `build/Work/unassigned/performance/draw.json`。按日常方式使用真实 Pi：运行一轮，中间停留一段，适当展开工具详情、滚动消息，然后 Cmd+Q 退出。

`ui.request_layout`、`ui.prepaint`、`ui.paint` 分别记录页面、消息行、Markdown 和过程子树的耗时。`region` 中的 `run_trace`、`group_trace`、`tool_trace` 对应整轮过程、活动组和单次工具，包含当前展开的内容。`resource_marker` 对应资源等独立折叠入口。`view` 为所属 GPUI Entity ID。`shimmer` 记录加载状态，`reduce_motion` 表示是否关闭装饰性动画。`visible` 只判断元素与视口、当前裁剪区域是否相交，不判断遮挡、窗口隐藏或实际屏幕可见性。

采集包装直接转发 Element 的三个阶段，复用子元素 LayoutId，不新增布局节点、ID、通知或帧请求。性能 feature 未启用时不存在包装；启用但未开始记录时直接返回原元素。新增的区域 render、Markdown 同步及计时器/解析重测事件用于区分页面构建、文本更新和既有周期通知。

`request_layout` 是布局树构建阶段，不等于全局 Taffy 布局计算；全局布局计算仍包含在 GPUI 的 `draw` 中。标记的 `paint` 包含整个标记，不能单独等同于 shimmer 高光耗时。当前依赖没有公开动画请求拦截入口，动画来源只能结合加载标记、所属 View 和相邻帧推断。嵌套区域耗时不能直接相加，包装与更多埋点也会增加采集成本；框架对照应使用相同埋点。

样例路径适用于未定版本的任务，已知版本时换用当版目录。既往性能对照保存在[历史测量](../../history/performance.md)。
