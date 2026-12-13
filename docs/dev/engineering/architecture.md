# Gupi 能力架构

Gupi 按能力组织内部 crate。根包负责应用组合、原生窗口和退出；能力 crate 不依赖根包。

应用边界见[桌面与 Pi](../../gui-boundary.md)，配置准入与退出见[运行时](runtime.md)。

## 约定与依据

通用架构、状态所有权和文件组织遵循 [GPUI Kit Coding Guides](https://gpui-kit.com/docs/coding-guides/)。官方 skill 通过 `npx skills` 安装维护；项目 skill 只补充产品边界和入口，不维护另一套框架规则。依赖 API 以 Cargo.lock 为准。

拆分参考 Zed `a84689073d296dfd39987bc7dd478e43ef76d83a`（2026-10-03）：[terminal_view](https://github.com/zed-industries/zed/blob/a84689073d296dfd39987bc7dd478e43ef76d83a/crates/terminal_view/src/terminal_view.rs#L131) 持有终端 Entity，[agent_ui](https://github.com/zed-industries/zed/blob/a84689073d296dfd39987bc7dd478e43ef76d83a/crates/agent_ui/Cargo.toml) 与 [settings_ui](https://github.com/zed-industries/zed/blob/a84689073d296dfd39987bc7dd478e43ef76d83a/crates/settings_ui/Cargo.toml) 依赖各自模型。采用能力模型与复杂 UI 分离的方式；模型允许依赖 GPUI 来持有 Entity、订阅和 Task。

## 代码归属

| owner | 职责 |
| --- | --- |
| `gupi-pi-runtime` | Pi 实例、连接事件、启动/关闭、探测、执行环境和登录 Shell 环境捕获；底层传输继续复用 `pi-rpc` |
| `gupi-resources` | Pi 资源发现与编辑、资源操作 owner、输入资源标识和参数引用；提供统一的目录发现、文件读取和原子持久化支持 |
| `gupi-updates` | 版本查询、缓存、检查/安装状态和平台安装驱动；拥有 Objective-C bridge 的构建及 Windows helper 协议 |
| `gupi-settings` | 配置与提交、快捷键及任务配置、提醒策略、窗口布局、语言/主题/图标偏好、共享动作定义；集中提供应用展示资源 |
| `gupi-conversation` | 会话 Entity、历史投影、消息/工具语义、草稿、附件、提交、队列和取消；拥有会话专用测试 |
| `gupi-conversation-ui` | HomeView、输入、消息、工具详情、图片预览、导航、命令面板和共享窗口栏；持有会话 Entity |
| `gupi-screen-capture` | 冻结整屏图像、GPUI 区域选择、像素裁剪、PNG 输出与取消；不依赖设置、会话或 Pi |
| 根包 `src/app` | 实例、日志、菜单、Tray、通知投递、全局快捷任务、临时窗口、原生更新退出协调与应用寿命 |
| 根包 `src/features` | 启动组合、设置界面、临时窗口组合和更新弹窗 |
| 根包 `src/components` | 应用共用的恢复控件 |

`src/state`、`src/foundation` 的实现已全部迁出，旧模块入口已删除。附件、历史和工具语义归会话能力，没有分别建包；设置和更新界面规模有限，保留在根包。`pi-rpc`、`window-ext`、`xtask` 保持原有独立职责；`gpui-tokio`、`gpui-lucide` 从固定 revision 的共享 gpui 仓库使用，不增设通用 core/common crate。

## 依赖与公共接口

核心方向如下；所有边均由 Cargo 检查，不存在能力 crate 对根包的反向依赖：

- `conversation-ui → conversation / settings / resources`；`conversation → pi-runtime / resources / pi-rpc`。
- `settings → resources / pi-rpc`：配置持久化和探测失败的本地化映射；安装期间的提交互斥由根包注入，updates 只作为 settings 的测试依赖。
- updates 接收应用提供的 Windows 安装日志路径；`resources → pi-runtime`：资源扫描与包管理使用相同的执行环境。
- `screen-capture → platform-ext / window-ext / gpui-kit`：应用接收截图结果并接入快捷任务。
- 根包组装全部能力，并在创建配置和会话 owner 前调用 `init_capability_hosts`。

三个 `host::Host` 是应用注入的同步函数接口，不持有 View 强引用：

| 接口 | 由根包实现 | 保持的时序 |
| --- | --- | --- |
| settings prepare/apply shortcuts | 全局快捷键准备与应用 | 准备失败阻止写入；完成后按已保存或恢复的配置应用 |
| settings refresh menus | 原生菜单重建 | 快捷键或活动窗口命令变化立即更新菜单 |
| conversation attach | 订阅会话通知事件 | owner 创建后延迟接入，维持原有一次订阅行为 |
| conversation cancel preparation | 取消快捷任务准备 | 关闭会话时同步取消，防止准备完成后继续发送 |
| conversation-ui present/hide/paste | 通知可见性、隐藏临时窗口、回填 | UI 仅发起对应动作，平台对象和寿命留在根包 |

host 必须显式安装。独立模型/UI 测试使用 headless 实现；应用集成测试使用与正式启动相同的组装入口。原生 updater 通过事件交给根包适配器；适配器检查配置状态，完成有序退出后才继续安装，驱动不调用根包私有函数。

Pi 实例 ID 不透明，探测与资源操作只提供只读查询和操作方法。配置通过 ConfigReader 提供只读操作投影，更新准入查询由应用注入。跨边界回归所需的消息回放和夹具构造放在 `test-support` feature 下，不为测试公开 transcript 内部类型。

退出协调由根包等待配置、探测、会话持久化、Pi 关闭及资源变更。资源控制器的 shutdown 取消读取、拒绝新请求，但保留已经开始的文件/包变更直到结束。原生窗口句柄由 `window-ext` 的 App 级生命周期标记保护，关闭与退出时同步失效；原生调用仍保持各调用方既有的借用边界。

## 跨能力协作

Session 和 ConversationState 的行为字段私有。UI 通过只读查询、明确动作和 ReadView / ReadStatus / CatalogView 消费状态；查询投影不暴露运行任务。绑定标识与内容版本仍可只读查询，用于目标新鲜度和渲染缓存校验。execution、loading、catalog、content 等实现模块隐藏，必要的展示类型从 conversation 入口明确导出。

附件读取的任务、结果安装及通知归模型。界面发起加载、移除或错误反馈；模型拒绝重复读取，任务随会话删除或退出取消，切换选中会话不会改变结果的归属。快捷任务通过 begin_preparation / complete_preparation / finish_preparation 更新，完成时一次安装 Pi 快照、附件、模板、名称和草稿；取消准备后拒绝迟到的完成。准备允许从尚未得到 Pi 快照的新会话开始。

- 快捷键 prepare 同步返回失败并阻止写入；apply 只使用成功保存或恢复后的值。
- 会话关闭同步请求应用取消快捷任务准备；通知订阅在 owner 创建后延迟接入，继续由应用通知服务持有。
- 配置准入直接查询应用更新 owner 的权威状态。根包建立更新观察，回调弱引用配置控制器，订阅由控制器持有并随其释放；不额外复制 installing 布尔值。
- 原生窗口显隐、回填、通知呈现和有序退出仍在根包；host 回调不得同步重入调用中的同一 Entity。

会话通知携带语义 Kind、Severity 和操作反馈 Feedback，由根包映射提醒偏好与本地化文案。模板校验、删除和导出反馈不在模型中提前翻译。Pi 返回的原始消息继续保留原文；重连未确认使用语义错误，由 UI 本地化。

## 菜单同步

HomeView::render 不再同步原生菜单。同步由模型/视图通知、窗口激活、焦点变化、图片预览以及窗口 Root 的展示状态通知触发，复用现有 action_enabled 条件。Root 订阅覆盖弹窗打开与关闭；只监听焦点不足以保证即时禁用，回归测试已覆盖该时序。

隐藏的 HomeView 不发布菜单状态，避免后台会话变化覆盖设置界面的禁用投影；恢复显示时通知订阅重新同步。

## 版本与工具

产品版本由 [Cargo.toml](../../../Cargo.toml) 的 workspace.package.version 定义。根包及随产品版本更新的内部包继承该值，其他内部包可保留自己的版本。pi-rpc 负责传输，window-ext 负责原生窗口寿命，gupi-appcast 提供更新源协议，xtask 负责开发与发行工具。bundled 与 performance 的实际转发关系以根清单为准。

[依赖基线](dependencies.md) · [性能采集](performance.md) · [验证边界](verification.md)
