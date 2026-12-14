---
name: gpui-computer-use-debugging
description: Reproduce or verify Gupi desktop behavior with Computer Use in an isolated Gallery session.
---

# Gupi Gallery

Use the [Gallery scenario](../../../docs/dev/engineering/verification.md#隔离交互复测) that exercises the reported behavior. For Computer Use, target only the app launched by `cargo xtask gallery`. Verify the process path and build. On macOS the fixed bundle ID `top.sushao.gupi.ui-gallery` alone cannot distinguish copies. Never copy, rename or re-identify an app to target it.

Keep user data, credentials and live external actions outside the test unless authorized. Report what was observable, including any limits of the capture tools.
