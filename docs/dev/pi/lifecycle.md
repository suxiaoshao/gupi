# Pi 连接与进程生命周期

Gupi 通过本机 Pi CLI 的 stdin/stdout JSONL 建立 RPC 连接。配置、认证、资源和包可由 Gupi 的文件或 CLI 入口管理，具体支持范围见[协议与桌面能力](protocol.md)。

## 归属

| 位置 | 职责 |
| --- | --- |
| [pi-rpc](../../../crates/pi-rpc/README.md) | 纯命令探测；一个 client 的 Child、管道、请求关联、事件流、就绪与关闭结果 |
| [Pi 探测](../../../crates/gupi-pi-runtime/src/probe.rs) | 探测 Operation 与 GPUI 任务接入；本地化错误映射由应用 i18n 持有 |
| [PiState](../../../crates/gupi-pi-runtime/src/runtime.rs) | 应用内多个运行实例、client 与各自的事件消费任务，统一创建与退出 |
| [会话状态](../../../crates/gupi-conversation/src/conversation.rs) | 实例与会话绑定、事件投影、命令及扩展请求回复 |
| [启动与退出](../../../src/features/startup.rs) | 已有配置写入、草稿和布局保存、Pi 连接关闭完成后退出应用 |

运行实例标识、Pi session ID 与 OS PID 各有用途。隐藏窗口或切换展示会话不关闭后台连接；已保存 Pi 命令的变更只影响之后建立的连接。同一会话文件在应用内复用连接。

## 环境与探测

普通、临时及待命连接、探测和相关资源操作复用[执行环境快照](../../../crates/gupi-pi-runtime/src/environment.rs)。macOS 从 Dock 或 Finder 启动时的登录 Shell 选择、读取限制和失败回退见[桌面启动](../platform/README.md#从-finder-启动时如何找到命令)。环境变量可能包含凭据，不把值写入日志。会话决定工作目录，代理变量与 Pi 配置的优先级由 Pi 处理。

## 连接与请求

- 版本探测只用于诊断。探测的 15 秒 deadline、16 KiB 输出限制和取消行为独立于长期 RPC 请求，不作为打开会话的前置门槛。
- 创建连接使用 executable、cwd、独立 argv 与环境快照；stdout/stderr 从启动时读取。事件流在 Ready 前即可消费，标准扩展启动请求不会藏在就绪之后。
- 首个带 ID 的 `get_state` 成功响应证明就绪。启动超时、协议失败或提前退出均报告真实失败。
- Client 分配请求 ID，先登记等待者再写入，按 ID 与 command 关联响应；乱序响应、单个 Pi 拒绝和整条连接终止分别处理。
- 丢弃请求 future 只结束本地等待，不隐式 abort、不重放请求、不声明命令未执行。扩展 UI 回复使用原请求 ID 的独立信封。
- prompt 返回每次输入的处理结果 handled、queued 或 started。它不是整轮完成的信号。等待方放弃响应时仍以实际事件为准。
- 保留有界请求、写入和事件队列。事件队列满时暂停 stdout 并保持顺序；传输层不设图片、请求或历史帧的固定字节上限。具体容量和错误语义由 crate README 单独维护。

## 关闭与应用退出

正常关闭先拒绝新请求并结算等待者，发送带保留 ID 的 abort。成功回应后释放 stdin，给 Pi 的 EOF / session-shutdown 路径执行机会；继续读取结束事件和观察退出。整个优雅阶段共用 2 秒 deadline，提前完成即返回。

通信失败或超时后，生命周期 owner 取消并等待自己的 pipe 任务结束，释放启用了 `kill_on_drop` 的 Child，交由 Tokio 终止与后台回收。不追加固定 sleep、SIGTERM 或回收等待。`Closed` 表示连接及其 I/O 资源已释放；`CloseReport.status` 仅在确实观察到退出时存在，不保证失败路径已同步回收任意后代进程。

应用退出先停止建立连接并取消尚未交接的启动任务，然后对全部已连接 client 同步发出关闭信号；各 owner 的截止时间并发开始。每个事件消费任务保留到其连接关闭。配置提交、非空草稿和布局保存继续完成，随后才调用 `cx.quit()`。视图隐藏不取消应用持有的退出协调任务。

Windows 使用相同协议和 Child Drop 边界；任意扩展自建进程或 shim 后代的退出不由直接 Child 的释放保证。

## 验证边界

[pi-rpc 的限制与测试](../../../crates/pi-rpc/README.md)说明了传输层覆盖范围。内存协议回归不能证明真实进程退出、GUI 启动时的环境或当前安装版 Pi 的互操作。早期实验证据见[协议历史](../../history/pi.md)。

Pi 1.8.0 和 1.12.0 的隔离离线进程已验证握手、命令发现、可用模型与思考等级查询、恢复 v3、同文件历史继续与草稿回填、分叉、切换、未知设置项保留、队列管理命令、空 MCP 列表和进程退出。两个环境都没有模型凭据，可用模型为空。真实模型在途的队列和停止、在线 MCP、会话切换时等待在途 OAuth 刷新仍需对应环境。独立 Shell 用隔离的无效临时目录触发保存失败，并确认结果能从历史重开。Pi SDK 的 Bash 工具验证了完整输出保存、普通输出、保存失败和命令非零退出。
